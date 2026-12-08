**Not a bootable release.** This is a best-effort, documentation-only port candidate for the Huawei Ascend G630-U10 firmware build `G630-U10V100R001C00B119`. Nothing here has been verified on hardware; nothing here may be flashed.

## Status

`status: port`, `install: blocked`, `works: []`. The intended postmarketOS device name `qcom-msm8610-g630-u10` is aspirational — no such package exists today. There is no `tested` field and no bootable artifact. Base version is Cheip OS 0.6.34; see `CHANGES.md`.

## What the firmware actually contains (evidence, not a claim of support)

- Stock fingerprint: `Huawei/G630-U10/hwG630-U10:4.3/HuaweiG630-U10/C00B119:user/ota-rel-keys,release-keys`; Android 4.3 (SDK 18, GRJ90), built 2014-05-16.
- `ro.board.platform=msm8610`; vendor kernel source path `kernel/huawei/msm8610/`; DTB model `Qualcomm MSM 8610 QRD G630-U10 v2`, compatible `qcom,msm8610-qrd` / `qcom,msm8610` / `qcom,qrd`, board-id `0x1f53`; downstream Linux 3.4.0+ (GCC 4.7, SMP PREEMPT, built 2014-12-16). `UPDATE.APP` metadata says platform `HW8x12`.
- DTB hardware inventory: WCNSS Wi-Fi, Iris FM, msm8x10 audio codec, AKM09911/Rohm/LIS3xh/ISL29044/TMD277x sensors, Sony IMX219 and OV8858/OV9724/S5K9A1 cameras, 2000 mAh battery string. Panel is chosen at boot via `gpio_lcd_id0`/`gpio_lcd_id1`; all 19 panel nodes are enabled, with candidates 480x800, 480x854, 540x960 and 1280x720. Touch is also multi-vendor: the DTB enables both Synaptics DSX at I2C 0x70 and Goodix at 0x5d, and the stock images ship Synaptics, Goodix, Cypress and other vendor firmware. The exact panel, touch controller and RAM capacity of any individual unit cannot be determined from firmware; a future Linux port must probe hardware rather than hardcode one.
- Bootloader ABOOT is Qualcomm LK-derived with Huawei dload mode; the unlock state of any given unit is unverified.
- The supplied `recovery.img` is a **community CyanogenMod 11 recovery** (4.4.4 KTU84Q, `cm_g630`, `test-keys`, 2016), **not the stock Huawei recovery**. Its ramdisk uses `ro.product.device=g630`, `ro.product.board=g630`, fstab paths under `/dev/block/platform/msm_sdcc.1/by-name/{boot,recovery,cache,cust,userdata,grow,system}`, external SD `/dev/block/mmcblk1p1`, and recovery ADB USB IDs `18D1:4EE2` (recovery only). It is not a Cheip OS component.
- Vendor images, firmware binaries, ROM images and private keys are deliberately **not committed** to this repository. Only text/configuration evidence is recorded here.

Full fact/value/source/confidence table and upstream URLs are in `RESEARCH.md`.

## Evidence-based blockers

1. `torvalds/linux` has no msm8610 / msm8212 / msm8x12 device tree at all.
2. postmarketOS `pmaports` has no G630 device package.
3. `lk2nd` has no msm8610 support, so there is no verified second-stage boot chain.
4. Huawei ended its bootloader unlock-code service on 2018-07-25 and no verified G630-U10 bypass was found.
5. Cheip OS requires mainline DRM/KMS and Mesa; this SoC's downstream 3.4 kernel provides neither.
6. Existing community work (TWRP tree, msm8610 kernel source, CM11 for U251) is Android-only and does not bridge the above.

## What would be needed before this could become a real port

- A mainline MSM8610 device tree upstream (display panels, touch, storage, PMIC, clocks), plus postmarketOS kernel package and `qcom-msm8610-g630-u10` device package.
- Mainline DRM/KMS display and a Mesa-supported GPU path; per-panel configuration once a specific unit's `gpio_lcd_id` and RAM size are known.
- Mainline drivers for touch, Wi-Fi (WCNSS), Bluetooth/FM, audio, charging/battery, sensors, cameras, video decode and suspend.
- A boot chain with a verified unlock path that does not depend on a defunct Huawei service — or a verified RAM-only chainload path.
- Then, and only then, real installation and OTA work, with hardware verification recorded in `tested`.

None of these exists today, so no patch or config-addition is included; see `kernel/README.md`.

## Install

Installation is currently **blocked**. Do not flash any file, do not wipe and do not attempt to unlock. `install.json` describes a **backup-only** procedure: charge the battery to at least 50% (or stay on power), make a complete backup of all partitions (`boot`, `recovery`, `cache`, `cust`, `userdata`, `grow`, `system`) and the external SD card, keep copies in two places, verify them, then reboot normally into the stock system. The device is left unchanged; there is nothing to revert. Your own backup is the only copy of the stock software, because vendor images are deliberately not committed here.

## Local checks (from the repository root)

```
python3 tools/device_check.py devices/huawei-g630-u10
python3 -m json.tool devices/huawei-g630-u10/device.json >/dev/null
python3 -m json.tool devices/huawei-g630-u10/install.json >/dev/null
sh -n devices/huawei-g630-u10/build.sh
sh devices/huawei-g630-u10/build.sh
```

`build.sh` defaults to `preflight` (blocker report, exit 0). `MODE=artifact` or the first argument `artifact` exits 1 with "no bootable artifact can be produced"; `CHEIP_OUT` is accepted but no binary artifact is ever written.
