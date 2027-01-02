# Cheip OS on my Xiaomi Redmi Note 9T (cannong)

I am porting Cheip OS to my Xiaomi Redmi Note 9T (`cannong`, MediaTek MT6853T).
This is my public work notebook: what I try, what the phone answers and what
is still missing. The mainline kernel boots on the phone: the J22 panel driver
and the LM36273 backlight bind, `mediatek-drm` creates `fb0` (boot v13,
2026-12-31), and on v18 the physical screen shows the kernel console with a
white background. Since v29 (2027-01-02) the FocalTech FT8720M touchscreen
(patch `0007`) uploads its real firmware to the chip RAM and touch responds
on the physical screen; v30 keeps the same behaviour with the diagnostics
moved to `dev_dbg`. The Cheip OS root filesystem (0.6.46) is installed on
internal `userdata` and boots to `graphical.target` with `cheip-shell.service`
active and SSH at `user@172.16.42.1`. On v32 the same kernel runs inside
Cheip OS and touch works in the Cheip OS interface (confirmed on the physical
screen).

- Cheip OS: https://github.com/cheipstudio-cmyk/cheip-os
- Work notebook (all notes and history, README in five languages): https://github.com/vicentolabs/xiaomi-redmi-note-9T-port
- My fork: https://github.com/vicentolabs/cheip-os
- Sibling port (realme Pad RMP2103, same way of working): https://github.com/vicentolabs/realme-rmp2103-port
- Device folder: `devices/xiaomi-cannong/`
- Maintainer: vicentolabs

## The phone

| | |
|---|---|
| Model | Xiaomi Redmi Note 9T (`M2007J22G`) |
| Codename | `cannong` (the Redmi Note 9 5G is `cannon`) |
| SoC | MediaTek MT6853T (Dimensity 700/720 family); stock DT: `mediatek,MT6853` |
| CPU / GPU | 2x Cortex-A76 + 6x Cortex-A55 / Mali-G57 MC2 (Panfrost in mainline) |
| RAM / storage | 4 GB / 64-128 GB UFS (UFSHCI `11270000.ufshci`) |
| Screen | 6.53" 1080 x 2340, 60 Hz; `LCM_name=dsi_vdo_j22_43_03_0c_lcm_drv` (panel "J22") |
| Touch | FocalTech `fts` on SPI4 (`11018000.spi4`), `/dev/input/event2`; keys `mtk-kpd` (`event1`) |
| PMIC / charging | MT6359 + sub-PMIC MT6360 (`mt6360_pmu_chg`), MT6359 fuel gauge |
| Wi-Fi / BT | MediaTek MT6631 (Wi-Fi, `soc2_0`) + connac1x (BT) |
| Cameras / sensors | 5 cameras in the HAL; bmi220 (accel/gyro), akm09918 (magnetometer), MTK light/proximity |
| Stock Android | MIUI 14 Global `V14.0.4.0.SJEMIXM`, Android 12, kernel 4.14.186 |
| Bootloader | LK unlocked (`unlocked: yes`, verified boot orange), Magisk 31.1 on `boot` |

The dumps and vendor blobs live **outside the repository**, in
`D:\Documentos\CheipOS\Xiaomi Redmi Note 9T\cannong-dump\`. The summary with
evidence is in [docs/HARDWARE-cannong.md](docs/HARDWARE-cannong.md).

## Status (2027-01-02)

| Step | State |
|---|---|
| Android baseline: stock ROM, Magisk/root, ADB, log capture, stock dump | **done and tested** on 2026-12-30 |
| Mainline build | kernel `7.3.0` (`mt6853-mainline/linux` commit `43bc14ae`), config, DTS, initramfs and `boot.img` built on host |
| Tests in the `boot` partition | 32 images built and tried in the phone (v1 to v32); after each failed attempt I restored the stock `boot` backup. v31 and v32 also wrote the Cheip OS root filesystem on internal `userdata` |
| v7 (last attempt stopped in LK) | AVB, dtbo overlay, `/scp` and memory checks pass, `mblock_sanity_check:PASS`; LK loops in `reserved_memory_conflict_check` |
| Mainline boot (v8) | **boots the mainline kernel** `7.3.0-g8011896ca913-dirty` up to the `pecm30 # ` shell of the initramfs; console over the USB serial gadget (CDC ACM, COM13), `ramoops`/pstore registered through bootargs |
| Display (v18) | The J22 panel and LM36273 backlight drivers bind: `J22 prepare`, `J22 init sequence done, err=0`, DCS power mode `0x9c`; `mediatek-drm` creates `fb0` (`mediatekdrmfb`, 1080x2340, stride 4352) and `card1-DSI-1` is `connected`/`enabled`. v14 matched the MT6853 non-DSC VDO timing to the GPL; v15 and v16 read the LM36273 registers over I2C and tested `0x0c=0x26`; v17 (kernel `#8`) used DSC0 relay mode and stayed gray with `commit wait timed out`. v18 (flashed, kernel `#9`) skips DSC0 and links DITHER0 directly to DSI0 (bypassing SPR0): MMSYS `f10=1 f20=1 f2c=0 f30=1`, `DSC_CON=0x10` (BYPASS only), `DSI_INTSTA=0x80000790` without `BUFFER_UNDERRUN` or `INP_UNFINISH`, `FRAME_DONE` re-latches after clearing, and no `commit wait timed out`. With `fb0` filled white and brightness 2047, the physical screen shows **the terminal/console with a white background** |
| Touch driver (v19-v20) | The FocalTech FT8720M SPI driver (patch `0007`), added to the build in v19, binds and creates `fts_ts` on `/dev/input/event3`; in v19 the ROM bootloader answers (`0x87 0x20`) but without firmware the chip id is `0xef` and there are no events. v20 carries `lib/firmware/focaltech_ft8720m.fw` (180.224 B, copy of `focaltech_ts_fw_xinli3th.bin`, kept outside the repo) in the initramfs: `fw loaded: 180224 bytes`, pram 63996, dram 4904, ECC OK, `firmware started, chip id 87`, `fw task done`; touching and swiping produces events on `/dev/input/event3` |
| Touch on the physical screen (v21-v30) | The chip has no flash and starts in ROM mode every boot, so v21-v28 worked on identifying the chip and uploading the firmware to PRAM/DRAM with ECC: v21/v22 read blank SPI status (`-ENODEV`), v23 saw the ROM bootloader (`87 20`) but the application stayed in `0xef` (`-ETIMEDOUT`), v24 bound with `firmware 0xef` and no events, v26/v26b failed to find the firmware file (`-2`), v27/v28 failed the ECC (`-5`). v29 with the real 180.224 B firmware: `fw loaded: 180224 bytes`, pram 63996, dram 4904, `ecc ok at 000000 len 63996: e656`, `ecc ok at 000000 len 4904: e785`, `firmware started, chip id 87`, `fw task done`; touching the on-screen keyboard makes touch respond on the physical screen. v30 (kernel `#11`) keeps the behaviour with diagnostics in `dev_dbg`, the probe no longer reads the chip or firmware, and `build.sh` injects the firmware into the initramfs with `FIRMWARE_DIR` |
| Cheip OS root filesystem (0.6.46) | Installed on internal `userdata` and booted with the postmarketOS initramfs debug shell (`pmos_continue_boot`): reaches `graphical.target` with `cheip-shell.service` active as `user`; packages `cheip-shell-0.6.46-r0`, `postmarketos-ui-cheip-0.6.46-r0` and `cheip-device-xiaomi-cannong-0.1.0-r0`; SSH answers at `user@172.16.42.1` |
| Touch inside Cheip OS (v31-v32) | v31 (kernel v30 and DTB, postmarketOS initramfs) boots Cheip OS to `graphical.target` with SSH working, but the touch driver asks for `focaltech_ft8720m.fw` at 15.8 s, before the rootfs is mounted: the postmarketOS initramfs sets `firmware_class.path=/lib/firmware/postmarketos` and the `pmos.debug-shell` wait delays the rootfs mount, so the request fails with `-2`. v32 is the same kernel and DTB; the only change is the initramfs (`d5f2a477...`, 10.894.477 B) with `focaltech_ft8720m.fw` in `/lib/firmware/postmarketos/` (the rootfs also has it). Inside Cheip OS: `FocalTech FT8720M touchscreen ready`, `firmware started, chip id 87` at 16.1 s, `fts_ts` on `/dev/input/event3`, IRQ 28 `fts_ts` (count 3 to 18 after tapping); **touch works in Cheip OS on the physical screen** |

The log with one row per attempt is [experimentos.md](experimentos.md). In short:

- v1 and v2: first images, with a raw FDT in the `dtb` field and no AVB footer; ADB did not return and the captured pstore was only from stock Android.
- v3: DT table; LK reads the table but AVB rejects the image (no AVB footer, `avb_ret = 6`).
- v4: AVB footer and stock vbmeta added; AVB passes, but LK cannot create `/firmware` because the FDT has no free gap.
- v5: gap and string relocation added; the dtbo overlay fails because the DTB has no `/__symbols__`.
- v6: 62 stub nodes and `__symbols__` generated; the overlay passes and LK stops at `mt_boot.c:1120` because there is no `mediatek,scp` node.
- v7: disabled `scp` stub and `zone-movable-cma-memory` node added; those checks pass, `mblock_sanity_check:PASS`, and LK loops forever at `reserved_memory_conflict_check:1707 failed i:6 0:1:1:1`.
- v8: removed from the DTS every `/reserved-memory` node that LK injects (LK adds them itself as `mblock-<n>-<name>` after its check) and passes `ramoops.*` through bootargs. The phone enumerates a USB CDC ACM + ECM gadget, the initramfs shell answers on COM13 and the kernel log shows the 32 `mblock-*` nodes from LK, `ramoops`/pstore registered and UFS working. Wi-Fi still misses its firmware (`mediatek/mt6853/soc2_0_ram_mcu_3c_1_hdr.bin`).
- v9: one change in `drivers/gpu/drm/sysfb/simpledrm.c`: when the framebuffer is inside `System RAM` (LK reserves it `map non-reusable`, without `no-map`, so it is in the linear map), use `devm_memremap(..., MEMREMAP_WB)` + `iosys_map_set_vaddr` instead of `devm_ioremap_wc`, which arm64 refuses on RAM. `simpledrm` binds, `fb0`/`fbcon` (1080x2340, 135x146) and `/dev/dri/card0` exist; the physical screen is pending confirmation because at 31.7 s the kernel disables `panel-bias-positive`/`panel-bias-negative` (regulators without a consumer since there is no J22 panel driver).
- v10: one change in the DTS: `regulator-always-on` on `panel_pos` (GPIO137, VSP) and `panel_neg` (GPIO138, VSN). Both bias rails stay `state=enabled` past 31.7 s (the point where v9 disabled them) and for at least 4 minutes of uptime; `simpledrm`, `fb0` and `fbcon` work as in v9 with no errors. The physical screen is still totally black and `/sys/class/backlight` is empty: the bias cut was not the only cause, because mainline has no driver for the J22 panel (`j22_43_03_0c,vdo`; `mediatek-drm` only logs component matches and never binds `dsi@14013000`) and no driver for the FT8720M backlight.
- v11: first port of the J22 panel and LM36273 backlight drivers. `lm36273-backlight 7-0011` binds (`LM36273 bias up, backlight at 2047/2047`), `mediatek-drm` binds the DSI and creates `fb0: mediatekdrmfb` 1080x2340; `card1-DSI-1` is `connected`/`enabled`. This driver revision had no own log lines; the physical result is not recorded.
- v12: the J22 driver logs `J22 prepare`, `J22 init sequence done, err=0` and DCS power mode `0x9c`; `DSI_TXRX_CTRL=0x0001007C` (DIS_EOT set). `fb0`/DRM are active (`plane[37]` with fbcon fb 1080x2340 pitch 4352, CRTC `active=1`), but the DSI IRQ count stays at 9 over 2 s; fb fills and brightness changes are accepted. Physical result not recorded.
- v13: only kernel change vs v12: `DSI_TXRX_CTRL=0x0001003C` (DIS_EOT cleared, EOT enabled as in the GPL `MIPI_DSI_MODE_EOT_PACKET`). Same boot, panel answers, `fb0` and DRM active; white fill of `/dev/fb0` and brightness 2047 accepted, DRM `enabled connected`. The screen is uniform gray, no image, and no brightness change.
- v14: flashed with fastboot (`product: cannong`); kernel `#7 SMP PREEMPT Thu Dec 31 17:30:25 CET 2026`. New patch `0005-drm-mediatek-mtk-dsi-mt6853-use-vendor-vdo-timing.patch`: for MT6853 without DSC, horizontal byte counts are aligned to 4 bytes without subtracting D-PHY cycles and `DSI_HSTX_CKL_WC` is left untouched, as in the vendor GPL MT6853 driver. Capture confirms `HSA_WC=0x2C`, `HBP_WC=0x38`, `HFP_WC=0x14C`, `HSTX_CKL_WC=0x00010000`; `fb0` white fill and brightness 0/2047 are accepted, DRM `enabled connected`, bias `enabled`. The screen is still a **uniform gray screen with no image**. Capture in `capturas/v14-serial/`, detail in `experimentos.md`.
- v15: reflash of v14 (kernel `#7`) with I2C tools in the initramfs. With `fb0` white, the screen is uniform gray at brightness 2047, 0 and 2047 again. `i2cget` reads the LM36273 in i2c7@0x11: `REV=0x05`, `BC1=0x60`, `BC2=0xcd`, `BL_ENABLE=0x17`, `BIAS_CONF1=0x9e`, `BIAS_CONF2=0x11`, `VPOS/VNEG=0x1e`, `OPTION1=0x26`, `OPTION2=0x75`; brightness 2047 gives `BB_LSB/MSB=0x01/0xf3`, brightness 0 gives `0x00/0x00` and `BC2=0xcd`. That capture kept `fb0_blank=4`. Capture in `capturas/v15-lm36273/`, detail in `experimentos.md`.
- v16: test of `0x0c=0x26` (`i2cset -f -y 7 0x11 0x0c 0x26 b`) on v14 at brightness 2047 and 0, with `fb0` white and `blank=0`. The register reads back `0x26` and the screen stays uniform gray at 2047, 0 and 2047 again. Android logs read in the same session show the same LM36273 values except `0x0c=0x26` and `BB_LSB/MSB=0x07/0xf0` at 2047. Capture in `capturas/v16-mainline-0c26/`, Android comparison in `experimentos.md`.
- v17: new patch `0006-drm-mediatek-mtk-dsc-use-relay-mode-when-mt6853-panel-has-no-dsc.patch`: for `mt6853_dsc` without `dsc` (the J22 panel), `mtk_dsc_config()` writes only `DSC_RELAY` (bit 5) and `mtk_dsc_start()` does not write `DSC_EN`; the PECM30 path with DSC does not change. Flashed with fastboot (kernel `#8`): `DSC_CON=0x00000030`, `DSC_SHADOW=0x40`, `DSI_INTSTA=0x80005790` (busy, `BUFFER_UNDERRUN`, `INP_UNFINISH`), and `dmesg` now logs `commit wait timed out` on DSI-1 and `sync_state() pending due to 14012000.dsc`. `fb0` white fill and brightness 2047 are accepted, but the screen still shows **uniform gray, no image**. Capture in `capturas/v17-dsc-relay/`, detail in `experimentos.md`.
- v18: new patch `0006-drm-mediatek-mt6853-route-non-dsc-panels-directly-dither-to-dsi.patch`, replacing the v17 relay patch (`mtk_ddp_comp.c` change reverted). For a panel without DSC on MT6853, `mtk_crtc_bypass_dsc()` in `mtk_crtc.c` skips DSC0 in `hw_init`/`hw_fini` and links DITHER0 directly to DSI0, with direct routes in `mt6853-mmsys.h` (DITHER0 -> bypass SPR0 -> DSI0: `0xf20=BIT(0)`, `0xf2c=0`, `0xf10=BIT(0)`, `0xf30=1`); PECM30 with DSC and MT8195 do not change. Flashed with fastboot (kernel `#9`): `DSC_CON=0x10`, `DSI_INTSTA=0x80000790`, `FRAME_DONE` re-latches after clearing, no `commit wait timed out`, and with `fb0` white at brightness 2047 the physical screen shows **the terminal/console with a white background**. Capture in `capturas/v18-serial/`, detail in `experimentos.md`.
- v19: new patch `0007-input-focaltech-add-ft8720m-spi-driver.patch` (FocalTech FT8720M/FT8719 SPI driver, reads `focaltech_ft8720m.fw`, pram 63996 B and dram 4904 B); `build.sh` applies `0001` to `0007` and the DTS adds CS timings, `vdd-supply = <&mt6360_ldo2>` and LDO2 `VTP` 2.8 V always-on. Flashed with fastboot (kernel `#10`): the driver binds and creates `fts_ts` on `/dev/input/event3`, the ROM bootloader answers (`0x87 0x20`), but without firmware the chip id is `0xef` and there are no events. Capture in `capturas/v19-tactil/`, detail in `experimentos.md`.
- v20: same kernel `#10` and `Image-v19.gz`; initramfs v20 with `lib/firmware/focaltech_ft8720m.fw` (180.224 B, copy of `focaltech_ts_fw_xinli3th.bin`, kept outside the repo). Flashed with fastboot: the firmware loads (`fw loaded: 180224 bytes`, pram 63996, dram 4904, ECC OK, `firmware started, chip id 87`, `fw task done`) and touching and swiping produces events on `/dev/input/event3`. Capture in `capturas/v20-tactil/`, detail in `reportes/2027-01-02-tactil.md`.
- v21 to v24: driver revisions on the SPI identification. v21 (`boot-v21-touch.img` sha256 `4833fd2b...`) and v22 (`80aefca0...`) read blank SPI status (`03`, `0b`) and probe fails with `-ENODEV`; v23 (`cf32d4d1...`) identifies the chip through the ROM bootloader (`87 20`) but the application registers stay in `0xef` and probe times out (`-ETIMEDOUT`, -110); v24 (`10c6caf2...`) binds and creates `fts_ts` with `firmware 0xef`, no events. Captures in `capturas/v21-serial/` to `capturas/v24-serial/`.
- v25 to v28: firmware upload to chip RAM through the ROM bootloader (PRAM/DRAM with ECC). v25 (`ebfe6a42...`) adds the upload and a sample firmware; v26/v26b (`feb38e33...` / `6fc372c5...`) fail to find the file (`-2`); v27 (`24ead548...`) uploads a 131.072 B sample (`fw loaded: 131072 bytes`, pram 123464, dram 16022) but ECC mismatches (`host ffa9 tp 16ea`, -5); v28 (`a9441b91...`) probes smaller ECC blocks and gets `DIFF` on almost all (the last one that matches is `00f124 len 61732 host 0941 tp 0941 ok`, -5). Captures in `capturas/v21-serial/` to `capturas/v28-serial/`.
- v29: real firmware `focaltech_ft8720m.fw` (180.224 B, copy of `focaltech_ts_fw_xinli3th.bin`, kept outside the repo). `boot-v29-touch.img` sha256 `c9aafe72a13b0f31f04ca105cbd08883defc3de3ae04442401c05cbe720047df`: `fw loaded: 180224 bytes`, pram 63996, dram 4904, `ecc ok at 000000 len 63996: e656`, `ecc ok at 000000 len 4904: e785`, `firmware started, chip id 87`, `fw task done`; touching the on-screen keyboard makes touch respond on the physical screen. Captures in `capturas/v29-serial/` and `capturas/v29-touch/`.
- v30: same behaviour as v29 with clean-ups: diagnostics move to `dev_dbg`, the probe no longer reads the chip or the firmware, and the Kconfig text is fixed. `Image-v30.gz` sha256 `c16a88bb8951082c5841f573a00694fd28ce1e42d7c536940e30d24fe3759f8c` (kernel `#11`), `boot-v30-touch.img` sha256 `3657168584bf949c714d1daac83fc89c34da7fe37e13ced4274f4244b84faed6`. `build.sh` adds the firmware to the initramfs with `FIRMWARE_DIR` (`focaltech_ft8720m.fw`, kept outside the repo). Flashed with fastboot: `FocalTech FT8720M touchscreen ready`, `firmware started, chip id 87` at 16.1 s, `fts_ts` on `/dev/input/event3`, IRQ 28 `fts_ts`; touch confirmed on the physical screen. Capture in `capturas/v30-serial/`.
- v31: Cheip OS boot with the v30 kernel (`boot-cheip-v31.img` sha256 `2b566b713d2b1893a8a732dde372b685f08e3f000035800dbfb27c8b2034856e`): systemd reaches `graphical.target` with `cheip-shell.service` active and SSH working, but the touch driver requests `focaltech_ft8720m.fw` at 15.8 s, before the rootfs is mounted. The postmarketOS initramfs sets `firmware_class.path=/lib/firmware/postmarketos` at start and the `pmos.debug-shell` wait delays the rootfs mount, so the request fails with `-2`. Installing the firmware in the rootfs (`/usr/lib/firmware/postmarketos/focaltech_ft8720m.fw`) and rebooting gives the same failure. Capture in `capturas/v31-cheip-serial/`.
- v32: same kernel and DTB as v31; the only change is the initramfs with `focaltech_ft8720m.fw` in `/lib/firmware/postmarketos/` (the rootfs also has it). `boot-cheip-v32.img` sha256 `7d282fa999db47f02a299c842edd74fe7839e7684f88a8d3022f1e42288c3b2d`. Inside Cheip OS: `FocalTech FT8720M touchscreen ready`, `firmware started, chip id 87` at 16.1 s, `fts_ts` on `/dev/input/event3`, IRQ 28 `fts_ts` (count 3 to 18 after tapping); touch works in Cheip OS on the physical screen. Capture in `capturas/v32-cheip-serial/`.

No `boot` image is distributed here. The captures, images and backups are
local and kept out of the repository.

## Install

Cheip OS 0.6.46 runs on my phone with the mainline kernel and touch works in
the interface. Wi-Fi, GPU, audio, sensors, charging, modem, camera and suspend
do not work yet, so this is not a phone for every day. A photo of the phone
running Cheip OS is still to be added to this folder.

**Risk and backup.** The install replaces Android and writes over the
`userdata` partition. I only wrote to the `boot` and `userdata` partitions; I
never touched preloader, lk, tee or dtbo, and I did not re-lock the bootloader
(anti-rollback 1: do not re-lock it, or the phone is bricked). Before starting,
back up the stock boot image with Magisk root on Android and copy your data
somewhere else:

```sh
adb exec-out "su -c 'dd if=/dev/block/by-name/boot'" > stock-boot.img
```

These are the steps I ran on my phone:

1. Turn the phone off and enter fastboot with Volume Down + Power. Connect the
   USB cable and check it is the right phone: `fastboot getvar product` must
   say `cannong`.
2. Build the boot image with the pinned kernel and the real touch firmware
   (the firmware file `focaltech_ft8720m.fw` is kept outside the repo):
   `AVB_STOCK_BOOT=stock-boot.img FIRMWARE_DIR=/path/to/firmware bash devices/xiaomi-cannong/build.sh out`.
   The result is `out/boot.img`; `AVB_STOCK_BOOT` copies the AVB footer and
   vbmeta of the stock boot, because the LK bootloader does not load an image
   without them. `FIRMWARE_DIR` adds the firmware to the initramfs as
   `/usr/lib/firmware/postmarketos/focaltech_ft8720m.fw` and
   `/usr/lib/firmware/focaltech_ft8720m.fw`.
3. Write the boot image: `fastboot flash boot boot.img`
4. Write the Cheip OS 0.6.46 root filesystem image to `userdata`:
   `fastboot flash userdata <rootfs image>`
5. `fastboot reboot`. My test boot image carries `pmos.debug-shell` in its
   command line, so the postmarketOS initramfs stops at a debug shell on the
   USB serial console (921600 8N1) and waits. Send `pmos_continue_boot` to
   continue booting.
6. Wait for `graphical.target` with `cheip-shell.service` active. SSH answers
   at `user@172.16.42.1`. Touch works inside Cheip OS on v32.

To go back to Android, enter fastboot (Volume Down + Power) and write the
stock boot image back: `fastboot flash boot stock-boot.img`. Since writing
the Cheip OS root filesystem replaces `userdata`, restoring Android there
also needs the stock MIUI 14 Global fastboot ROM (`V14.0.4.0.SJEMIXM`). I
restored the stock boot after every failed kernel test; I have not flashed the
MIUI ROM back after installing Cheip OS.

`install.json` describes the same flow for the web installer. It is hidden
while the device status is `port`.

## Where to look

- [docs/INVESTIGACION.md](docs/INVESTIGACION.md): sources collected and what each one gives.
- [docs/PLAN.md](docs/PLAN.md): port phases and the measurable criterion of each attempt.
- [docs/BUCLE.md](docs/BUCLE.md): the loop Android+Magisk -> build -> fastboot -> logs.
- [docs/HARDWARE-cannong.md](docs/HARDWARE-cannong.md): hardware sheet with evidence.
- [docs/DRIVERS-cannong.md](docs/DRIVERS-cannong.md): driver matrix (stock 4.14 vs mt6853-mainline).
- [experimentos.md](experimentos.md): attempts v1 to v32, root cause and evidence of each one.
- [reportes/](reportes/): session notes (start with [2026-12-30-kernel.md](reportes/2026-12-30-kernel.md) and [2027-01-02-tactil.md](reportes/2027-01-02-tactil.md)).

## Kernel

Mainline kernel from https://github.com/mt6853-mainline/linux, pinned to commit
`43bc14ae190f2fc181113e4f1fd594b937bb24f9` (branch `pecm30-v7.3`). The tarball
of that commit has sha512
`52fd3688577634c16d9f58a698852a0e91f737ee7649519f4a15e3fd642a93cd1377ba5d17aa1a34889ee775a6655c89e56684949e213dafbaa2127670bb90ce`.
`build.sh` checks it before building; details are in
[kernel/README.md](kernel/README.md).

## Tools

- Read-only, tested on the phone: `bash tools/estado.sh`, `bash tools/leer-pstore.sh`, `bash tools/capturar-logs.sh`.
- `bash tools/construir-boot.sh <output.img>`: builds the boot image on host (DT table, dtbo stubs, AVB footer from a stock `boot.img`). Used for v1 to v32.
- `tools/captura-v14-serial.sh` and `tools/captura-lm36273-i2c.sh`: shell scripts pasted over COM13 for the v14 to v17 captures (fb0 white fill, brightness, DSI and LM36273 registers).
- `bash tools/probar-boot.sh <image.img> --si`: draft, not executed (writes to `boot`: only with approval).
- `bash devices/xiaomi-cannong/build.sh`: reproduces the pinned kernel, initramfs and `boot.img` on host.

## Layout

| Path | Content |
|---|---|
| `README.md` | This file |
| `device.json` | Device facts, maintainer, tested version, works and missing |
| `install.json` | Tested fastboot steps for the web installer |
| `kernel/` | DTS, config, patches `0001-...` to `0007-...` and kernel notes |
| `build.sh` | Reproducible host build |
| `docs/` | Research, plan, loop, hardware and driver notes |
| `reportes/` | Session notes |
| `tools/` | Read-only capture scripts and the boot image builder |

## License

GPL-3.0-or-later, same as Cheip OS. See [LICENSE](LICENSE).
