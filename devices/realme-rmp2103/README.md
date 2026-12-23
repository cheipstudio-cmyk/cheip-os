# realme Pad (RMP2103)

**Status: port in progress. Bootloader unlocked, tablet rooted, mainline kernel
boots (E11..E70). Nothing of Cheip OS has run on the tablet yet. Since
2026-12-20 the postmarketOS port lives here: `device-realme-rmp2103/`,
`pmaports/linux-realme-rmp2103/` and `build.sh`. First goal: USB network
(172.16.42.1) through the postmarketOS initramfs, then display and touch.**

| | |
|---|---|
| Model | RMP2103 (LTE). RMP2102 is the Wi-Fi one: its codename is `realme-rmp2102` |
| Product | RMP2103EEA (Europe, `EUEX`) |
| Internal device | RE54C1L1 (Realme's name, from `ro.product.device`) |
| SoC | MediaTek **MT8786V/CA**, MT6768 platform, `ro.board.platform=mt6768`, hardware revision 11 |
| CPU | 2x Cortex-A75 + 6x Cortex-A55 |
| GPU | ARM Mali-G52 MC2 (Bifrost), Panfrost in mainline |
| RAM / storage | 4 GB / 64 GB eMMC |
| Screen | 10.4", **1200 x 2000 at 60 Hz**, one mode only, density 240 |
| Panel | **Himax HX83**, stock name `hx83_hdp_dsi_vdo_txd`, **video mode** |
| Touch | **Goodix GT9886** |
| Charging | **SGM41510** (i2c 5-0x6b) + **WT6670F** USB PD (i2c 7-0x37) |
| PMIC | **mt6358** (regulators, fuel gauge, audio codec) |
| Wi-Fi / BT | MediaTek **MT6631**, no mainline driver |
| Stock | Android 11, build `RMP2103_11_A.18`, kernel 4.14.186, `super` dynamic partitions, AVB 1.1 |
| Bootloader | **unlocked** (`unlocked=yes`, `ro.boot.flash.locked=0`, verified boot `orange`) |
| Root | **Magisk v31.1** on a patched `boot`, written over BROM on 13-Dec (that BROM came from the boot loop) |

## Hardware confirmed on the tablet

Read with root on 2026-12-14, not guessed:

- Panel: `lcd_name= hx83_hdp_dsi_vdo_txd` in `/proc/cmdline`, plus
  `[KERNEL/LCM] esdcheck_cmdq,HX83` in `dmesg`. **Video mode**, not command mode.
- Touch: every touch firmware in `/vendor/firmware` belongs to the `gt9886` family
  (21 files, no other vendor).
- Charging: `sgm41510_set_mivr` and `sgm41510_kick_wdt` in `dmesg` for the charger;
  `wt6670f_dump_register` for the PD controller. `z350`, `bq25890h` and `sy6974`
  are declared in the stock tree but stay silent.
- Speaker amps `aw881xx` (0x34..0x37) and `aw883xx` (0x38..0x41) on i2c6.
- NFC on i2c3 0x08, proximity sensor `aw9610x`.

Dumps: `backups/realme Pad RMP2103/datos/2026-12-14-root/`
(`dmesg.txt`, `cmdline.txt`, `i2c-devices.txt`, `input-dev.txt`).

## Device tree

`mt6768-realme-rmp2103.dts` **compiles clean** with `dtc`: a 54 KB DTB on
2026-12-14. It has never booted on the tablet. It was built from three real
sources:

1. the stock tree of this tablet, `dtbo.img` → `tools/dtbo-split.py` and
   `tools/dtb-a-dts.py` → `backups/realme Pad RMP2103/dts/fabrica.dts`;
2. `mt6768-mainline/linux`, branch **`cleanup`**: `mt6768.dtsi` and
   `mt6768-realme-monet.dts` (realme C3, same mt6358 PMIC);
3. the tablet itself, read with root.

Everything still guessed is marked `TODO` and left `status = "disabled"`, so a
wrong value cannot break a boot: panel, touch, SGM41510, WT6670F, speaker amp,
backlight and microSD (7 nodes). Enabled: eMMC, USB, fuel gauge, PMIC rails and
the buttons.

### Compiling the DTS

`./compile-dts.sh` does everything: copies the file into the kernel tree,
preprocesses it with `cpp`, compiles it with `dtc`, and then checks the result
with `fdtget` (model, compatible, and the status of the nine nodes that matter).

```sh
cd devices/realme-rmp2103
./compile-dts.sh                      # writes /tmp/rmp2103.dtb
KERNEL_TREE=~/otro ./compile-dts.sh   # different kernel tree
OUT=./rmp2103.dtb ./compile-dts.sh    # different output
```

The script needs `cpp`, `dtc` and `fdtget` (package `device-tree-compiler`). If
the kernel tree is missing it prints the commands to download it. Exit code 0
means every check passed; anything else prints `FALLO` lines with the reason.

One warning remains, and it comes from `mt6768.dtsi` itself
(`graph_child_address` in `syscon@14000000`), not from this file.

## What we start from

- [mt6768-mainline/linux](https://github.com/mt6768-mainline/linux): mainline
  with MT6768 patches, packaged in postmarketOS as
  `linux-postmarketos-mediatek-mt6768` (6.16). Has `mt6768.dtsi`, `mmc0`, `mmc1`,
  `usb`, `dsi0`, Mali, efuse, pinctrl.
- Panel driver to adapt: `panel-himax-hx83102.c` in that tree is **video mode**
  and already drives 1200-wide panels. Our panel needs one new entry there.
- Touch: mainline has `goodix` and `novatek-nvt-ts`. Ours is Goodix, so the
  driver family exists; the GT9886 config must come from the tablet's firmware.
- [mt6768-mainline/u-boot](https://github.com/mt6768-mainline/u-boot): second
  stage loaded by MediaTek `lk`.
- Fuel gauge `mt6358-gauge.c` exists. The SGM41510 charger and the WT6670F PD
  controller have no driver: charging is the second big job after Wi-Fi.

## Partitions that matter (from `/dev/block/by-name`)

| Partition | Node |
|---|---|
| boot | `mmcblk0p39` |
| vendor_boot | `mmcblk0p40` |
| dtbo | `mmcblk0p41` |
| recovery | `mmcblk0p1` |
| super (system, vendor, product) | `mmcblk0p44` |
| userdata | `mmcblk0p46` |
| vbmeta / _system / _vendor | `mmcblk0p10` / `p11` / `p12` |
| lk / lk2 | `mmcblk0p37` / `mmcblk0p38` |
| md1img (modem firmware) | `mmcblk0p29` |
| nvram / nvdata / nvcfg | `mmcblk0p25` / `p16` / `p15` |
| persist | `mmcblk0p17` |
| proinfo / protect1 / protect2 | `mmcblk0p22` / `p18` / `p19` |
| expdb (last boot log) | `mmcblk0p8` |

## Order of work

1. Compile the draft DTS and boot plain postmarketOS, console only.
2. Display (panel entry in `panel-himax-hx83102.c`), then touch (GT9886).
3. USB networking and storage.
4. Battery and charging (SGM41510 driver, or run without charging).
5. Wi-Fi (MT6631: no driver, so a USB dongle at first).
6. GPU (Mali-G52, Panfrost).
7. Rotation, Bluetooth, audio.
8. Suspend.
9. Cheip OS shell on top, aarch64.

## Getting in, and getting back

- **fastboot is the door that works.** `fastboot getvar` reports
  `unlocked: yes`, `secure: no`, `partition-size:boot: 2000000`. So
  `fastboot flash boot` is allowed, and `adb reboot bootloader` gets there.
- **BROM does not open with the buttons on this unit.** Hold Vol+ and Vol- and
  plug the cable and you get the `lk` boot menu, not `0E8D:0003`. A USB watcher
  never saw that ID. `fastboot oem reboot-edl` answers `unknown command`.
  The BROM session we used on 13-Dec appeared because the tablet was in a boot
  loop, not because of the keys. So `mtkclient` cannot be used here today.
- Back to stock: `fastboot flash boot` with
  `backups/realme Pad RMP2103/particiones/firmware-A.05/boot.img`, or `dd` from
  Android with root. Nothing else is needed, because we only ever write `boot`.

## Install

Draft steps are in `install.json`. This model has no lk2nd: the realme `lk`
starts mainline Linux directly from the `boot` partition with `fastboot flash
boot boot.img` (see `kernel/README.md`).

## postmarketOS port (2026-12-20)

| Part | Where |
|---|---|
| Device package | `device-realme-rmp2103/` (`deviceinfo`, `kernel-cmdline.conf`, `APKBUILD`) |
| Kernel package | `pmaports/linux-realme-rmp2103/APKBUILD`: mt6768-mainline/linux pinned at `3691632d783d102dda1b201378ad84b2cc276d45` (7.4.0-rc6) + `kernel/*.patch` + `kernel/config-realme-rmp2103.aarch64` |
| Build script | `build.sh <pmaports-dir> <repo-dir>`: copies both packages into pmaports, runs `pmbootstrap checksum` and `pmbootstrap build --arch aarch64 linux-realme-rmp2103 device-realme-rmp2103` |
| Board DTS | `kernel/0007-arm64-dts-mediatek-add-realme-rmp2103.patch` (from `mt6768-realme-rmp2103.dts` and its lk-compat dtsi) |

How it is built (as `docs/PORT-WITH-CLAUDE.md` says, in the cloud): in the fork,
GitHub Actions, workflow **Port images** with `devices=realme-rmp2103`. It builds
the Cheip OS aarch64 packages, the kernel package, the device package, runs
`pmbootstrap install` and puts `realme-rmp2103-boot.img` and
`realme-rmp2103.img` in the `ports` pre-release.

Boot image: `deviceinfo_bootimg_custom_args` adds `--header_version 2 --dtb
/boot/dtbs/mediatek/mt6768-realme-rmp2103.dtb`; `kernel-cmdline.conf` carries
`bootopt=64S3,32N2,64N2` and the pstore options. USB network function: `rndis.usb0`
(USB gadget NCM/RNDIS/serial are built into the kernel config).

## Known issues

- Wi-Fi and Bluetooth (MT6631) have no mainline driver.
- The SGM41510 charger and the WT6670F PD controller have no mainline driver.
- The DTS compiles but has never booted.
- The aarch64 packages of Cheip OS do not exist yet: the release builds armv7 only.

## Test initramfs and boot image (2026-12-14)

`./build-boot.sh` builds a small **postmarketOS-style initramfs** and packs the
boot image. Nothing is written to the tablet.

The initramfs has the pmOS layout: `/init` at the root, `/bin/busybox` (static
aarch64, from Debian's `busybox-static`) and symlinks for the tools it uses. Its
`/init` mounts `proc`, `sysfs` and `devtmpfs`, prints the kernel version, the
cmdline, the model from the device tree, the `mmcblk` devices and the memory,
and then gives a shell on the console. If that text shows up on the serial cable,
the kernel runs on this tablet.

```sh
cd devices/realme-rmp2103
./build-boot.sh     # writes ~/pmos-rmp2103/boot-rmp2103-pmos.img
```

Result of the first run:

| Part | Size |
|---|---|
| kernel (gzip) | 15.491.310 B |
| initramfs (gzip) | 1.016.594 B |
| dtb | 54.190 B |
| **boot image** | **16.568.320 B** of 33.554.432 (partition limit) |

Checked twice: by the script itself (header fields, sizes, cpio contents) and
with `magiskboot`, which reports header v2, the same three sizes and `DTB_SZ`
54.190.

It has **not** been flashed. Before that: the kernel needs the MT6768 options
reviewed, and a real root filesystem on the ramdisk or the microSD.

### Bug fixed on the way

`tools/crear-cpio.py` stored every symbolic link as a full copy of its target, so
`/bin/sh`, `/bin/mount` and the rest each carried a 2 MB busybox: the cpio grew
to 34 MB. It now writes them as links (`0120777`), and the archive is 1,9 MB.

## Reading the boot log

`tools/leer-pstore.sh` reads `/sys/fs/pstore` on the Android with root and saves
a copy, plus a text version without null bytes. It changes nothing on the tablet.

```
./tools/leer-pstore.sh
```

First run on this tablet (2026-12-14): `console-ramoops`, 262.129 B, with the log
of a previous boot. So the `ramoops` area at `0x4d010000` survives a reboot on
this model, and a failed first boot will leave a readable log.

## Reading expdb (PreLoader and lk log)

**Measured on the tablet, 2026-12-14.** `tools/leer-expdb.sh` uses adb with
root as the main way, and keeps BROM only as a fallback:

| Way | State |
|---|---|
| `adb` + root, streaming `/dev/block/mmcblk0p8` | **works**, 20 MB in 1,2 s, writes nothing on the tablet |
| BROM (`0E8D:0003`) with Vol+ and Vol- | **does not work on this unit**. Holding both keys goes to the `lk` boot menu, and the USB trace never shows `0003` |

The adb read, if you want to do it by hand:

```
adb -s 6XMVRSMBTSLN4DVK exec-out "su 0 -c 'cat /dev/block/mmcblk0p8'" > expdb.bin
```

What the real dump shows, now that we have it:

- 20.971.520 bytes (0x1400000), all zeros in the first 0x1200000 bytes.
- The log lives in the **last 2 MB** (0x200000), the MediaTek ring buffer.
- It holds **20 boot sessions**. Each one starts at `[PMIC]Preloader Start`, has
  the PreLoader text, then `welcome to lk` and the lk text.
- No kernel log at all: every session stops around 357 ms, in the display setup.
  So this partition tells about the PreLoader and lk, not about Linux.

## Why the boot menu appears

`lk` prints `boot_para partition magic error` **in all 20 sessions**, including
the ones that go on to load the recovery image and finish after 6 seconds. So
that message does not block the boot. The menu appears because **Vol+ and Vol-
held at power-on** make `lk` show it, and that is what we were doing on purpose.

What is in the three partitions, read on 2026-12-14 with root:

| Partition | Device | Size | Content |
|---|---|---|---|
| `boot_para` | mmcblk0p24 | 27.262.976 B | empty. All zeros except one 1.152 B blob at 0x100000 |
| `misc` | mmcblk0p2 | 524.288 B | all zeros: no pending boot command |
| `para` | mmcblk0p3 | 524.288 B | one `ENV_v1` block at 0x20000 with `off-mode-charge=1` |

`lk` reads `boot_para` as an image and looks for a header (magic, name, size).
It gets 0x0, says so, and continues. In some MediaTek builds that partition
holds the `dconfig-dt` device tree overlay; on this tablet it is not used.

**So there is nothing to correct for a normal boot**: do not hold the volume
keys, or pick "normal boot". `misc` being zero is also correct: an empty boot
control block means "no command, boot normally".


`tools/leer-expdb.sh` reads the `expdb` partition with adb and root, and keeps
BROM + mtkclient only as a fallback. That partition holds the log of the
PreLoader and of `lk`. The script only reads: nothing is written on the tablet.

```
./tools/leer-expdb.sh
```

It streams the 20 MB partition over the cable and checks it before using it.
The 20 MB is measured on the tablet, not copied from the scatter file:
`blockdev --getsize64` on `/dev/block/mmcblk0p8` gives 20.971.520 bytes
(0x1400000), and the partition name in `uevent` is `expdb`. If adb is not
there, it falls back to BROM with mtkclient, which on this unit does not open.

`tools/expdb-a-texto.py` then does two things:

1. **Check.** Size must be exactly 0x1400000. It rejects all zeros, all 0xFF,
   a `boot` image (`ANDROID!`), a partition table (`EFI PART`), and a dump with
   no boot log mark at all. Exit code 2 means "this is not expdb".
2. **Split.** Each boot session starts at `Preloader Start`; its PreLoader text
   runs until `welcome to lk`, and its lk text runs to the next session. It
   writes `preloader.txt` (one block per session), `lk.txt` (same), `expdb.txt`
   (everything) and `resumen.txt`.

Only two blocks, on purpose: `expdb` holds the PreLoader and lk logs, and on
this tablet it has no kernel log at all. Kernel messages go to `pstore`.

Tested on the tablet: 20.971.520 bytes, 20 sessions, `preloader.txt` with 20
blocks and 16.181 lines, `lk.txt` with 20 blocks and 22.357 lines.

## First boot plan

`primer-arranque-serie.md` has the plan to try the first boot, with the steps,
the exact commands and the way back. Nothing is flashed yet. Key points:

- Flashing our image works, but it does not start. The loader logs
  `load boot image takes ...` and then
  `ASSERT ... boot_info.c:554: g_boot_info.hdr_loaded`. Images v1, v2 and v3
  all fail this way. The v3 header already matched the factory one (addresses,
  `bootopt`, header size), so the header is not the cause.
- **The control image boots.** The factory boot image, unpacked and packed
  again with `tools/mkbootimg.py` (`0-control-reempaquetado.img`), starts
  Android in 45 s. So the packing is fine, and the fault is in one of the
  three parts we swap: kernel, ramdisk or `dtb`.
- `./tools/probar-arranque.sh <imagen>` does a whole test: writes the image,
  waits 90 s for `adb`, reads `expdb` (adb, or BROM while the tablet falls
  there by itself), and puts the factory `boot` back. No volume keys needed:
  a failed boot drops to BROM on its own.
- Next tests, in this order: `4-dtb-nuestro-con-cabecera` (our `dtb` inside
  the factory 64-byte MTK header), `3-dtb-nuestro`, `1-kernel-nuestro`,
  `2-ramdisk-nuestro`.
- `fastboot boot <image>` **does not work on this `lk`**: it takes the download
  and then panics with `boot image decapsulate fail`. The factory image fails
  the same way, so it is the loader, not our file.
- `fastboot flash boot` is allowed (`unlocked: yes`), and the way back is the
  same command with the factory `boot.img`.
- The way back never needs BROM, because only the `boot` partition is written.
  PreLoader and `lk` stay untouched, so the `lk` menu and fastboot always work.
