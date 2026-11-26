#!/bin/sh
for i in $(seq 1 30); do
  [ -S /run/user/1000/wayland-0 ] && break
  sleep 0.5
done
sleep 1
echo 2400 > /sys/class/backlight/ae94000.dsi.0/brightness 2>/dev/null || true
