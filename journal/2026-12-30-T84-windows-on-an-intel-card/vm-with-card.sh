#!/usr/bin/env bash
# T84, on the T490 as its user: start the Windows VM again with a slice of the Intel card (GVT-g).
set -x
id=7f0c5d0e-84a1-4d84-9a84-000000000084
here=/home/rytp/.local/share/openscrap-t84
card=/sys/bus/pci/devices/0000:00:02.0
sudo -n docker stop -t 100 openscrap-t84
sudo -n docker rm openscrap-t84
[ -e /sys/bus/mdev/devices/$id ] || echo $id | sudo -n tee $card/mdev_supported_types/i915-GVTg_V5_4/create
group=$(basename "$(readlink /sys/bus/mdev/devices/$id/iommu_group)")
sudo -n docker run -d --name openscrap-t84 --device /dev/kvm --device /dev/net/tun --device /dev/vfio/vfio \
  --device "/dev/vfio/$group" --ulimit memlock=-1:-1 --cap-add NET_ADMIN --stop-timeout 120 \
  --env-file $here/vm.env -e VERSION=10l -e RAM_SIZE=6G -e CPU_CORES=6 -e DISK_SIZE=40G \
  -e ARGUMENTS="-device vfio-pci,sysfsdev=/sys/bus/mdev/devices/$id,x-igd-opregion=on,display=off" \
  -v $here/storage:/storage -v $here/oem:/oem \
  -p 127.0.0.1:18006:8006 -p 127.0.0.1:12222:22 dockurr/windows:latest
sleep 12
sudo -n docker logs --tail 12 openscrap-t84
sudo -n dmesg | tail -8
