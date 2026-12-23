# Kernel patches for the realme Pad RMP2103

No mainline kernel exists for the MT6768 / MT8786, so the first patches here
bring the SoC up at all. Patches go here, numbered, one fix each:

```
0001-arm64-mediatek-add-mt6768.dtsi.patch
0002-arm64-dts-mediatek-add-rmp2103-board.patch
```

The stock tree is Android 11, kernel 4.14.186. Realme's `ro.boot.hardware` says
`mt8786` and `ro.board.platform` says `mt6768`: same family, the mainline work
follows `mt6768`.

Rules from `docs/PORTING.md`:

- One change per boot, so a broken boot names one patch.
- A header in each patch says what it does and why.
- A driver that can crash the boot goes behind a module parameter, off by default.
- No vendor blobs in git.

Start from the stock device tree: pull `boot.img`, run `extract-dtb` and then
`dtc -I dtb -O dts`. Panel timings, GPIOs, regulators and I2C addresses are all
there. `config-additions` next to this file holds the kernel options the
tablet needs.

The board file now exists: `../mt6768-realme-rmp2103.dts` (draft, with TODO
markers for what the tablet has not told us yet). Read the stock tree next to it
at `backups/realme Pad RMP2103/dts/fabrica.dts`; `tools/dtb-a-dts.py` made that
text from the tablet's `dtbo.img`, without needing `dtc`.

Status 2026-12-14: `../mt6768-realme-rmp2103.dts` **compiles clean** against
`mt6768-mainline/linux` branch `cleanup` (54 KB DTB). The three errors found on
the first try were: no `&backlight` label, `dsi0_out` instead of `dsi_out`, and
missing `mmc0` pin groups in the SoC dtsi. To rebuild it, run `../compile-dts.sh`; it also checks the nine nodes that matter.

## Build of 2026-12-14: Image, DTB and boot image

The kernel builds with our board file, with the cross compiler already in WSL
(`aarch64-linux-gnu-gcc`) and plain `defconfig`:

```sh
# once: our dtb in the mediatek Makefile (append, never inside a continuation)
printf '\ndtb-$(CONFIG_ARCH_MEDIATEK) += mt6768-realme-rmp2103.dtb\n' \
    >> arch/arm64/boot/dts/mediatek/Makefile

make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- O=/tmp/build defconfig
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- O=/tmp/build -j16 Image \
    arch/arm64/boot/dts/mediatek/mt6768-realme-rmp2103.dtb
```

Results:

| Artefact | Size | Check |
|---|---|---|
| `arch/arm64/boot/Image` | 44.894.720 B | `file`: Linux kernel ARM64 boot executable, 4K pages |
| `mt6768-realme-rmp2103.dtb` | 54.149 B | model, panel `disabled`, eMMC `okay` |
| `boot-rmp2103.img` | 16.250.880 B | header v2, kernel gzip 15,5 MB, ramdisk gzip 700 KB, dtb 54.190 |

The boot image was packed with `tools/mkbootimg.py`, the stock ramdisk from the
factory `boot.img` and the stock cmdline. It fits: the `boot` partition is
32 MB. It has **not been flashed** and never booted.

Copy of the three files: `backups/realme Pad RMP2103/build-2026-12-14/`.

Known gap: the `defconfig` kernel is a generic arm64 build. Before any flash it
needs the MT6768 options checked in `config-additions` and a ramdisk that can
actually start (`mkinitfs`/postmarketOS), not the Android one.

## config-additions: the MT6768 options (2026-12-14)

`config-additions` holds the options the tablet needs on top of arm64
`defconfig`. **27 options**, after removing the 24 that plain `defconfig` already
builds in (`ARCH_MEDIATEK`, MT6768 clocks and pinctrl, MTK_PMIC_WRAP,
MTK_SCPSYS, MTK_IOMMU, MTK_SMI, 8250 + MT6577, I2C_MT65XX, MMC_MTK, ext4,
USB_MTU3, PHY_MTK_TPHY, MFD_MT6397, REGULATOR_MT6358, INPUT...). Every symbol
left was checked to exist in branch `cleanup` and to end as `=y`:

| Block | What it turns on |
|---|---|
| SoC base | clock MT6768, pinctrl, pwrap, scpsys, mmsys, cmdq, devapc, cpufreq, thermal |
| Console | 8250 + mt6577 UART, the only way to see a boot |
| I2C | mt65xx: touch, chargers, PD controller and amps all sit there |
| Display | DRM + DRM_MEDIATEK, panels HX83102 / HX83112B / NT36523, IOMMU, SMI, PWM backlight |
| GPU | DRM_PANFROST (Mali-G52 is Bifrost) |
| mt6358 | MFD_MT6397, regulators, RTC, fuel gauge, PMIC keys, audio codec |
| Touch | Goodix (GT9886) and Himax HX83112B |
| Storage | MMC + MMC_MTK, ext4 |
| USB | USB_MTU3 + PHY_MTK_TPHY |
| Log | PSTORE_RAM + PSTORE_CONSOLE + PSTORE_PMSG: keep the boot log in RAM |

How they are applied (a plain `cat >> .config` is not enough: symbols that
`defconfig` already set to `m` stay modules and pull their dependents down):

```sh
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- O=$HOME/build defconfig
for s in $(grep '^CONFIG' kernel/config-additions | sed 's/CONFIG_//; s/=.*//'); do
    ./scripts/config --file $HOME/build/.config --enable "$s"
done
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- O=$HOME/build olddefconfig
```

Two dependencies had to be added because of that: `CONFIG_MTK_MMSYS=y` (without
it `DRM_MEDIATEK` stays `m`) and `CONFIG_SOUND=y` (without it `SND`, `SND_SOC`
and `SND_SOC_MT6358` stay `m`).

Result of the final build (24 options):

| Artefact | Size |
|---|---|
| `Image` | 46.553.600 B |
| `mt6768-realme-rmp2103.dtb` | 54.149 B |
| boot image (kernel gzip 16.214.911 B + initramfs + dtb) | 17.291.264 B of 33.554.432 |

`0` errors and `0` warnings in the build log. Drivers found in `System.map`:
`panfrost_driver`, `mtk_dsi_driver`, `mtk_drm_driver`, `mt6358_gauge_driver`,
`goodix_ts_probe`, `hx83112b`, `mt6358_regulator`.

Copy: `backups/realme Pad RMP2103/build-2026-12-14-config/` (`Image`, `dtb`,
`boot-rmp2103-pmos.img` and the final `kernel.config`). Nothing flashed.
