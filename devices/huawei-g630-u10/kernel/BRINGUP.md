# Bringing up mainline Linux on the G630-U10

This is a plan, not a set of proven patches. Nothing here has been tested on
a G630-U10. Work one change at a time, and do not write to the phone's
storage without the owner's explicit approval.

## Baseline

- The phone is an **MSM8610** board (vendor DTS and TWRP BoardConfig), not
  the MSM8212 that spec sheets list. The closest public mainline tree is
  [`Mainline4Lumia/linux-next`, branch `for-upstream/msm8212`](https://github.com/Mainline4Lumia/linux-next/tree/for-upstream/msm8212).
  The wiki describes MSM8610 as mostly the same as MSM8212.
- A shallow clone of that tree is in `../huawei-g630-u10-dump/mainline/`.
  Windows filename collisions prevented a full checkout, so the relevant
  files were extracted with `git show` into
  `../huawei-g630-u10-dump/mainline/msm8212-extracted/`.
- Reference devices on the same SoC family: Lumia 535 (`microsoft-chakra`)
  and Lumia 530 (`nokia-rock`). Both are marked *not booting* as usable
  phones; their value is the clock, regulator and DTS work.
- `msm8212_defconfig` already enables `CONFIG_DRM_MSM`,
  `CONFIG_DRM_PANEL_SIMPLE`, `CONFIG_DRM_SIMPLEDRM`, `CONFIG_FB_EFI`,
  `CONFIG_ARM_APPENDED_DTB`, `CONFIG_WCN36XX=m` and freedreno-relevant
  options. That does not mean a panel driver exists for this board.
- Cheip OS needs `/dev/dri/renderD128` and Mesa; a framebuffer alone is not
  enough for its shell.

## Step 0 — before touching the phone

1. Make a full backup: stock firmware for the exact model, plus user data.
   Unlocking wipes the phone.
2. Confirm the bootloader is unlocked. On this phone that needs a 16-digit
   Huawei code obtained before July 2018: `fastboot oem unlock <code>`.
   Huawei [confirmed the service ended in 2018](https://consumer.huawei.com/en/community/details/topicId-135832/).
3. Keep the backup outside the repo. No vendor blobs or firmware belong in
   git.

## Step 1 — what is already collected, and what is still missing

Already downloaded into `../huawei-g630-u10-dump/` (see
[`HARDWARE-FACTS.md`](../../../huawei-g630-u10-dump/HARDWARE-FACTS.md)):

- Vendor kernel with the exact `huawei-g630-u10-va-v2.dts` and all includes
  (panel, touch, camera, sensors, Wi-Fi, BT, audio, battery, vibrator):
  `vendor-kernel/android_kernel_huawei_msm8212/arch/arm/boot/dts/`.
- G630 TWRP device tree with `BoardConfig.mk`, `recovery.fstab` and a
  Qualcomm `dt.img`: `reference-ports/android_device_g630-twrp/`.
- The exact G630-U10 DTB extracted from that image:
  `extracted_dtbs/15_dtbdump_Qualcomm_MSM_8610_QRD_G630-U10_v2.dtb`.
- Mainline MSM8212 source files and defconfig:
  `mainline/msm8212-extracted/`.
- Tools: `tools/extract_dtb.py`, `tools/bootimg_inspect.py`.

Still needs the physical phone:

| What | How | Why |
| --- | --- | --- |
| Stock `boot.img` | Factory firmware, or a read-only dump of the boot partition | Confirm offsets and the exact boot header |
| `/proc/device-tree`, `dmesg`, `/proc/interrupts`, `lsmod`, `getprop` | `adb shell`, root if possible | Cross-check the vendor DTS against the shipped unit |
| `/vendor/etc/mixer_paths*.xml`, list of `/vendor/firmware` | `adb shell` | Audio routing and firmware names |
| Touchscreen and panel chip ID from a running phone | `dmesg`, sysfs | Several panel and touch variants exist in the vendor DTS |

No public, verified firmware download for G630-U10 was found. A ROM index
mentions `V100R001C00B161CUSTC405D001`, but the page is spam. Dump the
boot partition yourself.

## Step 2 — boot the mainline kernel from RAM

There is no `lk2nd` target for this SoC, so the stock bootloader must load
the boot image directly. Measured from the G630 TWRP `BoardConfig.mk`:

```
base     = 0x00000000
kernel   = 0x00008000
ramdisk  = 0x02000000
tags     = 0x01e00000
pagesize = 2048
DT       = Qualcomm qcdt image (dt.img)
```

1. Build the mainline tree with appended-DTB support if using a single DTB.
2. Use the first-stage `qcom-msm8212-huawei-g630-u10.dts` in
   [`../dts/`](../dts/README.md), or apply
   `0001-arm-dts-qcom-msm8212-add-huawei-g630-u10.patch` to the kernel tree.
   It enables SoC, memory, eMMC, microSD, USB, PMIC and Synaptics touch.
   Display, camera and modem are intentionally absent.
3. Run `build.sh` with `QCDT=../huawei-g630-u10-dump/reference-ports/android_device_g630-twrp/dt.img`
   and `BOARD_CONFIG=.../BoardConfig.mk`, or with `DTB=<compiled dtb>`.
4. Inspect the result with
   `python3 ../huawei-g630-u10-dump/tools/bootimg_inspect.py boot-huawei-g630-u10.img`.
5. `fastboot boot boot-huawei-g630-u10.img`. Nothing is written to the
   phone. If it does not start, check the offsets and kernel load address.
6. Once USB networking works, `ssh user@172.16.42.1` and read `dmesg` over
   the cable. There is no exposed UART on this phone.

## Step 3 — the display blocker

MSM8x12 uses **MDP3**, and mainline Linux has no DRM/KMS driver for it.
Without DRM, Cheip OS cannot draw its shell and the GPU is unusable. The
realistic options are:

1. **Write an MDP3 DRM driver** for the mainline kernel. This is the only
   path to a real Cheip OS port and is a substantial project on its own.
   Start from the BOE NT35521 panel data in the vendor DTS.
2. **Use a simple-framebuffer node** for early bring-up. This is only useful
   if the bootloader has already initialised the panel; Android bootloaders
   on this generation usually have not. A framebuffer console can still
   confirm that the kernel and DTS are alive, but it will not run Cheip OS.
3. Reusing the vendor 3.4 kernel is **not** an option: the shell requires
   DRM/KMS and a Mesa GPU driver.

Until option 1 exists, `device.json` must keep display, gpu and the shell
itself in `missing`.

## Step 4 — the rest of the hardware

After a display path exists, follow the order in
[`docs/PORTING.md`](../../../docs/PORTING.md). The vendor DTS already names
the parts to target:

1. Touch — Synaptics DSX `0x70` (or Goodix `0x5d`), IRQ GPIO 1, reset GPIO 0
2. USB networking and storage — `/dev/block/mmcblk1p1` is the microSD
3. Battery and charging — PM8110 BMS/charger, 2000 mAh profiles
4. Wi-Fi — WCN3620 / `CONFIG_WCN36XX=m`
5. GPU — `/dev/dri/renderD128`, freedreno for Adreno 302
6. Sensors — APDS-9930, AKM09911, Rohm/ST accelerometers, ISL29044
7. Bluetooth — firmware 1.4.1.2
8. Modem — calls, SMS, data
9. Audio — UCM file under `../ucm/` once routing is known
10. Camera — IMX219/OV8858/S5K9A1 + OV9724, LM3642 flash
11. Deep sleep

## Rules for patches

- Put each fix in `devices/huawei-g630-u10/kernel/` as a numbered patch,
  e.g. `0001-drm-msm8610-mdp3-add-panel.patch`. The device check enforces
  the `NNNN-` prefix.
- Write a header saying what the patch does and which vendor source the
  values came from.
- One change per boot, so a broken boot points at one change.
- A driver that can crash the boot goes behind a module parameter, off by
  default.
- Generic fixes belong upstream too, not only in this folder.
- Keep the shell untouched: no device checks in `shell/`.
