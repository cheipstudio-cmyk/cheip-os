# `realme-rmx3191`: kernel

There are no patches yet. This file is the plan, so the folder says what is
missing instead of pretending to build.

## Starting point

The only public kernel for this phone is Realme's Android 11 source drop
(kernel 4.14, MT6769 vendor tree). It cannot run the Cheip OS shell: no
DRM/KMS, no Mesa, vendor-only drivers. Read it for hardware facts (panel,
touch, Wi-Fi part, regulators), do not port it.

Upstream has no MT6769 (or MT6765) support, so these blocks have to exist
before a single patch can be written against mainline:

| Block | Upstream starting point |
|---|---|
| Clocks | `drivers/clk/mediatek/`, the MT6765/MT6779 tables as a shape |
| Pinctrl | `drivers/pinctrl/mediatek/`, pin table from the vendor DTS |
| PMIC | MT6358 (`drivers/mfd/mt6397`, `drivers/regulator/mt6358-regulator`) |
| Storage | `drivers/mmc/host/mtk-sd.c` |
| USB | `drivers/usb/mtu3/` plus the MT6769 PHY |
| Display | `drivers/gpu/drm/mediatek/` (DSI + MIPI panel) |
| Touch | generic driver once the part is known |
| GPU | Panfrost (`drivers/gpu/drm/panfrost/`) for Mali-G52 |
| Wi-Fi | `mt76` / `btmtk`, depending on the combo part |

## Patch order

Number the patches `0001-…` upward, one topic each, with a header saying
what it does, why and how it was tested (`docs/PORTING.md`):

1. `0001-arm64-dts-mediatek-add-mt6769.dtsi` — SoC skeleton
2. clocks, pinctrl, PMIC regulators
3. `mtk-sd` eMMC + UART, so the phone reaches a shell
4. USB peripheral mode
5. display (simple framebuffer, then DSI panel)
6. touch and backlight
7. charging/battery, Wi-Fi/BT, Panfrost, audio

Generic fixes go upstream as well; device-only quirks stay here.

## Config

No `config-additions` yet. Add one line per option that the arm64 defconfig
does not already set, with the driver that needs it.
