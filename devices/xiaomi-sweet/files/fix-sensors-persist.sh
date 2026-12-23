#!/bin/sh
# Fix for sweet sensors/ADSP crash: provide /mnt/vendor/persist/sensors/registry.
# Android persist is mounted READ-ONLY; only its "sensors" folder is copied to the rootfs. Nothing on Android partitions is written.
LOG=/home/user/fix-sensors.log
exec >"$LOG" 2>&1
set -x
date
PERSIST=/dev/disk/by-partlabel/persist
MP=/mnt/persist-android-ro
mkdir -p "$MP" /mnt/vendor/persist
if mount -o ro "$PERSIST" "$MP"; then
  ls -la "$MP" | head -30
  if [ -d "$MP/sensors" ]; then
    echo "copying Android sensors dir"
    rm -rf /mnt/vendor/persist/sensors
    cp -a "$MP/sensors" /mnt/vendor/persist/sensors
  else
    echo "no sensors dir on persist"
  fi
  umount "$MP"
else
  echo "persist mount failed"
fi
mkdir -p /mnt/vendor/persist/sensors/registry/registry
chown -R fastrpc:fastrpc /mnt/vendor/persist
chmod -R u+rwX /mnt/vendor/persist
ls -laR /mnt/vendor/persist | head -40
systemctl restart hexagonrpcd-adsp-rootpd hexagonrpcd-adsp-sensorspd
sleep 5
systemctl --no-pager status hexagonrpcd-adsp-sensorspd | head -6
echo DONE
