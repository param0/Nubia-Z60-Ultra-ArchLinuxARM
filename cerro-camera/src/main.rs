slint::include_modules!();

mod ctl_cam;

pub mod files {
    use std::path::PathBuf;
    pub fn home() -> PathBuf {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/home/alarm"))
    }
}

pub mod feedback {
    pub fn vibrate(_ms: u32) {}
}

pub mod system {
    use std::path::PathBuf;

    fn find_led(keys: &[&str]) -> Option<(PathBuf, u32)> {
        let rd = std::fs::read_dir("/sys/class/leds").ok()?;
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if keys.iter().any(|k| n.contains(k)) {
                let max = std::fs::read_to_string(e.path().join("max_brightness"))
                    .ok()?
                    .trim()
                    .parse()
                    .ok()?;
                return Some((e.path(), max));
            }
        }
        None
    }

    pub fn set_torch(on: bool) {
        if let Some((p, max)) = find_led(&["flash", "torch"]) {
            let val = if on { max.to_string() } else { "0".into() };
            if std::fs::write(p.join("brightness"), &val).is_err() {
                let _ = std::process::Command::new("sudo")
                    .args([
                        "-n",
                        "/usr/libexec/cheip/cheip-helper",
                        "torch",
                        if on { "1" } else { "0" },
                    ])
                    .status();
            }
        }
    }

    pub fn set_brightness(v: f32) {
        let Ok(rd) = std::fs::read_dir("/sys/class/backlight") else { return };
        for e in rd.flatten() {
            let max: f32 = std::fs::read_to_string(e.path().join("max_brightness"))
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0.0);
            if max > 0.0 {
                let val = (v.clamp(0.05, 1.0) * max).round() as u32;
                let _ = std::fs::write(e.path().join("brightness"), val.to_string());
                break;
            }
        }
    }
}

pub mod ctl_rotate {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicU32, Ordering};

    static SENSOR_DEG: AtomicU32 = AtomicU32::new(0);

    pub fn sensor_deg() -> u32 {
        SENSOR_DEG.load(Ordering::Relaxed)
    }

    pub fn start_accel_listener() {
        std::thread::spawn(|| {
            let Ok(mut child) = Command::new("stdbuf")
                .args(["-oL", "monitor-sensor", "--accel"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };
            let Some(stdout) = child.stdout.take() else { return };
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Some(pos) = line.find("Accelerometer orientation changed:") {
                    let val = line[pos + "Accelerometer orientation changed:".len()..].trim();
                    let deg = match val {
                        "normal" => 0,
                        "right-up" => 270,
                        "bottom-up" => 180,
                        "left-up" => 90,
                        _ => continue,
                    };
                    SENSOR_DEG.store(deg, Ordering::Relaxed);
                }
            }
        });
    }
}

pub mod controller {
    use crate::{AppWindow, Cam};
    use slint::ComponentHandle;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TOAST_GEN: AtomicU64 = AtomicU64::new(0);

    pub fn toast(ui: &AppWindow, msg: &str) {
        let g = TOAST_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        ui.global::<Cam>().set_toast_text(msg.into());
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(2400));
            if TOAST_GEN.load(Ordering::SeqCst) == g {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(u) = weak.upgrade() {
                        u.global::<Cam>().set_toast_text("".into());
                    }
                });
            }
        });
    }
}

/// Native 2-finger pinch-to-zoom reader via touchscreen evdev multi-touch slots.
fn start_pinch_listener(ui: &AppWindow) {
    use std::io::Read;
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        // Find touchscreen /dev/input/eventN
        let mut dev_path = None;
        if let Ok(rd) = std::fs::read_dir("/sys/class/input") {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.starts_with("event") {
                    continue;
                }
                if let Ok(dev_name) = std::fs::read_to_string(e.path().join("device/name")) {
                    let low = dev_name.to_lowercase();
                    if low.contains("touchscreen") || (low.contains("touch") && !low.contains("remote")) {
                        dev_path = Some(format!("/dev/input/{name}"));
                        break;
                    }
                }
            }
        }
        let Some(path) = dev_path else { return };
        let Ok(mut f) = std::fs::File::open(&path) else { return };

        #[repr(C)]
        #[derive(Clone, Copy)]
        struct InputEvent {
            tv_sec: i64,
            tv_usec: i64,
            ev_type: u16,
            code: u16,
            value: i32,
        }
        const EV_SYN: u16 = 0;
        const EV_ABS: u16 = 3;
        const ABS_MT_SLOT: u16 = 0x2f;
        const ABS_MT_POSITION_X: u16 = 0x35;
        const ABS_MT_POSITION_Y: u16 = 0x36;
        const ABS_MT_TRACKING_ID: u16 = 0x39;

        let mut slot: usize = 0;
        let mut active = [false; 4];
        let mut px = [0i32; 4];
        let mut py = [0i32; 4];
        let mut start_dist: f32 = 0.0;
        let mut base_zoom: f32 = 1.0;
        let mut cur_zoom: f32 = 1.0;
        let mut pinching = false;

        let mut buf = [0u8; std::mem::size_of::<InputEvent>()];
        while f.read_exact(&mut buf).is_ok() {
            let ev: InputEvent = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const InputEvent) };
            if ev.ev_type == EV_ABS {
                match ev.code {
                    ABS_MT_SLOT => {
                        if (ev.value as usize) < 4 {
                            slot = ev.value as usize;
                        }
                    }
                    ABS_MT_TRACKING_ID => {
                        active[slot] = ev.value >= 0;
                    }
                    ABS_MT_POSITION_X => px[slot] = ev.value,
                    ABS_MT_POSITION_Y => py[slot] = ev.value,
                    _ => {}
                }
            } else if ev.ev_type == EV_SYN {
                if active[0] && active[1] {
                    let dx = (px[1] - px[0]) as f32;
                    let dy = (py[1] - py[0]) as f32;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 40.0 {
                        if !pinching {
                            pinching = true;
                            start_dist = dist;
                            base_zoom = cur_zoom;
                        } else if start_dist > 40.0 {
                            let next = (base_zoom * (dist / start_dist)).clamp(1.0, 5.0);
                            if (next - cur_zoom).abs() >= 0.03 {
                                cur_zoom = next;
                                let w = weak.clone();
                                let _ = slint::invoke_from_event_loop(move || {
                                    if let Some(u) = w.upgrade() {
                                        u.global::<Cam>().set_zoom(next);
                                    }
                                });
                            }
                        }
                    }
                } else {
                    if pinching {
                        pinching = false;
                        // Sync cur_zoom from UI in case user tapped +/- or switched lens
                        let w = weak.clone();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(u) = w.upgrade() {
                                let _ = u.global::<Cam>().get_zoom();
                            }
                        });
                    }
                }
            }
        }
    });
}

fn load_latest_thumb(ui: &AppWindow) {
    let dir = files::home().join("Pictures/Camera");
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    let mut best: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for e in rd.flatten() {
        let p = e.path();
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if ext != "jpg" && ext != "jpeg" && ext != "png" {
            continue;
        }
        if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
            if best.as_ref().is_none_or(|(bt, _)| m > *bt) {
                best = Some((m, p));
            }
        }
    }
    if let Some((_, p)) = best {
        if let Ok(img) = image::open(&p) {
            let t = img.thumbnail(128, 128).to_rgba8();
            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                t.as_raw(),
                t.width(),
                t.height(),
            );
            let cam = ui.global::<Cam>();
            cam.set_last_photo(slint::Image::from_rgba8(buf));
            cam.set_has_last_photo(true);
        }
    }
}

fn main() {
    if std::env::var_os("SLINT_BACKEND").is_none() {
        std::env::set_var("SLINT_BACKEND", "winit-femtovg");
    }
    if let Ok(backend) = i_slint_backend_winit::Backend::builder()
        .with_window_attributes_hook(|attrs| {
            use winit::platform::wayland::WindowAttributesExtWayland;
            attrs.with_name("cerro-camera", "cerro-camera")
        })
        .build()
    {
        let _ = slint::platform::set_platform(Box::new(backend));
    }
    ctl_rotate::start_accel_listener();

    let ui = AppWindow::new().expect("failed to create AppWindow");
    load_latest_thumb(&ui);
    ctl_cam::wire(&ui);
    start_pinch_listener(&ui);

    // Fullscreen camera (covers top bar so UDC pure-black cutout sits directly over physical lens)
    ui.window().set_fullscreen(true);
    let _ = ui.show();
    let w_start = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
        if let Some(u) = w_start.upgrade() {
            let sf = u.window().scale_factor();
            if sf > 0.2 {
                u.global::<Cam>().set_ui_scale(sf);
            }
            u.window().request_redraw();
            ctl_cam::start(&u);
        }
    });
    for ms in [150u64, 400, 900] {
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(ms), move || {
            if let Some(u) = w.upgrade() {
                let sf = u.window().scale_factor();
                if sf > 0.2 {
                    u.global::<Cam>().set_ui_scale(sf);
                }
                u.window().request_redraw();
            }
        });
    }

    ui.window().on_close_requested(|| {
        ctl_cam::stop();
        slint::CloseRequestResponse::HideWindow
    });

    let _ = ui.run();
    ctl_cam::stop();
}
