#!/bin/sh
set -eu
rescue=/run/rescue
[ "$(cat /sys/class/uio/uio0/name)" = rmtfs ] || exit 1
[ "$(cat /sys/class/uio/uio0/maps/map0/addr)" = 0x00000000f4a01000 ] || exit 1
[ "$(cat /sys/class/uio/uio0/maps/map0/size)" = 0x0000000000200000 ] || exit 1
mkdir -p /mnt/vendor/persist
mountpoint -q /mnt/vendor/persist || mount -t ext4 -o ro,noload /dev/mmcblk0p48 /mnt/vendor/persist
ln -sf /dev/uio0 /dev/qcom_rmtfs_uio1
"$rescue/qrtr-ns" -f > "$rescue/qrtr-ns.log" 2>&1 < /dev/null &
sleep 1
PD_MAPPER_FIRMWARE_DIR=/android/vendor/firmware_mnt/image "$rescue/pd-mapper" > "$rescue/pd-mapper.log" 2>&1 < /dev/null &
"$rescue/rmtfs" -r -P -o /dev/block/by-name -S a -v > "$rescue/rmtfs.log" 2>&1 < /dev/null &
mkdir -p /var/lib/tqftpserv
TQFTPSERV_FIRMWARE_DIR=/android/vendor/firmware_mnt/image "$rescue/tqftpserv" > "$rescue/tqftpserv.log" 2>&1 < /dev/null &
mkdir -p "$rescue/android-base" /data/vendor/wifi
if ! mountpoint -q "$rescue/android-base";then
    losetup -r /dev/loop2 /var/lib/lxc/android/android-rootfs.img
    mount -t ext4 -o ro,noload /dev/loop2 "$rescue/android-base"
fi
LD_PRELOAD=/run/rescue/pm-unavailable.so LD_LIBRARY_PATH=/android/vendor/lib64:/run/rescue/android-base/system/lib64:/run/rescue/android-base/system/apex/com.android.runtime/lib64/bionic ANDROID_ROOT=/run/rescue/android-base/system "$rescue/android-base/system/apex/com.android.runtime/bin/linker64" /android/vendor/bin/cnss-daemon -n -l > "$rescue/cnss-daemon.log" 2>&1 < /dev/null &
sleep 1
grep -q '^wlan ' /proc/modules || insmod /usr/lib/modules/4.14.180-perf+/extra/wlan.ko
# Restrict any firmware failure recovery to the radio domain for this RAM trial.
echo RELATED > /sys/bus/msm_subsys/devices/subsys0/restart_level
"$rescue/busybox" sh -c 'exec 9</dev/subsys_modem; echo MODEM_OPEN; while :;do sleep 3600;done' > "$rescue/modem-start.log" 2>&1 < /dev/null &
modem_pid=$!
echo 'Native Qualcomm Wi-Fi support services started; modem storage is read-only.'
wait "$modem_pid"
