# Nubia Z60 Ultra (`cerro` / `NX721J`) — Arch Linux ARM (`aarch64`) + Phosh 120 Hz

**[English](README.md) | [Русский](README.ru.md)**

> **UEFI Firmware Required:** This project boots via our custom EDK2 UEFI with 10 GiB RAM support and triple-boot menu:
> 👉 **[param0/Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI)**

Mainline **Linux `7.2.0-rc5`** + **Arch Linux ARM (`aarch64`)** + **Phosh 0.59** for **Nubia Z60 Ultra (`cerro` / `NX721J`, Qualcomm SM8650 / Snapdragon 8 Gen 3)**, triple-booting alongside stock Android and **AERA Recovery**.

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

---

## Step-by-Step Installation Guide (Using AERA Recovery)

### Prerequisites
- Unlocked bootloader on **Nubia Z60 Ultra (`NX721J`)**
- **AERA Recovery** flashed to `recovery_a`
- **[Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI)** (`boot-uefi-cerro.img`)
- Files from **[Releases](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)**: `Image`, `sm8650-nubia-cerro.dtb`, `modules-7.2.0-rc5-cerro-arch.tar.gz`, `cerro-arch-extras.tar.gz`
- Official [ArchLinuxARM-aarch64-latest.tar.gz](http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz)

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
