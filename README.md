<a href="https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=en"><img src="assets/banner.jpg" width="100%" alt="Arch Linux ARM on the nubia Z60 Ultra"></a>

# Arch Linux ARM on the nubia Z60 Ultra

Daily-driver Mainline Linux 7.2 and Arch Linux ARM (aarch64) on the nubia Z60 Ultra (cerro / NX721J): 120 Hz OLED, all four cameras, cellular calls & SMS, Wi-Fi 7, and Denial Mobile, CheipOS & Phosh shells.

**[Download release](../../releases/latest)** &nbsp;·&nbsp; **[Try the installer in your browser](https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=en#install)** &nbsp;·&nbsp; [Project page](https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=en) &nbsp;·&nbsp; [По-русски](README.ru.md)

## What works

<a href="https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=en#works"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/status-en-dark.svg"><img src="assets/status-en-light.svg" width="100%" alt="Arch Linux ARM on the nubia Z60 Ultra"></picture></a>

A blue tile works, an outlined one works partly, a grey one is not supported yet. On the [project page](https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=en#works) the tiles are clickable; the same details are listed below:

<details>
<summary><b>Detailed feature list</b></summary>
<br>

- **120 Hz Display**. 1116×2480 at 120 Hz with freedreno Vulkan/OpenGL acceleration and native under-display camera cutout.
- **Touchscreen**. Goodix GT9916 over SPI with multitouch, pinch-to-zoom and call proximity blanking.
- **All 4 cameras**. Ultrawide OV50E40, Main IMX800, Telephoto OV64B and Front UDC OV12D2Q in native cerro-camera plus v4l2loopback cams.
- **Wi-Fi 7 & BT**. Qualcomm WCN7850 (ath12k) plus BlueZ HFP/A2DP audio.
- **Calls & SMS**. Cellular data, voice calls via GNOME Calls, SMS and ear proximity blanking.
- **Audio & mic**. Stereo speakers and tuned ALSA UCM2 microphone profiles without clipping.
- **Sensors**. Accelerometer and proximity via iio-sensor-proxy for auto-rotation and camera EXIF.
- **USB-C & DP**. Fast charging, USB OTG and external display output over DisplayPort Alt-Mode.
- **Haptics**. Linear resonant actuator for tactile feedback and notifications.
- **Three shells**. Choose in SDDM: Denial Mobile, CheipOS 0.6.42 (Rust/Slint) and Phosh.
- **Fingerprint**. Goodix GF95xx under-display reader is TrustZone-owned and not available on mainline.
- **Clean image**. Zero personal files or bloat; first boot generates fresh SSH keys and expands ext4.

</details>

## Browser-based auto-installer (Windows / Linux / macOS)

Requires an unlocked bootloader and custom Recovery (AERA, TWRP or OrangeFox). No flash drive, no fastboot driver, no manual partitioning.

1. Download the [repository archive](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/archive/refs/heads/main.zip) and unpack all of it.
2. Run `install.cmd` on Windows (downloads Python and `adb`/`fastboot` automatically if missing), `./install.sh` on Linux, or `install.command` on macOS.
3. A step-by-step wizard opens in your browser: it detects the phone, downloads and verifies the latest GitHub release automatically, and runs the installation safely.

1. **Prepare the phone.** Unlock the bootloader, flash AERA, TWRP or OrangeFox to recovery, and charge to at least 25%.
2. **Run the auto-installer.** Unpack the archive and run <code>install.cmd</code> (Windows), <code>./install.sh</code> (Linux) or <code>install.command</code> (macOS).
3. **Pick layout and size.** Dual-boot with Android (with backup or clean), Arch only, or reinstall. The rootfs and UEFI download and verify automatically.

<details>
<summary><b>Command-line mode (without a browser)</b></summary>
<br>

```sh
./install.sh --console
```

Run `./install.sh --help` for all options.

</details>

<details>
<summary><b>Default accounts & shells</b></summary>
<br>

The clean v2.0.1 image ships with **Denial Mobile**, **CheipOS 0.6.42** and **Phosh** (selectable in SDDM), native **cerro-camera** (4 lenses), **cerro-vcam** (`/dev/video20`, `/dev/video21`), Alacritty and GNOME Calls.

Default credentials: `alarm` / `alarm` (`root` / `root`) — change after first boot.

</details>

## Questions

<details>
<summary><b>What are the default credentials?</b></summary>
<br>

User: <code>alarm</code> / <code>alarm</code>, root: <code>root</code> / <code>root</code>. Change them after first boot with <code>passwd</code>.

</details>

<details>
<summary><b>Can it run alongside Windows 11?</b></summary>
<br>

Yes! For triple-boot (Android + Arch Linux + Windows 11), use the <a href="https://param0.github.io/Nubia-Z60-Ultra-Windows/">Windows 11 Z60 Ultra installer</a> which partitions storage for all three systems at once.

</details>

<details>
<summary><b>Where are backups and logs stored?</b></summary>
<br>

In the <code>cerro-install</code> folder inside your home directory (backups of <code>boot</code>, partition table and Android data).

</details>

---

Other nubia Z60 Ultra (`cerro`) projects: [Windows 11](https://github.com/param0/Nubia-Z60-Ultra-Windows) · [UEFI Boot Menu](https://github.com/param0/Nubia-Z60-Ultra-UEFI) · [Infinity X 17](https://github.com/param0/infinity-x-cerro) · [uwuAOSP 17](https://github.com/param0/uwuaosp-cerro) · [AERA Recovery](https://github.com/param0/aera-cerro-build)
