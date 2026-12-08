# Install — Huawei Ascend G630-U10

**Installation is BLOCKED.** There is no bootable Cheip OS image for this device,
and no verified bootloader unlock path exists (Huawei ended its unlock-code
service on 2018-07-25; no G630-U10 bypass was verified). Do **not** flash
anything. This file is a short human-readable companion to `install.json`.

## Why nothing can be installed

Cheip OS needs a mainline kernel with DRM/KMS plus Mesa. MSM8610 has no mainline
device tree in `torvalds/linux`, no postmarketOS device package and no lk2nd
support. See `README.md` and `RESEARCH.md`.

## Safe backup (examples only — NOT executed)

The only safe action is to back up the stock partitions and leave the device as
it is. The commands below are **examples**: they are **not executed by this
repository**, they require **root (`su`) and/or a stock/community recovery with
root**, and you run them at your own risk. Replace `/sdcard/g630-backup` with a
location you control.

Back up the named partitions to internal storage first, then copy them off the
device:

```sh
adb shell su -c 'mkdir -p /sdcard/g630-backup'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/boot     of=/sdcard/g630-backup/boot.img'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/recovery of=/sdcard/g630-backup/recovery.img'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/cache    of=/sdcard/g630-backup/cache.img'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/cust     of=/sdcard/g630-backup/cust.img'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/userdata of=/sdcard/g630-backup/userdata.img'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/grow     of=/sdcard/g630-backup/grow.img'
adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/system   of=/sdcard/g630-backup/system.img'
```

Read the external SD card (example; adjust `mmcblk1p1` if your card differs):

```sh
adb shell su -c 'dd if=/dev/block/mmcblk1p1 of=/sdcard/g630-backup/sdcard.img'
```

Pull the backup off the device:

```sh
adb pull /sdcard/g630-backup ./g630-backup
```

## Where to store it

Keep the backup in **at least two places** (local disk plus an external/cloud
copy you trust) and verify the copies before relying on them. Vendor images are
deliberately not committed to this repository, so your own backup is the only
copy of the stock software.

## What NOT to do

- Do not flash, erase, format, `fastboot flash`, `adb sideload` or write any
  partition.
- Do not use the community `recovery.img` (CM11/TWRP, not stock) as an install
  path for Cheip OS.

Installation stays blocked until a mainline MSM8610 kernel, DRM/KMS, a boot chain
and a verified unlock path all exist. Nothing here was executed or verified on
hardware.
