# `realme-rmx3191`: kernel bring-up

The port has no RMX3191-specific mainline patch series yet. The kernel work is
now based on the active MT6768 mainline development tree rather than treating
the SoC family as completely unsupported.

## Important upstream status (2026-12-13)

- `torvalds/linux` does not yet contain the complete MT6768 platform port.
  An initial MT6768 series was posted to LKML on 2026-11-26; check its review
  and merge status before claiming upstream support.
- The active development tree is
  [mt6768-mainline/linux](https://github.com/mt6768-mainline/linux), branch
  `cleanup`. It contains `mt6768.dtsi`, MT6768 clock and pinctrl support,
  `mt6768_defconfig`, and reference board DTS files.
- **Useful G70 clue:** the shared `mt6768.dtsi` documents a hardware segment
  named `MT6767 (Helio G70)`, selected by HW mask `0x018`. This is a strong
  lead for RMX3191, but it does **not** by itself prove that the phone's
  reported `MT6769V/CB` is register-compatible with every MT6768 node.
  Confirm the SoC ID, register map, clocks, pin mux and memory layout against
  the RMX3191 firmware dump before enabling nodes.
- The development tree's `mt6768-realme-monet.dts` is for Realme C3, not
  RMX3191. Do not copy its panel, GPIO, charger or battery settings as C25
  facts.

## Sources and evidence

1. **RMX3191 firmware dump (hardware ground truth):**
   [cumaRull/RMX3191-DUMP-FW](https://github.com/cumaRull/RMX3191-DUMP-FW).
   The referenced build is `RMX3191_11.A.01_0010_202203182203`, kernel
   `4.14.186`, project `20761`. Use its boot DTB/DTBO and config as the
   source of board-specific values.
2. **Realme Android 11 kernel source (driver reference only):**
   [realme8_C25_C25s_Narzo30_Narzo50A_AndroidR_kernel_source](https://github.com/realme-kernel-opensource/realme8_C25_C25s_Narzo30_Narzo50A_AndroidR_kernel_source).
   It is a related vendor platform tree, not a substitute for the exact
   RMX3191 DTB.
3. **Mainline development baseline:**
   [mt6768-mainline/linux](https://github.com/mt6768-mainline/linux), branch
   `cleanup`. The first build script compiles this reference baseline only.

## What can be reused, and what must be validated

| Area | Current lead | RMX3191 work still required |
|---|---|---|
| SoC DTS | `mt6768.dtsi` in the development tree | Confirm MT6769V/CB compatibility and create a C25 board DTS from the actual dump |
| G70 silicon variant | `opp-supported-hw = <0x018>` is documented for Helio G70 | Verify the silicon segment/fuse value on this device before enabling its OPPs |
| Clocks | MT6768 clock drivers in the development tree | Compare register bases, muxes, gates and resets with the C25 firmware |
| Pinctrl | MT6768 pinctrl driver and pinfunc header | Verify the C25 pin assignments; do not assume all package pins are bonded |
| PMIC | MT6358 support in the development tree | Reconcile regulator rails and consumers against the C25 DTB |
| Storage / USB | MTK MSDC and MTU3 infrastructure | Validate controller instances, PHY, clocks and boot media |
| Display | MTK DRM/DSI infrastructure | Implement the exact C25 panel variant and bias rails; three panel drivers appear in the vendor build |
| Touch | Mainline SPI touchscreen framework | C25 firmware enables ILI9882N on SPI2; confirm the physical unit before writing the driver |
| Charger | C25 firmware enables SY6974 | No confirmed mainline SY6974 driver; do not bind the BQ25890 driver without checking the IC register compatibility |
| Wi-Fi / BT | Integrated MT6768 Connsys in vendor firmware | No equivalent mainline driver identified |
| GPU | Mali-G52 with Panfrost support | Validate power domains, OPPs, IOMMU and GPU clocks on the C25 |

## Build the reference kernel baseline

From this directory:

```sh
bash build.sh
```

Requirements: Git, Make, GCC cross compiler for AArch64 (default
`aarch64-linux-gnu-`), bc, bison, flex, OpenSSL development headers and
libelf development headers. Set `CROSS_COMPILE`, `LLVM=1`, `JOBS`,
`WORK_DIR` or `KERNEL_REF` to override defaults. The script resets and cleans
its dedicated `KERNEL_SRC` checkout before rebuilding; do not point
`KERNEL_SRC` at a working tree containing personal changes.

The script uses `mt6768_defconfig` and builds `Image.gz` plus all DTBs from
the reference tree. Its output is a **toolchain/build-system smoke test**:
it is not an RMX3191 boot image and must not be flashed to the phone.

## Patch order for RMX3191

Keep each change as a numbered patch in this directory. Do not create a
plausible-looking DTS by guessing addresses or copying another Realme model.

1. Import/rebase the reviewed MT6768 platform support onto the selected
   kernel base; record the exact source commit.
2. Add only the C25-specific SoC/board DTS changes that are verified against
   the firmware dump. Start with memory, chosen/stdout, interrupt controller,
   UART and a minimal safe boot path.
3. Validate clocks, pinctrl and PMIC/regulators against the actual register
   map and DTB.
4. Bring up eMMC and USB networking; capture serial output and `dmesg`.
5. Add the exact display/panel and touch variant after identifying the
   physical panel/controller.
6. Add charging, battery, GPU and other peripherals incrementally.

Every patch header must state its source, rationale, validation performed,
and anything that remains untested. Generic fixes should be proposed
upstream; device-specific nodes stay here.

## Hardware facts from the C25 firmware

- Display: 720x1600, 3-lane DSI, RGB888, video mode. Three LCM drivers are
  built in: NT36525B, ILI9882N and ILT7807S. Bias SM5109/OCP2130 at I2C0
  address 0x3e.
- Touch: ILI9882N enabled on SPI2 in the referenced build; IRQ GPIO 1,
  reset GPIO 23. DTBO also lists other possible controllers.
- Power: MT6358 PMIC; SY6974 charger; MT6370 for backlight/flash/DSV/LDO.
- Wi-Fi/BT: integrated MT6768 Connsys, not a separate MT76 device.
- Modem and camera use vendor MTK subsystems with no confirmed mainline
  driver for this device.

Do not mark any hardware as working until it has been boot-tested on an
actual RMX3191 and the result is recorded.
