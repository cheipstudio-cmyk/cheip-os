# `realme-rmx3191`: kernel

There are no patches yet. This file is the plan, so the folder says what is
missing instead of pretending to build.

## Starting point

The only public kernel for this phone is Realme's Android 11 source drop
(kernel 4.14, vendor platform `mt6768`, project `even`). It cannot run the
Cheip OS shell: no DRM/KMS, no Mesa, vendor-only drivers. Read it for
hardware facts (panel, touch, regulators, connectors), do not port it.

Upstream has no MT6769/MT6768 device tree, so these blocks have to exist
before a single patch can be written against mainline:

| Block | Upstream starting point |
|---|---|
| Clocks | `drivers/clk/mediatek/clk-mt6765.c` — closest layout, needs MT6769 tables |
| Pinctrl | `drivers/pinctrl/mediatek/pinctrl-mt6765.c` + a new pin table |
| PMIC | MT6358: `drivers/mfd/mt6397`, `drivers/regulator/mt6358-regulator` |
| Charger | MT6370: `drivers/power/supply/mt6370-charger.c`, `drivers/regulator/mt6370-regulator.c`, Type-C/PD in `drivers/usb/typec/` |
| Storage | `drivers/mmc/host/mtk-sd.c` |
| USB | `drivers/usb/mtu3/` plus the MT6769 PHY |
| Display | `drivers/gpu/drm/mediatek/` (DSI + MIPI panel); the vendor panel is 720x1600, 3-lane, RGB888, video mode, PLL 360 MHz / 735 Mbps |
| Panel | three production variants: Ilitek ILT7807S (HLT), Ilitek ILI9882N (Truly), Novatek NT36525B (BOE). Init sequences are in the vendor `lcm/` drivers. Bias SM5109/OCP2130 on i2c0 `0x3e` |
| Touch | SPI2 at 9.6 MHz, IRQ GPIO 1, reset GPIO 23; Ilitek ILI9882N/ILI9881H, Novatek NT36525B, Focaltech FT8006S or Himax HX83102D. Mainline has I2C drivers for some parts, not this SPI module |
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
