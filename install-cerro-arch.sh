#!/usr/bin/env bash
# Kept for old links: the installer is tools/install-cerro.py (Windows, Linux, macOS).
# Usage: ./install-cerro-arch.sh [rootfs.tar.zst or its first part]
if [ $# -gt 0 ]; then set -- --rootfs "$@"; fi
exec "$(dirname "${BASH_SOURCE[0]}")/tools/install-cerro.sh" "$@"
