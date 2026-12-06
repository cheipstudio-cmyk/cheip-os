# Huawei Ascend G630-U10 (`huawei-g630-u10`)

> **Status: research scaffold — not boot-tested.** This folder is a starting
> point for a port, not a working Cheip OS release. No kernel, display, touch
> or Wi-Fi functionality is claimed here. Do not flash anything to the phone
> on the basis of this folder.

A separate research dump with vendor kernel source, exact device trees,
boot-image tools and references is at `../huawei-g630-u10-dump/`. Its
[`HARDWARE-FACTS.md`](../../../huawei-g630-u10-dump/HARDWARE-FACTS.md)
records every hardware value recovered so far.

## Why this port is hard

Cheip OS needs a mainline kernel with DRM/KMS and a Mesa GPU driver. The
G630-U10 is based on the Qualcomm **MSM8610** (the dual-core member of the
MSM8x12 family), although public spec sheets usually call it MSM8212:

- The vendor board file `huawei-g630-u10-va-v2.dts` includes
  `msm8610-v2.dtsi`; the G630 TWRP `BoardConfig.mk` sets
  `TARGET_BOARD_PLATFORM := msm8610`.
- Mainline MSM8212 support (the closest base) lives in an
  [out-of-tree tree](https://github.com/Mainline4Lumia/linux-next/tree/for-upstream/msm8212),
  not in a postmarketOS aport. SMP, storage, USB, pinctrl, I²C and some
  regulators work; display, GPU, audio, Wi-Fi, modem and camera are listed as
  untested or missing by the
  [postmarketOS/Nura wiki](https://wiki.postmarketos.org/wiki/Qualcomm_Snapdragon_200_(MSM8212)).
- Every Snapdragon 2xx SoC uses **MDP3**, which has no mainline DRM driver.
  The two existing MSM8212 ports (Lumia 535 and Lumia 530) only reach a
  framebuffer userspace and are marked *not booting* as daily drivers.
- There is **no `huawei-g630-u10` device in postmarketOS** and no `lk2nd`
  target for this SoC. The codename here is provisional.
- Huawei [ended its bootloader unlock code service in July 2018](https://consumer.huawei.com/en/community/details/topicId-135832/).
  Only an already-held 16-digit code, or a third-party code service, can
  unlock this phone. The stock fastboot understands `fastboot oem unlock
  <code>`, not the modern `fastboot flashing unlock`.
- Internal storage is **4 GB**; Cheip OS wants 8 GB, so a microSD card is
  required. The phone has no USB OTG.

If you only want a working phone today, this is not the device. If you want
to bring one up, the plan is in [`kernel/BRINGUP.md`](kernel/BRINGUP.md).

## Hardware

| Part | Value |
| --- | --- |
| SoC | Qualcomm MSM8610 (vendor evidence); MSM8212 in most spec sheets |
| GPU | Adreno 302 |
| Architecture | armv7 (32-bit) |
| RAM | 1 GB |
| Storage | 4 GB eMMC, dedicated microSDHC up to 32 GB |
| Display | 5.0" IPS LCD, 720×1280, 60 Hz; BOE NT35521 DSI panel (four panel variants in the vendor DTS) |
| Touch | Synaptics DSX at I²C 0x70 (or Goodix GT9xx at 0x5d) |
| Wi-Fi / BT | Qualcomm WCN3620, firmware 1.4.1.2 / Bluetooth 1.4.1.2 |
| Battery | 2000 mAh, PM8110 charger/BMS, non-removable |
| Cameras | 8 MP rear (IMX219/OV8858/S5K9A1 variants), ~1 MP front |
| Wireless | 802.11 b/g/n 2.4 GHz, Bluetooth 4.0, A-GPS, FM radio |
| Modem | GSM/UMTS/HSPA (no LTE), single micro-SIM on U10 |
| Ports | microUSB 2.0 (no OTG), 3.5 mm audio jack |
| Stock software | Android 4.3 + EMUI 2.0 Lite, Linux 3.4 vendor kernel |

Sources: the downloaded vendor kernel
[`android_kernel_huawei_msm8212`](https://github.com/s0rd3s/android_kernel_huawei_msm8212)
and G630 [TWRP device tree](https://github.com/EloYGomeZ/android_device_g630-twrp),
plus [GSMchoice](https://www.gsmchoice.com/en/catalogue/huawei/ascendg630/),
[DeviceFacts](https://devicefacts.org/en/model/8bc02df1),
[postmarketOS MSM8212 wiki](https://wiki.postmarketos.org/wiki/Qualcomm_Snapdragon_200_(MSM8212)).
NFC is listed as optional on some G630 variants (usually U20); assume
absent on U10 until confirmed on a running phone.

## What is in this folder

- `device.json` — metadata with `mohammadhossein-asadi` as maintainer.
- [`ROADMAP.md`](ROADMAP.md) / [`TODO.md`](TODO.md) — level-by-level status
  and the next actions. Both are updated when a level finishes.
- `install.json` — experimental installer steps: RAM-boot a `boot.img`,
  root filesystem on microSD, eMMC untouched.
- `build.sh` — assembles a `boot.img` from a mainline zImage, an initramfs
  and either a Qualcomm `dt.img` (`QCDT=`) or a single compiled DTB
  (`DTB=`). Defaults are the offsets measured from the G630 TWRP tree.
- `kernel/BRINGUP.md` — the bring-up plan and the remaining data to collect.
- `kernel/0001-arm-dts-qcom-msm8212-add-huawei-g630-u10.patch` — initial
  mainline DTS patch; verified to apply cleanly to the MSM8212 tree.
- `kernel/config-additions` — minimum kernel options for the first-stage DTS.
- `collect.sh` — read-only helper for gathering `boot.img`, `dmesg`, device
  tree, properties and firmware names from a stock phone. It never writes to
  device storage.
- `dts/qcom-msm8212-huawei-g630-u10.dts` — first-stage mainline device tree
  (SoC, memory, storage, USB, PMIC and touch).
- `dts/README.md` — the recovered values and what is deliberately left out.

The first-stage DTS and patch are **host-validated only**: the patch applies,
but there is no `dtc` on this Windows host and no phone to boot. Display,
camera and modem nodes are intentionally absent until drivers exist.

## Try a build (host only, no phone needed)

You need a mainline MSM8212-family zImage, a Cheip/postmarketOS initramfs,
and the G630 Qualcomm DT image from the research dump:

```sh
KERNEL=/path/to/zImage \
INITRAMFS=/path/to/initramfs.img \
QCDT=../huawei-g630-u10-dump/reference-ports/android_device_g630-twrp/dt.img \
BOARD_CONFIG=../huawei-g630-u10-dump/reference-ports/android_device_g630-twrp/BoardConfig.mk \
CMDLINE='root=UUID=<rootfs-uuid> rw console=tty0' \
./devices/huawei-g630-u10/build.sh
```

Measured offsets: base `0x00000000`, kernel `0x00008000`, ramdisk
`0x02000000`, tags `0x01e00000`, page size `2048`. Verify them against the
stock `boot.img` from your own phone — see
[`kernel/BRINGUP.md`](kernel/BRINGUP.md). Output is
`boot-huawei-g630-u10/boot-huawei-g630-u10.img` in the repo.

## Install (only after the above boots)

1. Write a Cheip OS root filesystem to a microSD card (this erases the card).
2. Unlock the bootloader with your existing 16-digit Huawei code.
3. From the powered-off phone, hold **Power + Volume Down** until fastboot
   appears, then connect USB.
4. `fastboot boot boot-huawei-g630-u10.img` — boots from RAM, writes nothing.
5. Remove the microSD and reboot to return to Android.

Machine-readable steps for the web installer are in
[`install.json`](install.json). Never flash the `boot` partition until the
image has been proven with `fastboot boot`.

## Before a pull request

- A device pull request must touch **only** `devices/huawei-g630-u10/`.
  `python3 tools/device_check.py devices/huawei-g630-u10` must pass.
- Installer recognition (`site/devices.json`) is a separate change; this
  folder does not edit it.
- No vendor blobs, firmware or private keys in git. No device checks in
  `shell/` — differences belong here.
- Ask the user before any command that writes to the phone's storage.
