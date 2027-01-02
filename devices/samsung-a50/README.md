# Samsung Galaxy A50 (`samsung-a50`)

> **Experimental, not a mainline port.** The A50 (Exynos 9610) has no
> mainline display, so this port runs on the downstream Samsung/Mint 4.14.194
> kernel and draws with its own shell backend instead of DRM/KMS. It is a base
> for others to build on. Read "How it differs" before you review or copy it.

SM-A505F: Exynos 9610 (4x Cortex-A73 + 4x Cortex-A53), Mali-G72 MP3, 6 GB
RAM (some units 4 GB), 1080×2340 Super AMOLED (EA8076, DSI command mode),
UFS storage. Maintainer: `ibralyam`.

## How it differs from the other ports

| | Other ports | This one |
|---|---|---|
| Kernel | mainline + postmarketOS | downstream Samsung 4.14.194 ("Mint"), no DRM |
| Display | Slint `linuxkms` on DRM/KMS | Slint software renderer into an ION dma-buf, shown through the Samsung DECON window flip (`S3CFB_WIN_CONFIG`) |
| Touch | libinput | single-finger evdev, read directly |
| Bootloader | lk2nd | s-boot -> stage0 -> EDK2 (UEFI) -> Linux, all inside `boot` |

`docs/PORTING.md` says downstream kernels cannot run the shell. That is true
for the stock backends. `shell-overlay/` adds a backend that does not need
DRM. It touches `shell/` at build time, so it is shared-system code in
disguise: if the owner prefers, it goes in as its own pull request, and this
folder keeps only the device files.

## What is verified

- **Boot chain**: s-boot -> stage0 -> EDK2 -> Linux 4.14.194 on the physical
  phone. Only the `boot` partition is written; TWRP stays in `recovery` as the
  way back. Source, docs and recovery steps: <https://github.com/ibralyam/A50-UEFI>.
- **Display and touch from Linux**: the panel is driven through ION + DECON
  (no DRM); touch is `/dev/input/event4`. The maintainer reports that the Cheip
  shell boots to its screen on his phone.
- **Shell build**: CI builds `cheip-shell` with `--features a50` natively on
  aarch64 (<https://github.com/ibralyam/cheipOS-a50>). The binary needs
  **glibc 2.39 or newer** (Ubuntu 24.04+, Debian 13+) and GStreamer 1.0,
  GLib, fontconfig, xkbcommon, libunwind, libdw.

## Not done

Everything in `missing` in `device.json`. In particular: GPU (software render
only, so video and the browser will be slow), multi-touch, rotation, audio,
modem, camera, sensors, suspend. Wi-Fi (Samsung SLSI `mx140`) works in the
Ubuntu rootfs but is not wired into the shell. No release of Cheip OS has been
run on this phone yet, so there is no `tested` version.

## Install

**There is no installer flow yet.** A phone that boots this needs:

1. The boot chain, flashed with the TWRP zip built by
   [A50-UEFI](https://github.com/ibralyam/A50-UEFI) (it backs up `boot` to
   `/sdcard/A50-UEFI/`, verifies by SHA-256, and rolls back on mismatch). Copy
   the zip with `adb push` to `/sdcard/`, not over MTP.
2. A rootfs image (Ubuntu 24.04 arm64 with `cheip-shell` and its libraries) as
   `a50/rootfs.img` on `userdata`. Building that image is not automated yet.

Back up `boot` and keep the stock SM-A505F firmware on a PC for Odin before the
first flash. Never write any other partition (`efs`, `sec_efs`, `keystorage`
hold the IMEI and keys).

**Back to Android:** hold Power + Vol Down to force a reboot, enter TWRP, and
restore the saved `boot` backup.

## What's here

- [`device.json`](device.json): status and what works.
- [`shell-overlay/`](shell-overlay): `a50_backend.rs` (display + touch),
  `a50_patch.py` (torch and vibration fallbacks for Samsung nodes) and
  `apply.sh`, which adds the `a50` cargo feature to a checkout of `cheip-os`
  without changing anything else.

There is no kernel patch set here: the kernel is the unmodified Mint 4.14.194
tree plus a config fragment, built in
<https://github.com/ibralyam/android_kernel_samsung_exynos9610_mint>
(branch `a50-linux`).

## Path to a proper port

Mainline Exynos 9610 needs clock, pinctrl, device tree, a DECON/DSI display
driver and the UFS driver. Until that exists the A50 stays on this route. The
Exynos 9810 port (`samsung-starlte`) hits the same wall.
