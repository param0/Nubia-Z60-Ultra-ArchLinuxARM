#!/usr/bin/env bash
# One-command Arch Linux ARM + Phosh 120Hz installer for Nubia Z60 Ultra (cerro)
# Run on a Linux PC while the phone is booted into AERA Recovery (ADB connected).
set -euo pipefail

ROOTFS_TAR="${1:-cerro-archlinux-phosh-v1.0.0.tar.zst}"
IMG_SIZE="${IMG_SIZE:-8G}"

if [[ ! -f "$ROOTFS_TAR" ]]; then
  echo "Usage: $0 <cerro-archlinux-phosh-v1.0.0.tar.zst>"
  echo "If you downloaded split parts (.partaa / .partab), combine them first:"
  echo "  cat cerro-archlinux-phosh-v1.0.0.tar.zst.part* > cerro-archlinux-phosh-v1.0.0.tar.zst"
  exit 1
fi

for f in Image sm8650-nubia-cerro.dtb; do
  if [[ ! -f "$f" ]]; then
    echo "Missing $f in current directory (download it from Releases)."
    exit 1
  fi
done

echo "[1/5] Checking ADB connection to AERA Recovery..."
adb get-state | grep -qE "recovery|device" || { echo "Phone not detected in AERA Recovery ADB!"; exit 1; }

echo "[2/5] Building ${IMG_SIZE} ext4 archroot.img locally (without orphan_file for recovery compat)..."
rm -f archroot.img
truncate -s "$IMG_SIZE" archroot.img
mkfs.ext4 -F -O ^orphan_file -L archroot archroot.img
MNT=$(mktemp -d)
cleanup() { sudo umount "$MNT" 2>/dev/null || true; rmdir "$MNT" 2>/dev/null || true; }
trap cleanup EXIT

sudo mount -o loop archroot.img "$MNT"
sudo tar --zstd --numeric-owner --xattrs --acls -xpf "$ROOTFS_TAR" -C "$MNT"
sudo mkdir -p "$MNT"/{proc,sys,dev,run,tmp,mnt,boot/efi}
sudo chmod 1777 "$MNT/tmp"
cp "$MNT/usr/lib/systemd/boot/efi/systemd-bootaa64.efi" ./bootaa64.efi
sudo umount "$MNT"

echo "[3/5] Mounting ESP in AERA Recovery & installing systemd-boot + kernel + DTB..."
adb shell "mkdir -p /tmp/esp && mount /dev/block/by-name/esp /tmp/esp"
adb shell "mkdir -p /tmp/esp/EFI/linux /tmp/esp/EFI/android /tmp/esp/EFI/recovery /tmp/esp/loader/entries"

# Back up Android boot_a (if not already backed up) & AERA recovery_a onto ESP
adb shell "[ -f /tmp/esp/EFI/android/boot.img ] || dd if=/dev/block/by-name/boot_a of=/tmp/esp/EFI/android/boot.img bs=4M"
adb shell "[ -f /tmp/esp/EFI/recovery/recovery.img ] || dd if=/dev/block/by-name/recovery_a of=/tmp/esp/EFI/recovery/recovery.img bs=4M"

adb push bootaa64.efi /tmp/esp/EFI/linux/bootaa64.efi
adb push Image /tmp/esp/EFI/linux/Image
adb push sm8650-nubia-cerro.dtb /tmp/esp/EFI/linux/sm8650-nubia-cerro.dtb

adb shell 'cat << "EOF" > /tmp/esp/loader/loader.conf
default arch.conf
timeout 2
editor  yes
EOF
cat << "EOF" > /tmp/esp/loader/entries/arch.conf
title   Arch Linux ARM (Nubia Z60 Ultra 120Hz)
linux   /EFI/linux/Image
devicetree /EFI/linux/sm8650-nubia-cerro.dtb
options root=PARTLABEL=archroot rw rootwait msm.fbdev=0 clk_ignore_unused pd_ignore_unused
EOF
sync && umount /tmp/esp'

echo "[4/5] Flashing archroot.img to PARTLABEL=archroot over ADB..."
adb push archroot.img /tmp/archroot.img
adb shell "dd if=/tmp/archroot.img of=/dev/block/by-name/archroot bs=4M && sync && rm -f /tmp/archroot.img"

echo "[5/5] Done! Flash boot-uefi-cerro.img to boot_a (if not already installed), reboot, and run:"
echo "  sudo resize2fs /dev/disk/by-partlabel/archroot"
echo "Default login: user 'alarm' / password '0000' (root password: 'root')."
