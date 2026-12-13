# `realme-rmx3191`: kernel

There are no patches yet. This file is the plan, so the folder says what is
missing instead of pretending to build.

## Starting point

Two public kernel trees exist, and they are not the same build:

- the phone's **running firmware**, kernel **4.14.186**, build
  `RMX3191_11.A.01_0010_202203182203`, project **20761**
  ([cumaRull/RMX3191-DUMP-FW](https://github.com/cumaRull/RMX3191-DUMP-FW)):
  `boot.img`, `dtbo.img`, decompiled `bootdts/`, `dtbodts/` and `ikconfig`.
  This is the ground truth for what the hardware is.
- Realme's **Android 11 source drop** (kernel 4.14, vendor platform
  `mt6768`, project `even`: `2167A`…`216B1`). Same family, different
  project; it is where the driver source lives, but its DTS does not match
  the phone everywhere.

Neither can run the Cheip OS shell: no DRM/KMS, no Mesa, vendor-only
drivers. Read them for hardware facts (panel, touch, regulators,
connectors), do not port them.

Upstream has no MT6769/MT6768 device tree, so these blocks have to exist
before a single patch can be written against mainline:

| Block | Upstream starting point |
|---|---|
| Clocks | `drivers/clk/mediatek/clk-mt6765.c` — closest layout, needs MT6769 tables |
| Pinctrl | `drivers/pinctrl/mediatek/pinctrl-mt6765.c` + a new pin table |
| PMIC | MT6358: `drivers/mfd/mt6397`, `drivers/regulator/mt6358-regulator` |
| Charger | **SY6974** (the running firmware does not build BQ2589x). No `sy6974` driver upstream; `bq25890_charger.c` is the closest BQ2589x-like part and a good base |
| Storage | `drivers/mmc/host/mtk-sd.c` |
| USB | `drivers/usb/mtu3/` plus the MT6769 PHY |
| Display/panel | `drivers/gpu/drm/mediatek/` (DSI + MIPI panel). 720x1600, 3-lane DSI, RGB888, video mode, PLL 360 MHz / 735 Mbps. Three production variants, all built into the firmware: Ilitek ILT7807S (HLT), Ilitek ILI9882N (Truly), Novatek NT36525B (BOE). Init sequences are in the vendor `lcm/` drivers. Bias SM5109/OCP2130 on i2c0 `0x3e` |
| Touch | SPI2 at 9.6 MHz, IRQ GPIO 1, reset GPIO 23. The running firmware builds only **Ilitek ILI9882N** (`CONFIG_TOUCHPANEL_ILITEK_ILITEK9882N=y`) through OPPO's TP framework; the DTBO still lists Novatek NT36525B, Focaltech FT8006S and Himax HX83102D compatibles. Mainline has I2C drivers for some of these parts, not this SPI module |
| GPU | Panfrost (`drivers/gpu/drm/panfrost/`) for Mali-G52 |
| Wi-Fi/BT | integrated MT6768 connsys, **no driver upstream** (`mt76` is for separate chips) |
| Modem | MT6768 ccci, no driver upstream |
| Fuel gauge | none upstream; battery level needs new work |

## Patch order

Number the patches `0001-…` upward, one topic each, with a header saying
what it does, why and how it was tested (`docs/PORTING.md`):

1. `0001-arm64-dts-mediatek-add-mt6769.dtsi` — SoC skeleton, reusing the
   mt6765 clock/pinctrl drivers where the registers match
2. pinctrl, clocks, MT6358 regulators
3. `mtk-sd` eMMC + UART, so the phone reaches a shell
4. USB peripheral mode
5. display (simple framebuffer, then DSI panel; pick one panel variant first)
6. touch and backlight
7. charging and battery
8. Wi-Fi/BT (blocked on connsys, not a small patch)
9. Panfrost, audio, sensors
10. modem, camera (blocked on MT6768 drivers that do not exist upstream)

Generic fixes go upstream as well; device-only quirks stay here.

## Config

No `config-additions` yet. Add one line per option that the arm64 defconfig
does not already set, with the driver that needs it.
