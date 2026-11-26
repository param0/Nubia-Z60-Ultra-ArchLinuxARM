# Nubia Z60 Ultra (`cerro` / `NX721J`) — Arch Linux ARM (`aarch64`) + Phosh 120 Hz

**[English](README.md) | [Русский](README.ru.md)**

> **UEFI Firmware Required:** This project boots via our custom EDK2 UEFI with 10 GiB RAM support and triple-boot menu:
> 👉 **[param0/Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI)**

Mainline **Linux `7.2.0-rc5`** + **Arch Linux ARM (`aarch64`)** + **Phosh 0.59** for **Nubia Z60 Ultra (`cerro` / `NX721J`, Qualcomm SM8650 / Snapdragon 8 Gen 3)**, triple-booting alongside stock Android and **[AERA Recovery](https://github.com/param0/aera-cerro-build)**.

Prebuilt kernel (`Image`), Device Tree (`sm8650-nubia-cerro.dtb`), kernel modules (`modules-7.2.0-rc5-cerro-arch.tar.gz`), audio topology, UCM2, gestures, and systemd services are available in **[Releases](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)**.

---

## Hardware Status: What Works & What Doesn't

| Subsystem | Status | Notes |
|---|---|---|
| **Display (Raydium RM692H0 OLED)** | Working | Native **1116×2480 @ 120 Hz**, DSC, zero artifacts, brightness control (`ae94000.dsi.0`) |
| **GPU (Adreno 750)** | Working | Hardware Freedreno OpenGL ES 3.2 (`FD750`) + Turnip Vulkan, GMU v4.2.20 |
| **RAM** | Working | Full **10 GiB (`9.8 GiB` usable)** via [Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI) |
| **Touchscreen (Goodix Berlin-D)** | Working | Multi-touch + orientation-aware edge Back gesture (`cerro-back-gesture`) |
| **Wi-Fi 7 (`wlp1s0`, WCN7850)** | Working | Full speed PCIe Wi-Fi (`ath12k`) |
| **Bluetooth 5.4 (`hci0`)** | Working | Firmware `BTFW.HAMILTON.2.0.1` |
| **4G LTE Mobile Data & SMS** | Working | Auto-connects via `ModemManager` (`qmapmux0.0`), fixed IPA v5.5 RX endpoints (`EP 24 / EP 22`), auto SIM `icc→uicc` recovery |
| **Audio: Stereo Speakers & Earpiece** | Working | 2× AW88261 smart PAs (`SM8650-CERRO-tplg-sd1-mic.bin`), PipeWire `HiFi (Mic, Speaker)` & `HiFi (Earpiece, Mic)` |
| **Audio: Handset Microphone** | Working | `AMIC1` via `TX_CODEC_DMA_TX_3` (DAI 120) + `SWR_MIC0` (`LPASS v9.2`), works in apps & VoIP/Telegram |
| **Battery & Charging** | Working | `qcom_battmgr` percentage & charging status in Phosh top bar |
| **USB-C OTG & Charging** | Working | Dual-role OTG (`dr_mode = "otg"`, `usb-role-switch`) + `exfat.ko` & `ntfs3.ko` (tested with 120 GB Type-C flash drive) |
| **Phosh 0.59 + Stevia OSK** | Working | Docked / Undocked quick-setting toggle (`Chassis: tablet`), smooth 120 Hz UI |
| **First-boot display handoff** | Quirk | On cold boot, press Power off + on once for RM692H0 to complete UEFI handoff (`0xff → 0x9c`) |
| **Cellular Voice Call Audio** | Not yet | Mainline SM8650 AudioReach lacks ADSP↔Modem VCPM voice calibration table (`VCCD`) & VoLTE/IMS; VoIP calls (Telegram/SIP) work fully |
| **Auto-Rotation (Accelerometer)** | Not yet | ST LSM6DSO is on ADSP SEE/FastRPC (no mainline FastRPC→IIO bridge yet); manual rotation works in Quick Settings |
| **Cameras** | Not yet | CAMSS/CCI enabled in DTS, sensor drivers (IMX800/OV64B/OV50E) not yet upstreamed |

---

## Key Fixes Included in This Release

1. **Native 120 Hz RM692H0 OLED Fix (`kernel/drivers/panel-raydium-rm692h0.c`):**
   - Removed `MIPI_DSI_MODE_NO_EOT_PACKET` (vendor panel requires EOT packets), kept `MIPI_DSI_MODE_LPM` during DCS/backlight commands, and set initial `0x51` brightness to `3515`.
2. **4G LTE Data Plane RX Fix (`drivers/net/ipa/data/ipa_data-v5.5.c`):**
   - Fixed upstream mainline Linux IPA v5.5 copy-paste bug from v5.0: `IPA_ENDPOINT_AP_MODEM_RX` `23 → 24` and `IPA_ENDPOINT_MODEM_AP_RX` `21 → 22`. Fixes both 4G LTE `RX = 0` and `systemctl reboot` hangs.
   - Added `/etc/udev/rules.d/99-cerro-ipa-pm.rules` (`power/control=on` for `3f40000.ipa`).
3. **Handset Microphone & Earpiece (`audio/SM8650-CERRO-tplg-sd1-mic.bin` + `audio/ucm2/`):**
   - Patched topology `MultiMedia2 Capture` from `TERTIARY_MI2S_TX` to `TX_CODEC_DMA_TX_3` (DAI 120, `HW_IF_TYPE=1`, `IDX=4`, SHA256 `67a093d0...`).
   - Fixed SM8650 LPASS v9.2 UCM2 mixer routing (`SWR_MIC4 → SWR_MIC0`, `ADC_LP → ADC_NORMAL`, `ADC1 Volume 20`, `TX_DEC0 Volume 108`).
4. **USB-C OTG Dual-Role (`kernel/dts/sm8650-nubia-cerro.dts`):**
   - Enabled `dr_mode = "otg"`, `usb-role-switch`, `role-switch-default-mode = "peripheral"`, and built `exfat.ko` + `ntfs3.ko`.
5. **Orientation-Aware Edge Back Gesture (`gestures/cerro-back-gesture.c`):**
   - Reads Goodix touchscreen directly, checks Mutter `DisplayConfig` for Portrait vs Landscape orientation, closes Stevia OSK first if open, otherwise sends Back (`Alt+Left` / `XF86Back`).

## The Fixes, and Why Each Is Needed

All of these were diagnosed directly on the device (kernel `dmesg`, QMI/IPA/ADSP diagnostics, ALSA UCM2, and live hardware testing):

| # | Fix | Symptom without it |
|---|---|---|
| 1 | `panel-raydium-rm692h0.c`: drop `NO_EOT_PACKET`, keep `MIPI_DSI_MODE_LPM`, set `0x51` = `3515` | Native 120 Hz OLED stays completely black (`power_mode=0xff ret=-61`) |
| 2 | `ipa_data-v5.5.c`: `AP_MODEM_RX` `23 → 24`, `MODEM_AP_RX` `21 → 22` + `99-cerro-ipa-pm.rules` | 4G LTE gets IPv4 & sends TX packets, but `RX = 0` (100% packet loss) and `systemctl reboot` hangs |
| 3 | `cerro-modem-init.sh`: auto `uim-sim-power-off/on` if SIM falls back to `icc` | SIM occasionally stuck in 2G `icc` mode (`sim-missing` in ModemManager) after hard resets |
| 4 | `SM8650-CERRO-tplg-sd1-mic.bin`: `TERTIARY_MI2S_TX` (21) → `TX_CODEC_DMA_TX_3` (120) | Microphone captures total silence (`rms = 0`) |
| 5 | UCM2 `HiFi.conf`: `SWR_MIC4 → SWR_MIC0`, `ADC_LP → ADC_NORMAL`, exact control names + gain boost | On SM8650 LPASS v9.2, `SWR_MIC4` gives only a power-on pop then zeros; `alsaucm` fails on wrong names |
| 6 | `sm8650-nubia-cerro.dts`: `dr_mode = "otg"`, `usb-role-switch`, `exfat.ko` + `ntfs3.ko` | USB-C flash drives (e.g. 120 GB exFAT/NTFS) are never powered or detected |
| 7 | `mkfs.ext4 -O ^orphan_file` + ADB flash + online `resize2fs` | AERA Recovery `e2fsck 1.46.6` rejects modern ext4 `FEATURE_C12`; UEFI Mass Storage hits 90s watchdog |
| 8 | `pacman.conf`: `DisableSandbox`, `IgnorePkg = linux-aarch64` + full `pacman -Syu` | `pacman` fails with Landlock sandbox error; partial upgrades break `kgx`/`gnome-control-center` |
| 9 | Replace `squeekboard` with `stevia 0.59` + `cerro-back-gesture.c` | OSK fails to open or renders tiny; no edge back gesture or OSK swipe-to-close |
| 10 | Mask `systemd-backlight`, add `cerro-brightness.service`, `hostnamectl chassis tablet` | Screen boots dim (`140`); `chassis handset` hides Phosh's Docked/Undocked quick-setting toggle |

<details>
<summary><b>Technical Deep-Dive: Every Problem Encountered, Root Cause & Exact Fix (Click to expand)</b></summary>

### 1. Native 120 Hz Raydium RM692H0 OLED Black Screen Fix (`panel-raydium-rm692h0.c`)
- **Problem:** With the initial `LOA_Nubia_Z60U` panel driver, DRM initialized but the OLED stayed completely black (`power_mode=0xff ret=-61`).
- **Root Cause:** Comparing against the vendor panel DTSI revealed three mismatches:
  1. The vendor panel expects End-of-Transmission packets (`qcom,mdss-dsi-tx-eot-append`), whereas the driver set `MIPI_DSI_MODE_NO_EOT_PACKET`.
  2. Vendor DTSI specifies `qcom,bl-dcs-cmd-state = "dsi_lp_mode"` and `qcom,bl-dsc-cmd-state = "dsi_lp_mode"`, but `MIPI_DSI_MODE_LPM` was being cleared before DCS enable & brightness updates.
  3. Initial brightness register `0x51` was too low on bring-up.
- **Fix:** Removed `MIPI_DSI_MODE_NO_EOT_PACKET`, preserved `MIPI_DSI_MODE_LPM` across `rm692h0_enable()` and `rm692h0_bl_update_status()`, and initialized `0x51` to `0x0d, 0xbb` (`3515`). Result: native **`1116×2480 @ 120 Hz` (`power_mode=0x9c ret=0`), zero artifacts, full Adreno 750 (`FD750`) OpenGL ES 3.2 + Turnip Vulkan acceleration**.

### 2. 4G LTE Data Plane `RX = 0` & Soft-Reboot Hang Fix (`ipa_data-v5.5.c`)
- **Problem:** The modem registered on 4G LTE (YOTA `250 11`, 68% signal, CS+PS attached) and `qmapmux0.0` received a valid IPv4 address, gateway, and DNS — packets went out (`TX > 0`), but **zero packets came back (`RX = 0`)**. Furthermore, `systemctl reboot` hung at shutdown.
- **Root Cause:** Upstream mainline Linux `drivers/net/ipa/data/ipa_data-v5.5.c` copied IPA v5.0 endpoint numbers verbatim (`AP_MODEM_RX = EP 23`, `MODEM_AP_RX = EP 21`). On SM8650 (IPA v5.5), `APPS_WAN_CONS` is **EP 24** (EP 23 is `APPS_WAN_COAL_CONS`) and `Q6_WAN_CONS` is **EP 22**. Linux was listening on the wrong hardware RX pipe and timing out on GSI channel STOP during reboot!
- **Fix:** Patched `IPA_ENDPOINT_AP_MODEM_RX` `23 → 24` and `IPA_ENDPOINT_MODEM_AP_RX` `21 → 22` in `ipa_data-v5.5.c`, rebuilt `ipa.ko`, and added `/etc/udev/rules.d/99-cerro-ipa-pm.rules` (`power/control=on` for `3f40000.ipa`). Result: **0% packet loss (77 ms ping to 8.8.8.8), HTTPS/HTTP2 working, automatic NTP time sync over 4G LTE, and clean `systemctl reboot`**.
- **SIM Slot Recovery (`cerro-modem-init.sh`):** After hard resets, SIM Slot 1 occasionally enumerated in legacy 2G `icc` mode (`Num apps: 0`). Added automatic `uim-sim-power-off=1` → `uim-sim-power-on=1` recovery before `ModemManager` starts, reliably activating `uicc` (USIM) on every boot.

### 3. Stereo Speakers, Earpiece & Handset AMIC1 Microphone (`SM8650-CERRO-tplg-sd1-mic.bin` + UCM2)
- **Speakers:** Deployed AW88261 smart PA firmware (`aw882xx_acf.bin`), SD1 topology, and ALSA UCM2 symlink (`Nubia-Z60Ultra-cerro.conf → SM8650-CERRO.conf`), enabling dual AW88261 stereo output (`Music`) and single Left handset receiver (`Earpiece`).
- **Microphone Root Cause #1 (Topology):** The stock SD1 topology wired `MultiMedia2 Capture` to `TERTIARY_MI2S_TX` (DAI 21), which is silent on Z60U. We patched the binary AudioReach topology (`AR_TKN_DAI_INDEX 21 → 120`, `MODULE_ID_I2S_SOURCE 0x0700100B → MODULE_ID_CODEC_DMA_SOURCE 0x07001024`, `HW_IF_TYPE 6 → 1`, `HW_IF_IDX 2 → 4`, strings → `TX_CODEC_DMA_TX_3`), producing exact SHA256 `67a093d0...`.
- **Microphone Root Cause #2 (UCM2 & LPASS v9.2):** Even after loading the new topology, recording produced only an initial ADC pop followed by digital zeros (`rms = 0.4`). Inspecting `sound/soc/codecs/lpass-tx-macro.c` (`tx_audio_map_v9_2`) and scanning `TX SMIC MUX0` revealed that on SM8650 `LPASS v9.2`, `ADC1_OUTPUT` (`TX SWR_INPUT0`) maps to **`SWR_MIC0`** (not `SWR_MIC4` as on older chips). Fixing UCM2 control names (`ADC1_MIXER Switch`, `ADC1 Switch/Volume`, `TX_DEC0 Volume`), switching `SWR_MIC4 → SWR_MIC0` and `ADC_LP → ADC_NORMAL`, and boosting gain (`ADC1 Volume 20`, `TX_DEC0 Volume 108`) brought live PipeWire mic capture to clean `rms ≈ 2024, peak ≈ 11676`.

### 4. USB-C OTG Dual-Role + exFAT/NTFS3 + Charging
- **Problem:** `&usb_1` in `sm8650-nubia-cerro.dts` was hardcoded to `dr_mode = "peripheral"`, so USB-C flash drives were never powered or detected.
- **Fix:** Switched `&usb_1` to `dr_mode = "otg"`, `usb-role-switch`, `role-switch-default-mode = "peripheral"`, wired `&usb_1_dwc3_hs` and `&usb_dp_qmpphy_out` to `pmic_glink`, and built `exfat.ko` + `ntfs3.ko` modules. Verified live detection of a **120 GB Type-C flash drive** alongside normal charging.

### 5. Arch Linux ARM, Phosh 0.59, Gestures & Quality-of-Life Fixes
- **Rootfs Flashing & Ext4 `orphan_file`:** AERA Recovery's `e2fsck 1.46.6` rejected modern ext4 `FEATURE_C12` (`orphan_file`). Creating the 6 GiB `archroot.img` with `mkfs.ext4 -O ^orphan_file`, flashing via ADB (~230 MB/s), and running `resize2fs` online inside Arch solved it cleanly.
- **`pacman` & Partial Upgrades:** Added `DisableSandbox` and `IgnorePkg = linux-aarch64` in `/etc/pacman.conf`, synced clock, populated `archlinuxarm` keyring, and ran a full `pacman -Syu` to resolve `glib2`/`gtk4` symbol mismatches.
- **On-Screen Keyboard:** Replaced deprecated `squeekboard` with native **`stevia 0.59`** (`screen-keyboard-enabled=true`, `ignore-hw-keyboards=true`).
- **Wi-Fi + USB Routing:** Extracted WCN7850 `board.bin` and removed `Gateway=` from `10-usb0.network` so USB Ethernet never hijacks Wi-Fi or 4G LTE default routes.
- **Chassis & Brightness:** Masked `systemd-backlight@backlight:ae94000.dsi.0.service` (which restored dark `140` brightness), added `cerro-brightness.service` (`2400`), and set `hostnamectl chassis tablet` so Phosh keeps the **Docked / Undocked** toggle in Quick Settings.
- **Edge Back Gesture (`cerro-back-gesture.c`):** Runs as `alarm` (`input` group), reads Goodix `/dev/input/event2`, queries `org.gnome.Mutter.DisplayConfig` to adapt swipe edges for Portrait vs Landscape, closes Stevia OSK first via `sm.puri.OSK0.SetVisible false`, and sends `wtype -M alt -k Left -m alt` + `XF86Back`.

### 6. Cellular Voice Call Audio Research (Planned for v1.1)
- Extracted stock `MTP_acdb_cal.acdb` read-only from Android `super/vendor_a`, built a `/dev/cerro_apm` GPR bridge in `snd-q6apm.ko` and `voice_bypass` in `q6apm-lpass-dais.ko`.
- Successfully executed `OPEN → CONNECT → SET_CFG (VCPM VSID + TX_DEV_PP_CHANNEL_INFO + 19 ACDB params) → PREPARE → START → STOP → CLOSE` with `AR_EOK (0)` on all SM8650 `VOICE_CALL_RX/TX` subgraphs while locking `AW88261` onto the voice I2S clock.
- Querying `VCPM_PARAM_ID_ACTIVE_CAL_KEYS` via `APM_CMD_GET_CFG` during a live call returned `AR_ENOTREADY (0x13)`, proving ADSP `VCPM` additionally requires registering the DMA-mapped `VCCD` calibration table (`VCPM_PARAM_ID_CAL_TABLE`). Deferred cleanly to `v1.1` so `v1.0` keeps PipeWire media + mic + VoIP 100% stable.

</details>

---

## Step-by-Step Installation Guide (Using AERA Recovery)

### Prerequisites
- Unlocked bootloader on **Nubia Z60 Ultra (`NX721J`)**
- **[AERA Recovery](https://github.com/param0/aera-cerro-build)** flashed to `recovery_a`
- **[Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI)** (`boot-uefi-cerro.img`)
- Files from **[Releases](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)**:
  - **Recommended (Pre-configured full system, ~1.53 GiB):** `cerro-archlinux-phosh-v1.0.0.tar.zst`, `Image`, `sm8650-nubia-cerro.dtb`, `install-cerro-arch.sh`
  - **Manual / from scratch:** `Image`, `sm8650-nubia-cerro.dtb`, `modules-7.2.0-rc5-cerro-arch.tar.gz`, `cerro-arch-extras.tar.gz`, plus official [ArchLinuxARM-aarch64-latest.tar.gz](http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz)

---

### Quick Install (Recommended — Pre-Configured Full Rootfs via AERA Recovery)

After completing **Step 1 (Partitioning `esp` + `archroot`)** below, download `cerro-archlinux-phosh-v1.0.0.tar.zst`, `Image`, `sm8650-nubia-cerro.dtb`, and `install-cerro-arch.sh` from **[Releases](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)** into one folder on your Linux PC, boot the phone into **AERA Recovery**, connect USB-C, and run:

```bash
chmod +x install-cerro-arch.sh
./install-cerro-arch.sh cerro-archlinux-phosh-v1.0.0.tar.zst
```

This single script builds `archroot.img`, mounts `esp`, backs up Android `boot_a` & AERA `recovery_a`, installs `systemd-boot` + `Image` + `sm8650-nubia-cerro.dtb`, and flashes the full pre-configured **Arch Linux ARM + Phosh 0.59 + Stevia + 120 Hz + 4G LTE + Audio/Mic + OTG + Gestures** system over ADB (~230 MB/s).

Then flash `boot-uefi-cerro.img` to `boot_a`, reboot into **Arch Linux**, and expand the root partition online:
```bash
sudo resize2fs /dev/disk/by-partlabel/archroot
```
- **Default login:** user `alarm`, password `0000` (`root` password: `root`). Change both passwords after first login!

---

### Step 1: Partitioning (`esp` + `archroot`) in AERA Recovery

> **Warning:** Shrinking `userdata` requires formatting `userdata` (back up all personal Android data first!).

1. Boot into **AERA Recovery** and connect USB-C to your PC.
2. Inspect `/dev/block/sda` partition layout via ADB:
   ```bash
   adb shell "sgdisk --print /dev/block/sda"
   ```
3. Shrink `userdata` (typically `sda12`) to leave ~52 GiB free at the end of `sda` (e.g., 512 MiB for `esp` + ~51 GiB for `archroot`), then create the two GPT partitions:
   - **`esp`** (`sda13`, 512 MiB, GPT type `EF00` EFI System Partition, label `esp`)
   - **`archroot`** (`sda14`, 50+ GiB, GPT type `8300` Linux filesystem, label `archroot`)
   ```bash
   # Format ESP as FAT32 and archroot as ext4
   adb shell "mkfs.vfat -F 32 -n ESP /dev/block/by-name/esp"
   adb shell "mke2fs -t ext4 -L archroot /dev/block/by-name/archroot"
   ```

---

### Step 2: Mount ESP & Set Up Triple-Boot (`systemd-boot` + Android + AERA Recovery)

In **AERA Recovery** via ADB:
```bash
adb shell "mkdir -p /tmp/esp && mount /dev/block/by-name/esp /tmp/esp"
adb shell "mkdir -p /tmp/esp/EFI/linux /tmp/esp/EFI/android /tmp/esp/EFI/recovery /tmp/esp/loader/entries"

# Back up stock Android boot_a & AERA recovery_a onto ESP for triple-boot
adb shell "dd if=/dev/block/by-name/boot_a of=/tmp/esp/EFI/android/boot.img bs=4M"
adb shell "dd if=/dev/block/by-name/recovery_a of=/tmp/esp/EFI/recovery/recovery.img bs=4M"

# Push Linux kernel, DTB, and systemd-boot configs
adb push Image /tmp/esp/EFI/linux/Image
adb push sm8650-nubia-cerro.dtb /tmp/esp/EFI/linux/sm8650-nubia-cerro.dtb
adb push system/systemd-boot/arch.conf /tmp/esp/loader/entries/arch.conf
adb push system/systemd-boot/loader.conf /tmp/esp/loader/loader.conf
```
*(You will also copy `/usr/lib/systemd/boot/efi/systemd-bootaa64.efi` from the Arch rootfs to `/tmp/esp/EFI/linux/bootaa64.efi` in Step 3.)*

---

### Step 3: Build & Flash Arch Linux ARM Rootfs via AERA Recovery ADB

To avoid slow transfers or UEFI watchdog resets, build a 6 GiB `archroot.img` locally on your Linux PC and flash it directly to `archroot` over AERA Recovery ADB (~230 MB/s):

```bash
# On your Linux PC:
truncate -s 6G archroot.img
mkfs.ext4 -O ^orphan_file -L archroot archroot.img
mkdir -p /tmp/cerro-root
sudo mount -o loop archroot.img /tmp/cerro-root

# Extract official Arch Linux ARM rootfs + our kernel modules & extras
sudo bsdtar -xpf ArchLinuxARM-aarch64-latest.tar.gz -C /tmp/cerro-root
sudo tar -xzf modules-7.2.0-rc5-cerro-arch.tar.gz -C /tmp/cerro-root
sudo tar -xzf cerro-arch-extras.tar.gz -C /tmp/cerro-root/root/

# Copy systemd-boot EFI binary to host for ESP
cp /tmp/cerro-root/usr/lib/systemd/boot/efi/systemd-bootaa64.efi ./bootaa64.efi

# Disable pacman sandbox (needed on mainline kernels) & ignore stock kernel package
sudo sed -i 's/^#DisableSandbox/DisableSandbox/; s/^#IgnorePkg.*/IgnorePkg = linux-aarch64/' /tmp/cerro-root/etc/pacman.conf

# Add ESP mount to fstab
echo "PARTLABEL=esp /boot/efi vfat defaults,umask=0077 0 2" | sudo tee -a /tmp/cerro-root/etc/fstab
echo "PARTLABEL=modem_a /mnt/modem_a vfat ro,nofail 0 0" | sudo tee -a /tmp/cerro-root/etc/fstab

sudo umount /tmp/cerro-root

# Push systemd-bootaa64.efi to ESP and flash archroot.img via AERA Recovery ADB
adb push bootaa64.efi /tmp/esp/EFI/linux/bootaa64.efi
adb shell "umount /tmp/esp"
adb push archroot.img /tmp/archroot.img
adb shell "dd if=/tmp/archroot.img of=/dev/block/by-name/archroot bs=4M && sync && rm /tmp/archroot.img"
```

Now flash **`boot-uefi-cerro.img`** from **[Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/releases)** to `boot_a` and reboot!

---

### Step 4: First-Boot Setup Inside Arch Linux ARM

1. Select **Arch Linux** in the UEFI BootMenu. *(Press Power off + on once if the screen stays dark on cold boot.)*
2. Expand the root filesystem online to use all ~51 GiB:
   ```bash
   sudo resize2fs /dev/disk/by-partlabel/archroot
   ```
3. Initialize `pacman` keyring and install Phosh + Stevia + Modem/Audio tools:
   ```bash
   sudo pacman-key --init && sudo pacman-key --populate archlinuxarm
   sudo pacman -Syu
   sudo pacman -S phosh phoc stevia gnome-console gnome-control-center \
     networkmanager modemmanager libqmi pipewire pipewire-alsa pipewire-pulse \
     wireplumber alsa-ucm-conf alsa-utils wtype
   ```
4. Extract Qualcomm firmware (`adsp*`, `cdsp*`, `modem*`, `ipa_fws*`, `battmgr.jsn`, `aw882xx_acf.bin`, WCN7850 `board.bin`) from your phone's `modem_a` / `dsp_a` / `vendor_a` into `/lib/firmware/qcom/sm8650/` and `/lib/firmware/ath12k/WCN7850/hw2.0/`.
5. Install our audio topology, UCM2, back gesture daemon, and systemd units from `/root/` (`cerro-arch-extras.tar.gz`):
   ```bash
   sudo cp /root/audio/SM8650-CERRO-tplg-sd1-mic.bin /lib/firmware/qcom/sm8650/SM8650-CERRO-tplg.bin
   sudo mkdir -p /usr/share/alsa/ucm2/Qualcomm/sm8650/CERRO /usr/share/alsa/ucm2/conf.d/SM8650-CERRO
   sudo cp /root/audio/ucm2/*.conf /usr/share/alsa/ucm2/Qualcomm/sm8650/CERRO/
   sudo cp /root/audio/ucm2/*.conf /usr/share/alsa/ucm2/conf.d/SM8650-CERRO/
   sudo ln -sf SM8650-CERRO.conf /usr/share/alsa/ucm2/conf.d/sm8650/Nubia-Z60Ultra-cerro.conf
   sudo cp /root/audio/cerro-audio-route.sh /usr/local/bin/cerro-audio-route

   gcc -O2 /root/gestures/cerro-back-gesture.c -o /usr/local/bin/cerro-back-gesture
   sudo cp /root/system/systemd/*.sh /usr/local/sbin/
   sudo cp /root/system/systemd/*.service /etc/systemd/system/
   sudo cp /root/system/udev/99-cerro-ipa-pm.rules /etc/udev/rules.d/
   sudo cp /root/system/phoc/phoc.ini /etc/phosh/phoc.ini

   sudo hostnamectl chassis tablet
   sudo systemctl mask systemd-backlight@backlight:ae94000.dsi.0.service
   sudo systemctl enable NetworkManager ModemManager phosh \
     cerro-modem-init cerro-brightness cerro-back-gesture
   ```

---

## How to Build the Kernel From Source

```bash
git clone --depth 1 --branch v7.2-rc5 https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git linux-7.2
cd linux-7.2
git apply /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/cerro-linux-7.2.patch
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/dts/*.dts arch/arm64/boot/dts/qcom/
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/drivers/panel-raydium-rm692h0.c drivers/gpu/drm/panel/
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/drivers/cerro-phy-seq.inc drivers/pci/controller/dwc/
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/config-7.2.0-rc5-cerro-arch .config

make ARCH=arm64 LLVM=1 -j$(nproc) Image modules qcom/sm8650-nubia-cerro.dtb
```

## Credits
- **[param0/Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI)**
- [ycrrongos/LOA_Nubia_Z60U](https://github.com/ycrrongos/LOA_Nubia_Z60U) — SM8650 Nubia Z60 Ultra mainline bring-up reference
- Arch Linux ARM & Phosh / Mobian communities
- AERA Recovery
