<div align="center">

<img src="assets/banner.jpg" width="100%" alt="Arch Linux ARM with DenialWM on Nubia Z60 Ultra (cerro)"/>

# Nubia Z60 Ultra — Arch Linux ARM

**Daily-driver Mainline Linux 7.2 + Arch Linux ARM (`aarch64`) for Nubia Z60 Ultra (`cerro` / `NX721J`, Snapdragon 8 Gen 3 / SM8650).**

Clean, minimal base image preconfigured with **Denial Mobile**, **CheipOS 0.6.42**, **Phosh**, and **SDDM**, full 4-camera support with a native Rust camera app, 120 Hz OLED, cellular calls/SMS, auto-rotation, and cross-platform Windows / Linux / macOS installers.

![Kernel](https://img.shields.io/badge/Kernel-Mainline%207.2--rc5-283852?style=flat-square)
![Shells](https://img.shields.io/badge/Shells-Denial%20%7C%20CheipOS%20%7C%20Phosh-191D24?style=flat-square)
![Cameras](https://img.shields.io/badge/Cameras-4%20Sensors%20(0.5x%20%2F%201x%20%2F%203x%20%2F%20UDC)-283852?style=flat-square)
![Display](https://img.shields.io/badge/Display-1116x2480%20%40%20120Hz%20OLED-191D24?style=flat-square)
![Tools](https://img.shields.io/badge/Installer-Windows%20%7C%20Linux%20%7C%20macOS-283852?style=flat-square)

[English](README.md) · [Русский](README.ru.md) · [Releases](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases) · [UEFI Bootloader](https://github.com/param0/Nubia-Z60-Ultra-UEFI)

</div>

---

## Hardware Status

| Subsystem | Status | Notes |
| :--- | :---: | :--- |
| **Display & GPU** | Working | 1116×2480 @ **120 Hz** OLED, Adreno 750 (`freedreno` / Mesa Vulkan & OpenGL) |
| **Touchscreen** | Working | Goodix GT9916 (`goodix_berlin_spi`, 10-finger multitouch + pinch-to-zoom) |
| **4 Cameras** | Working | Ultrawide `0.5×` (OV50E40), Main `1×` (IMX800), Telephoto `3×` (OV64B), Front UDC (OV12D2Q) with HW AF/MF, EV, flash & `v4l2loopback` virtual cams |
| **Under-Display Camera Cutout** | Working | Scale-independent `#000000` OLED cutout in `cerro-camera` and Denial Mobile native overlay (`cerro_denial_desktop`) |
| **Wi-Fi 7 & Bluetooth** | Working | Qualcomm WCN7850 (`ath12k` + BlueZ HFP/A2DP) |
| **Cellular / Calls / SMS** | Working | ModemManager + `gnome-calls` + `cerro-call-proximity` (blanks screen & locks touch near ear) |
| **Audio & Microphones** | Working | WCD9395 + ALSA UCM2 tuned (`ADC1=15`, `TX_DEC0=98` — crisp voice without clipping) |
| **Sensors & Auto-Rotate** | Working | `iio-sensor-proxy` accelerometer + proximity (`cerro-denial-rotate` + camera EXIF orientation) |
| **USB-C / Charging / OTG** | Working | Fast charging, USB-C DisplayPort Alt-Mode, USB OTG |
| **Haptics** | Working | AW86927 linear resonant actuator |
| **Under-Display Fingerprint** | WIP / Blocked | Goodix GF95xx (`qup0_se3`) is TrustZone-owned (`goodixfp.mbn` QSEE TA + OLED LHBM required) |

---

## Pre-Installed Desktop Environments (Selectable in SDDM)

The release rootfs is **intentionally minimal and clean** — zero personal files, zero accounts, zero third-party bloat (no Steam, no Telegram, no VPN/proxy clients, no cached media), containing only the tuned mobile shells and core utilities:

1. **Denial Mobile** — modern Flutter Wayland mobile shell with our custom **native UDC cutout plugin** (`cerro_denial_desktop`), auto-rotation (`cerro-denial-rotate.service`), proximity screen-blanking in calls (`cerro-call-proximity.service`), and Russian/English keyboard.
2. **CheipOS 0.6.42** — Rust/Slint mobile shell patched for Nubia Z60 Ultra: full 4-camera support, `/dev/media` bwrap sandbox fix (Linux apps & floating windows work), full Russian translation (1111 strings), quick-settings & SMS fixes.
3. **Phosh** — classic GTK/Wayland mobile shell.
4. **Core Utilities** — native standalone **`cerro-camera`** (Rust + Slint, 4 lenses, tap-AF, PRO EV/MF sliders, 2-finger pinch-to-zoom, front screen-flash), **`cerro-vcam`** (`/dev/video20` Front + `/dev/video21` Main for video calls/circles in any app), **Alacritty + Zsh + Fastfetch**, **GNOME Calls**.

### Default Credentials (Change After First Boot!)

| Account | Username | Password |
| :--- | :---: | :---: |
| **User** | `alarm` | `alarm` |
| **Root** | `root` | `root` |

> On first boot, `cerro-firstboot.service` automatically generates fresh SSH host keys and resizes the ext4 filesystem to fill your allocated partition.

---

## Quick Install (Windows / Linux / macOS)

**You need:** custom Recovery (**AERA / TWRP / OrangeFox**) flashed to the `recovery` partition, 25 % battery or more, a data cable and a computer with 5 GB of free space.

1. Download [the installer archive](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/archive/refs/heads/main.zip) and **unpack all of it**.
2. Boot the phone into Recovery and connect it via USB-C.
3. Start the installer:

| OS | Run |
| :--- | :--- |
| **Windows** | Double-click `tools\install-cerro.cmd` (Python is downloaded if missing) |
| **Linux** | `./tools/install-cerro.sh` |
| **macOS** | `bash tools/install-cerro.sh` in Terminal |

The installer downloads and verifies the Arch image, UEFI and `adb` itself. No `fastboot`, fastboot driver, `zstd` or `openssl` is needed. Release files that are already in Downloads are reused.

### Menu

1. **Android + Arch with a data backup** — copies `/data` to the computer and verifies its checksum before anything is erased.
2. **Android + Arch, clean** — you choose how many GB Arch gets, Android gets the rest.
3. **Arch only, whole storage.**
4. **Update UEFI only** — for example after an Android update: the patch level is taken from its `boot.img`.
5. **Reinstall Arch only** — Android and its data stay.
6. **Restore Android data from the backup** — after the first Android setup it reinstalls the apps, then restores their data and internal storage.

> Items 1–3 erase Android data. Apps with hardware-protected keys (banks, Signal, authenticators) ask you to sign in again after item 6: those keys cannot be copied.

### If something goes wrong

- Until "Repartitioning" appears no data on the phone is changed: just run the installer again.
- After that leave the phone in Recovery and run the installer with the same item: it continues from where it stopped.
- Logs and copies of `boot`, `recovery`, the partition table and your data are in `cerro-install` in your home folder. Keep it until you know everything works.
- Installed with an older version of the script and the UEFI menu shows no Linux or Android? Run item 4 or 5: UEFI could not read the `esp` file system, the installer rebuilds it and keeps the files.
- Options for running without questions: `python3 tools/install-cerro.py --help`.

---

## Repository Structure

```text
├── assets/                    # Project icon and banner
├── cerro-camera/               # Standalone native Rust + Slint 4-camera app source
├── tools/
│   ├── install-cerro.{py,sh,cmd,command}    # Cross-platform multiboot auto-installer
│   ├── sync-patchlevel.{py,sh,cmd,command}  # Cross-platform Android patch-level sync
│   ├── mount-esp.{sh,cmd,command}           # One-click ESP mount helpers
│   ├── avbtool.py & testkey_rsa2048.pem     # Bundled AOSP AVB signing tools
├── kernel/                     # Mainline 7.2 DTS & kernel config
├── audio/                      # SM8650-CERRO ALSA UCM2 profiles
├── system/                     # Systemd services, udev, modprobe & camera helpers
└── gestures/                   # Touch & proximity automation scripts
```
