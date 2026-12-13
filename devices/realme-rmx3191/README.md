# Realme C25 (`realme-rmx3191`)

Realme C25, model **RMX3191**. MediaTek Helio G70 (**MT6769V/CB**), arm64,
4 GB RAM, 6.5" 720x1600 LCD, 64/128 GB eMMC, microSD.

> **Status: work in progress, nothing boots yet.** This folder starts the
> port; it is not a working Cheip OS device and will not be until MT6769 is
> supported by a mainline kernel.

## Why this is not a normal port

`docs/PORTING.md` asks for a phone that boots a **mainline** Linux kernel
under postmarketOS. The blocker for the C25 is one step earlier:

- **No MT6769 support in mainline.** Current `torvalds/linux` has no
  `mt6769`/`mt6768`/`mt6765` device tree at all. Only the mt6765
  clock and pinctrl drivers exist (`clk-mt6765.c`,
  `pinctrl-mt6765.c`); they are the closest reference, not a base you can
  boot. The MediaTek SoCs with a full DTS upstream are older or different
  parts (`mt6795`, `mt6797`, `mt6779`, `mt8183`, …).
- **Bootloader.** Unlock with Realme's *In-Depth Test* app, then `fastboot`.
  Availability changes by region and Realme UI version, so it must be
  checked on the actual phone. There is no lk2nd path: lk2nd is
  Qualcomm-only.
- **GPU.** Mali-G52 2EEMC2. Panfrost supports G52 upstream, but no device in
  `devices/` runs Mali, so this is untested with the Cheip OS shell.

The project owner's answer to the Realme C21 request (Helio G35, MT6765 —
the same situation) is in issue #82: *"possible but needs extra work"*.
This port is tracked in issue #221 and draft pull request #222.

## Hardware

From Realme's published Android 11 source for this family
(`realme-kernel-opensource/realme8_C25_C25s_Narzo30_Narzo50A_AndroidR_kernel_source`;
the vendor tree names the platform `mt6768` and the project `even`: `2167A`,
`2167B`, `2167C`, `2167D`, `216AF`, `216B0`, `216B1`):

| Part | What the vendor tree says | Mainline state |
|---|---|---|
| SoC | MediaTek MT6769V/CB (Helio G70), 2x A75 + 6x A55, vendor name `mt6768` | no DTS; mt6765 clk/pinctrl only |
| GPU | Mali-G52 2EEMC2 | Panfrost driver exists, untested here |
| PMIC | MediaTek MT6358 (`mediatek/mt6358.dtsi`) | `mt6358-regulator` exists |
| Charger | MT6370 (Type-C/PD) plus TI BQ2589x as primary and SY6974 as slave; internal gauge (`qcom,external_gauge` is commented out) | `mt6370-charger`/regulator/TCPC exist; no gauge driver |
| Storage | eMMC 5.1 | `mtk-sd` driver, needs the SoC clocks/pinctrl |
| Display | 720x1600, **3-lane** DSI, RGB888, video mode (command mode switch), PLL 360 MHz / 735 Mbps. Three panel variants by production: Ilitek ILT7807S (HLT), Ilitek ILI9882N (Truly), Novatek NT36525B (BOE). Bias SM5109/OCP2130 at i2c0 `0x3e` | `mtk_dsi` exists; panel driver missing |
| Touch | **SPI2**, IRQ GPIO 1, reset GPIO 23; "noflash" module that can be Ilitek ILI9882N/ILI9881H, Novatek NT36525B, Focaltech FT8006S or Himax HX83102D | mainline has I2C touch drivers for some of these parts, not this SPI module |
| Wi-Fi/BT | integrated MT6768 connsys (`mediatek,mt6768-consys`), not a separate PCIe/USB chip | no connsys driver; `mt76` does not cover it |
| Modem | MT6768 ccci | not supported in mainline on this SoC |
| NFC | NXP on i2c3 `0x28` | no driver in mainline |
| Camera | project camera dtsi (`cust_mt6769_camera_even.dtsi`), MT6768 ISP | not supported in mainline on this SoC |

The panel and touch are **multi-source**: which part a phone has depends on
the production batch, so a port has to support all the listed variants (or
detect them at runtime, as the vendor driver does).

## Bring-up order

The first goal is not Cheip OS: it is **any** mainline kernel that prints
on the screen or over USB. Follow `docs/PORTING.md`, step 2, in this order:

1. pinctrl + clock drivers for MT6769 (use `clk-mt6765.c` /
   `pinctrl-mt6765.c` as the reference; the register layout is close but not
   identical)
2. MT6358 PMIC: regulators, RTC, power/resin keys
3. UART and `mtk-sd` (eMMC), so the phone can boot to a shell
4. USB peripheral mode (`mtu3` + USB PHY) for `ssh user@172.16.42.1`
5. Display: simple framebuffer from the bootloader first, then `mtk-drm` + DSI
   and the panel driver (three panel variants, see above)
6. Touch (SPI2 module, four possible controllers) and backlight
7. Charging and battery (MT6370 + BQ2589x/SY6974; battery level is the
   hardest part, there is no mainline gauge)
8. Wi-Fi, Bluetooth — needs a connsys driver that does not exist yet
9. Panfrost GPU
10. Audio, sensors, modem, camera (in that order, as far as mainline allows)

Each step that becomes a kernel change goes in `kernel/` as a numbered
patch with a header: what it does, why, and how it was tested.

## Folder contents

| Path | What it is |
|---|---|
| `device.json` | status, maintainer, what works (nothing yet) |
| `kernel/README.md` | what MT6769 needs before patches exist |
| `install.json` | draft install flow, hidden until the device is `ready` |
| `README.md` | this file |

There is no `build.sh` yet on purpose: there is no kernel package or boot
image to build. It arrives with the first working kernel.

## Install (by hand, draft)

Nothing here works yet. The intended route, once an image exists:

1. Back up the phone and copy the stock `boot` image.
2. Unlock with Realme *In-Depth Test*: install the app, apply, wait for the
   approval, enable OEM unlocking, then `fastboot flashing unlock`
   (or `fastboot oem unlock`, whichever this bootloader accepts).
3. Try without flashing: `fastboot boot boot.img` (if this bootloader
   allows it). If it does not, flash only the boot partition and keep the
   stock image for the way back.
4. Root filesystem on `userdata` or a microSD card, as with the other
   Android ports.

To go back: `fastboot flash boot stock-boot.img` and restore the backup.

## Before opening a pull request

- The maintainer is `itskuhaze`; a device without a maintainer goes back to
  testing.
- Run `python3 tools/device_check.py devices/realme-rmx3191`.
- Open the pull request only when the phone boots and the folder matches
  `docs/OFFICIAL-PORTS.md`; draft is fine while the work goes on (this is
  draft pull request #222).
