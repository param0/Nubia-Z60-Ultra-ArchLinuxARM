#!/bin/sh
for i in $(seq 1 30); do
  qmicli -d qrtr://0 --dms-get-operating-mode >/dev/null 2>&1 && break
  sleep 1
done
qmicli -d qrtr://0 --dms-set-operating-mode=online >/dev/null 2>&1 || true
sleep 2
get_aid() {
  qmicli -d qrtr://0 --uim-get-card-status 2>/dev/null | awk '/Application type:.*usim/{f=1} f && /Application ID:/{getline; gsub(/[ \t]/,""); print; exit}'
}
AID=$(get_aid)
if [ -z "$AID" ]; then
  qmicli -d qrtr://0 --uim-sim-power-off=1 >/dev/null 2>&1 || true
  sleep 1
  qmicli -d qrtr://0 --uim-sim-power-on=1 >/dev/null 2>&1 || true
  sleep 2
  AID=$(get_aid)
fi
if [ -n "$AID" ]; then
  qmicli -d qrtr://0 --uim-change-provisioning-session="slot=1,activate=yes,session-type=primary-gw-provisioning,aid=$AID" >/dev/null 2>&1 || true
fi
