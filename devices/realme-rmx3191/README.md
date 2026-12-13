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
  `arch/arm64/boot/dts/mediatek/mt6769.dtsi` and no `mt6765.dtsi` either.
  The MediaTek SoCs present there are older or different parts (`mt6795`,
  `mt6797`, `mt6779`, `mt8183`, …). Clocks, pinctrl, the MT6358 PMIC,
  storage and display for this SoC have to be written and sent upstream
  first.
- **Bootloader.** Unlock with Realme's *In-Depth Test* app, then `fastboot`.
  Availability changes by region and Realme UI version, so it must be
  checked on the actual phone. There is no lk2nd path: lk2nd is
  Qualcomm-only.
- **GPU.** Mali-G52 2EEMC2. Panfrost supports G52 upstream, but no device in
  `devices/` runs Mali, so this is untested with the Cheip OS shell.

The project owner's answer to the Realme C21 request (Helio G35, MT6765 —
the same situation) is in issue #82: *"possible but needs extra work"*.
There is no C25 issue or pull request yet; open Realme requests are #82
(C21) and #91 (Narzo 50).

## Hardware

| Part | Chip | Mainline state |
|---|---|---|
| SoC | MediaTek MT6769V/CB (Helio G70), 2x A75 + 6x A55 | not supported |
| GPU | Mali-G52 2EEMC2 | Panfrost driver exists, untested here |
| PMIC | MediaTek MT6358 | driver exists for other MT676x boards, not wired up for this SoC |
| Storage | eMMC 5.1 | `mtk-sd` driver, needs the SoC clocks/pinctrl |
| Display | 720x1600 MIPI-DSI panel | `mtk-drm`/DSI driver, panel needs a DT node |
| Touch | unknown until the vendor DTB is read | generic driver likely |
| Wi-Fi/BT | MediaTek combo (exact part to confirm from vendor DTB) | `mt76`/`btmtk`, depends on the part |
| Charging | MT6358 + fuel gauge (part to confirm) | driver exists |
| Modem | MediaTek LTE | not supported in mainline on this SoC |
| Camera | unknown | not supported in mainline on this SoC |

Fill the unknowns from the vendor kernel sources and the RMX3191 device
tree before writing patches.

## Bring-up order

The first goal is not Cheip OS: it is **any** mainline kernel that prints
on the screen or over USB. Follow `docs/PORTING.md`, step 2, in this order:

1. pinctrl + clock drivers for MT6769 (topckgen, infracfg, apmixedsys)
2. MT6358 PMIC: regulators, RTC, power/resin keys
3. UART and `mtk-sd` (eMMC), so the phone can boot to a shell
4. USB peripheral mode (`mtu3` + USB PHY) for `ssh user@172.16.42.1`
5. Display: simple framebuffer from the bootloader first, then `mtk-drm` + DSI
6. Touch, backlight
7. Charging and battery
8. Wi-Fi, Bluetooth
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

- Replace `itskuhaze` in `device.json` with the GitHub user who owns
  the port; a device without a maintainer goes back to testing.
- Run `python3 tools/device_check.py devices/realme-rmx3191`.
- Open the pull request only when the phone boots and the folder matches
  `docs/OFFICIAL-PORTS.md`; draft is fine while the work goes on.
