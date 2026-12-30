#!/usr/bin/env bash
# T92, on the T490 as its user: starts the throwaway Windows VM. The first start installs Windows (about 10 minutes).
# "vm.sh plain": with no card. "vm.sh card": with the whole Intel card, after `whole-card.sh on`.
# More QEMU settings for the card can follow "card". ",x-igd-lpc=on" also needs edits below:
# "-e MACHINE=pc -e VGA=virtio-vga,addr=0x13", and pci.0 in place of pcie.0.
# answers.xml comes from old_bios_answers.py.
set -x
here=/home/rytp/.local/share/openscrap-t92
name=openscrap-t92
if sudo -n docker inspect $name >/dev/null 2>&1; then
  sudo -n docker stop -t 100 $name
  sudo -n docker rm $name
fi
more=()
if [ "$1" = card ]; then
  group=$(basename "$(readlink /sys/bus/pci/devices/0000:00:02.0/iommu_group)")
  # The VM's own pretend card stays: with DISPLAY=none Windows did not start (likely: the Intel card has no video BIOS).
  # only-intel.ps1 switches it off inside Windows.
  more=(--device /dev/vfio/vfio --device "/dev/vfio/$group" --ulimit memlock=-1:-1
    # As in a real PC: slot 2, and 64 MB set aside for the card. Intel's driver still stopped with error 43,
    # as it did in slot 4 without them. USB moves out of slot 2. The card goes in the USB setting, because the network card, which comes after it, would take slot 2 first.
    -e "USB=usb-ehci,id=ehci,addr=0x12 -device vfio-pci,host=0000:00:02.0,bus=pcie.0,addr=0x2,x-igd-opregion=on,x-igd-gms=2$2")
fi
sudo -n docker run -d --name $name --device /dev/kvm --device /dev/net/tun --cap-add NET_ADMIN --stop-timeout 120 \
  --env-file $here/vm.env -e VERSION=10l -e BOOT_MODE=windows_legacy -e RAM_SIZE=6G -e CPU_CORES=6 -e DISK_SIZE=40G \
  "${more[@]}" -v $here/storage:/storage -v $here/oem:/oem \
  -v $here/answers.xml:/run/assets/win10x64-ltsc.xml:ro \
  -p 127.0.0.1:18006:8006 -p 127.0.0.1:12222:22 dockurr/windows:latest
sleep 12
sudo -n docker logs --tail 12 $name
sudo -n dmesg | tail -8
