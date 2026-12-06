# Device tree work for `huawei-g630-u10`

`qcom-msm8212-huawei-g630-u10.dts` in this folder is the **first-stage**
mainline device tree. It enables only SoC, memory, storage, USB, PMIC and
touch. The values are **recovered from the vendor device tree**, not guessed.
Full paths and more detail are in
[`../../../huawei-g630-u10-dump/HARDWARE-FACTS.md`](../../../huawei-g630-u10-dump/HARDWARE-FACTS.md).

The same DTS is packaged as
`../kernel/0001-arm-dts-qcom-msm8212-add-huawei-g630-u10.patch`, which was
checked with `git apply --check` against the MSM8212 tree. It has not been
compiled with `dtc` or booted on a phone.

## Source of truth

- Vendor board file:
  `../huawei-g630-u10-dump/vendor-kernel/android_kernel_huawei_msm8212/arch/arm/boot/dts/huawei-g630-u10-va-v2.dts`
- Includes:
  `../huawei-g630-u10-dump/vendor-kernel/android_kernel_huawei_msm8212/arch/arm/boot/dts/huawei-g630-u10-va/`
- Exact binary DTB from the G630 TWRP `dt.img`:
  `../huawei-g630-u10-dump/extracted_dtbs/15_dtbdump_Qualcomm_MSM_8610_QRD_G630-U10_v2.dtb`
- Mainline base:
  `../huawei-g630-u10-dump/mainline/msm8212-extracted/qcom-msm8212.dtsi`
  and `qcom-pm8110.dtsi` from the upstream branch.

Do not commit vendor blobs or the vendor tree into this repository.

## Board identity (from the vendor DTS)

```
model       = "Qualcomm MSM 8610 QRD G630-U10 v2"
compatible  = "qcom,msm8610-qrd", "qcom,msm8610", "qcom,qrd"
board-id    = <8019 4>
msm-id      = <147 0x10001>, <165 0x10001>, <161 0x10001>, <162 0x10001>,
              <163 0x10001>, <164 0x10001>, <166 0x10001>
product     = "G630_U10"       (huawei-fac.dtsi)
hardware    = "HD1G630M"
```

The SoC is MSM8610; the mainline MSM8212 DTSI is the closest available base.
PMIC is PM8110.

## Minimum nodes for the first boot

Write `qcom-msm8212-huawei-g630-u10.dts` from the mainline MSM8212 SoC DTSI
and Lumia common DTS, adding only:

- `model` / `compatible` from above
- 1 GB memory, base/size from the vendor DTB
- `chosen` bootargs `clk_ignore_unused pd_ignore_unused`
- `aliases`: `mmc0 = &sdhc_1` (eMMC), `mmc1 = &sdhc_2` (microSD)
- `sdhc_1`: `vmmc-supply = <&pm8110_l17>`, `vqmmc-supply = <&pm8110_l6>`
- `sdhc_2`: `vmmc-supply = <&pm8110_l18>`, `vqmmc-supply = <&pm8110_l21>`
- USB in peripheral mode with a dummy extcon
- PM8110 regulators, pinctrl and `pm8110_resin` as KEY_VOLUMEDOWN
- GPIO keys from the Lumia common DTS: volume up GPIO 72

Add nothing else until the kernel reaches a shell over USB.

## Recovered values for later bring-up

| Node | Values from the vendor DTS |
| --- | --- |
| Panel | BOE NT35521, DSI video, 720×1280, 60 Hz, 24 bpp, 4 lanes, H 92/92/12, V 12/16/5, reset `<1 1> <0 20> <1 120>`, timings `7b 1b 12 00 40 49 17 1e 1e 03 04 00`; also OTM1283A and NT35592 variants |
| Touch | Synaptics DSX I²C `0x70`, IRQ GPIO 1, reset GPIO 0, `pm8110_l19` + `pm8110_l14`; alternate Goodix GT9xx `0x5d` |
| Wi-Fi | WCN3620, firmware `1.4.1.2`, public file id `G630_U10` |
| Bluetooth | Firmware `1.4.1.2`, power level `level8` |
| Battery | PM8110 BMS/charger, 2000 mAh HB3742A0EBC profiles, `vddmax=4350 mV`, `vddsafe=4380 mV`, `tchg=360 min` |
| Memory hole | Remove `0x12c00000` size `0x100000` |
| Vibrator | PM8110, 2700 mV, 15 s timeout |
| Buttons | Button backlight LED on PM8110; volume keys from Lumia common DTS |
| Sensors | APDS-9930 `0x39` IRQ 80, AKM09911 `0x0c` IRQ 83 reset 84, Rohm `0x1e` / ST LIS3XH `0x18` accel IRQ 81/82, ISL29044 `0x44` |
| Camera | IMX219/OV8858/S5K9A1 rear, OV9724 front, LM3642 flash at `0x63` GPIO 18, rails `pm8110_l7` and `pm8110_l22` |
| Audio | `qcom,audio-routing` from `huawei-audio.dtsi`, product id `g630u`, audio params `G630_U10_audio_B01` |
| microSD | `/dev/block/mmcblk1p1` from `recovery.fstab` |

## Build and test

```sh
dtc -I dts -O dtb -o qcom-msm8212-huawei-g630-u10.dtb \
    qcom-msm8212-huawei-g630-u10.dts
```

Then feed the DTB to `build.sh` as `DTB=...` from the parent folder, or use
the stock-style `QCDT=.../dt.img` path. Test with `fastboot boot`; never
flash the boot partition until the image has booted successfully from RAM.
