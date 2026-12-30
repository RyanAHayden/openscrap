#!/usr/bin/env bash
# T84, on the T490 as root: load the Intel driver again with GVT-g on, until the next restart.
# "on": share the card. "off": load it as before and start the login screen (autologin) again.
set -x
audio=0000:00:1f.3
fb=/sys/class/vtconsole/vtcon1/bind
reload() {
  systemctl stop greetd
  for s in $(loginctl list-sessions --no-legend | awk '$4 == "seat0" {print $1}'); do loginctl terminate-session "$s"; done
  for _ in $(seq 20); do
    fuser -s /dev/dri/renderD128 || break
    sleep 1
  done
  fuser -v /dev/dri/card1 /dev/dri/renderD128
  echo 0 >"$fb"
  [ ! -e /sys/bus/pci/drivers/snd_hda_intel/$audio ] || echo $audio >/sys/bus/pci/drivers/snd_hda_intel/unbind
  modprobe -r kvmgt
  modprobe -r mei_hdcp mei_pxp
  modprobe -r i915
  if lsmod | grep -q '^i915 '; then echo "RESULT i915 still loaded"; fi
  modprobe i915 "$@"
  sleep 3
  echo $audio >/sys/bus/pci/drivers/snd_hda_intel/bind
}
case "$1" in
  on)
    reload enable_gvt=1
    modprobe kvmgt
    modprobe vfio-pci
    ls -l /sys/bus/pci/devices/0000:00:02.0/mdev_supported_types
    head -20 /sys/bus/pci/devices/0000:00:02.0/mdev_supported_types/*/description
    ;;
  off)
    reload
    rm -f /run/greetd.run
    systemctl start greetd
    ;;
esac
cat /sys/module/i915/parameters/enable_gvt
dmesg | tail -40 | grep -iE 'i915|gvt|vfio|drm'
echo "RESULT done"
