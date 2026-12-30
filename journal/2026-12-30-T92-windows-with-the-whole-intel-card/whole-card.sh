#!/usr/bin/env bash
# T92, on the T490 as root: "on" takes the Intel card from Linux, so a VM can have all of it. "off" gives it back.
# It ends the desktop session. Nothing is kept over a restart.
set -x
card=0000:00:02.0
audio=0000:00:1f.3
devices=/sys/bus/pci/devices
drivers=/sys/bus/pci/drivers
case "$1" in
  on)
    systemctl stop greetd
    for s in $(loginctl list-sessions --no-legend | awk '$4 == "seat0" {print $1}'); do loginctl terminate-session "$s"; done
    for _ in $(seq 20); do
      fuser -s /dev/dri/renderD128 || break
      sleep 1
    done
    fuser -v /dev/dri/card1 /dev/dri/renderD128
    echo 0 >/sys/class/vtconsole/vtcon1/bind
    [ ! -e $drivers/snd_hda_intel/$audio ] || echo $audio >$drivers/snd_hda_intel/unbind
    modprobe -r kvmgt
    modprobe -r mei_hdcp mei_pxp
    modprobe -r i915
    if lsmod | grep -q '^i915 '; then echo "RESULT i915 still loaded"; exit 1; fi
    modprobe vfio-pci
    echo vfio-pci >$devices/$card/driver_override
    echo $card >/sys/bus/pci/drivers_probe
    ;;
  off)
    [ ! -e $drivers/vfio-pci/$card ] || echo $card >$drivers/vfio-pci/unbind
    echo >$devices/$card/driver_override
    modprobe i915
    modprobe -a mei_pxp mei_hdcp
    [ -e $devices/$card/driver ] || echo $card >/sys/bus/pci/drivers_probe
    sleep 3
    echo $audio >$drivers/snd_hda_intel/bind
    rm -f /run/greetd.run
    systemctl start greetd
    ;;
esac
readlink $devices/$card/driver
ls /dev/vfio
dmesg | tail -40 | grep -iE 'i915|vfio|drm'
echo "RESULT done"
