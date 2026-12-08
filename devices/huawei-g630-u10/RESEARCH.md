# Research evidence — Huawei Ascend G630-U10 / G630-U10V100R001C00B119

Purpose: record why this is a documentation-only port candidate. **Verified facts** come from static analysis of the supplied firmware artifacts or from directly checked upstream sources on 2026-12-08. **Inferences** are explicitly labelled and must not be treated as device support.

## Verified facts — local firmware artifacts

| Fact | Value | Source | Confidence |
|---|---|---|---|
| Stock fingerprint | `Huawei/G630-U10/hwG630-U10:4.3/HuaweiG630-U10/C00B119:user/ota-rel-keys,release-keys` | Stock ROM `build.prop` (local firmware artifact) | High |
| Android version | 4.3, SDK 18, GRJ90 | Stock ROM `build.prop` | High |
| Build date | 2014-05-16 | Stock ROM `build.prop` | High |
| SoC platform property | `ro.board.platform=msm8610` | Stock ROM `build.prop` | High |
| Kernel source path | `kernel/huawei/msm8610/` | Stock ROM build metadata | High |
| Platform metadata | `HW8x12` | Stock `UPDATE.APP` metadata | Medium-High (label only; not a mainline SoC name) |
| DTB model / compatible | `Qualcomm MSM 8610 QRD G630-U10 v2`; `qcom,msm8610-qrd`, `qcom,msm8610`, `qcom,qrd` | Stock DTB | High |
| Board ID | `0x1f53` | Stock DTB | High |
| Downstream kernel | Linux 3.4.0+, GCC 4.7, SMP PREEMPT, built 2014-12-16 | Kernel image / build metadata | High |
| Stock kernel platform strings | `msm8610_init`, `msm8610_init_gpiomux`, `qcom,msm8610`; **zero** `msm8212` hits | Stock B119 BOOT kernel extracted from `UPDATE.APP` and decompressed | High |
| Stock kernel cmdline | `androidboot.hardware=qcom user_debug=31 msm_rtb.filter=0x37` | Stock B119 BOOT image header (byte 64) | High |
| Stock GPT | 28 entries, including boot 12 MiB, recovery 16 MiB, cust 256 MiB, cache 192 MiB, system 1024 MiB, userdata 1024 MiB, grow remainder; microSD is `mmcblk1` | Stock GPT partition image in `UPDATE.APP` | High |
| Touch controllers | G630-U10 DTB enables both `synaptics_dsx_i2c@70` (product `g630`, 720x1280) and `goodix,Goodix-TS@5d`; neither is disabled. Stock ramdisk ships Synaptics DS4 firmware `tp/1191601.img`; SYSTEM ships Junda, OFILM, Goodix and Cypress CYTTSP4 firmware; MMI detects synaptics/cypress/goodix/Focaltech/M-Star. Exact fitted controller is unit-dependent. | Stock DTB, stock ramdisk and SYSTEM image | High for multi-vendor support; low for any specific unit |
| Wi-Fi / FM / audio | WCNSS Wi-Fi; Iris FM; msm8x10 audio codec | Stock DTB | High |
| Sensors | AKM09911, Rohm, LIS3xh, ISL29044, TMD277x | Stock DTB | High |
| Cameras | Sony IMX219; OV8858, OV9724, S5K9A1 | Stock DTB | High |
| Battery string | 2000 mAh | Stock DTB | High |
| Panel selection | `gpio_lcd_id0` / `gpio_lcd_id1` at boot; candidates 480x800, 480x854, 540x960, 1280x720 | Stock DTB | High (candidates), low for any specific unit |
| Bootloader | Qualcomm LK-derived ABOOT with Huawei dload mode | Local bootloader artifact | Medium-High |
| Supplied recovery | Community CyanogenMod 11 (4.4.4 KTU84Q, `cm_g630`, `test-keys`, 2016), **not stock** | Local `recovery.img` ramdisk/build props | High |
| Recovery identities | `ro.product.device=g630`, `ro.product.board=g630` | Local `recovery.img` ramdisk | High |
| Recovery fstab | `/dev/block/platform/msm_sdcc.1/by-name/{boot,recovery,cache,cust,userdata,grow,system}`; external SD `/dev/block/mmcblk1p1` | Local `recovery.img` ramdisk `recovery.fstab` | High |
| Recovery ADB USB IDs | `18D1:4EE2` (recovery only) | Local `recovery.img` ramdisk | High |

## Verified facts — upstream sources (checked 2026-12-08)

| Fact | Value | Source | Confidence |
|---|---|---|---|
| Mainline DTS | No `msm8610`, `msm8212` or `msm8x12` device tree | <https://api.github.com/repos/torvalds/linux/contents/arch/arm/boot/dts/qcom> | High |
| postmarketOS port | No G630 device package in pmaports | <https://gitlab.com/postmarketOS/pmaports> | High |
| lk2nd | No msm8610 support | <https://github.com/msm8916-mainline/lk2nd> | High |
| Unlock service | Huawei ended bootloader unlock-code service on 2018-07-25 | <https://consumer.huawei.com/en/community/details/topicId_145143> | High |
| Community recovery tree | Android TWRP tree for G630 exists, Android-only | <https://github.com/EfranDev/android_device_huawei_g630-twrp> | High |
| Community kernel | Android msm8610 kernel source exists, downstream-only | <https://github.com/Project-Satori/android_kernel_huawei_msm8610> | High |
| Cheip OS requirement | Shell needs mainline kernel with DRM/KMS + Mesa | Local repository `docs/PORTING.md` | High |
| msm8226 reference | msm8226-mainline and the Moto G falcon DT are a different SoC family; useful only as a structural example, not reusable for MSM8610 | <https://github.com/msm8226-mainline/linux> and upstream DTS listings | High |

## Inferences — not verified support claims

| Inference | Basis | Confidence |
|---|---|---|
| `HW8x12` is the Huawei package label for this MSM8610 board; third-party spec databases calling the G630-U10 "MSM8212" are wrong for build B119 | Stock `UPDATE.APP` label plus decompressed stock kernel (`msm8610_init`, `qcom,msm8610`, zero `msm8212` hits) and exact G630-U10 DTB | High — conflict resolved |
| The exact panel, touch vendor and RAM capacity of a unit require physical/board inspection | All 19 panel nodes and both Synaptics/Goodix touch nodes are enabled; selection is by GPIO lcd_id and runtime touch_info; no RAM capacity in firmware | High |
| 720x1280 is the likely U10 panel | Synaptics node is configured 720x1280 and `ro.sf.lcd_density=320`, but this is not a stock DTB default | Medium — inference, not fact |
| Existing CM11-for-U251 work might be adaptable to G630 | Shared SoC family, Android-only evidence | Low |
| A RAM-only chainload might be possible without an unlock | LK-derived ABOOT behaviour elsewhere; **no G630-U10 bypass was verified** | Low — do not act on this |
| `pmos_device` `qcom-msm8610-g630-u10` is a plausible future name | Consistent with pmaports naming conventions | Low; intended/aspirational only |

## Conclusion

No mainline kernel, no DRM/KMS/Mesa path, no postmarketOS package, no lk2nd support and no verified unlock path exist for this board. Therefore `works: []`, `install: blocked`, no patches, no config additions and no bootable artifact. Nothing in this folder has been tested on hardware.
