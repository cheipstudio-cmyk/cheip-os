# Lenovo Tab M10 HD (`lenovo-tbx505f`)

SDM429 (Snapdragon 429) tablet: 2 GB RAM, Adreno 505, 800×1280 IPS, Wi-Fi only.
The LTE sibling **TB-X505X** shares the board, so both use the mainline device
tree `qcom/sdm429-lenovo-tbx505x`.

## Status

`port`, **boots Cheip OS on hardware**. Tested on a Lenovo Tab M10 HD TB-X505F
with the December Cheip OS 0.6.48 build: the tablet reaches the Cheip OS setup
assistant and shell, the touchscreen works, Wi-Fi connects to a WLAN network,
and the 800×1280 panel shows the UI on the framebuffer lk2nd hands over
(`simpledrm`). `device.json` lists `display`, `touch` and `wifi` in `works`.

Everything else is unproven or known not to work on this port yet: Adreno 505
GPU rendering, brightness control (no mainline driver for the BOE ICNL9706 panel
yet), battery gauge accuracy, Bluetooth, USB networking, audio, charging,
suspend and camera. See [Known issues](#known-issues).

Background on the base board support comes from the generic
[qcom-msm89x7](https://wiki.nura.eco/wiki/Qualcomm_MSM89x7_(qcom-msm89x7))
postmarketOS port (Nura pmaports), which reports USB networking, eMMC, microSD,
touch, Wi-Fi and Bluetooth working under postmarketOS.

## How it boots

`fastboot flash dtbo dtbo-lenovo-tbx505x.img`
([dtbo-lk2nd releases](https://github.com/barni2000/dtbo-lk2nd/releases/)) puts
the dtbo shim in `dtbo`. lk2nd is a **hard dependency**: it selects the panel
and provides the display device tree, so without it the tablet boots to a black
screen.

Fastboot is **Volume Down + Power**; recovery is Volume Up + Power.

## Install

Requires an unlocked bootloader, a USB data cable and fastboot on a computer.
Artifacts come from the *Port images* CI build for this folder (`boot.img`,
`lenovo-tbx505f.img.xz` and `vbmeta.img`).

1. Flash the lk2nd DTBO overlay once: `fastboot flash dtbo dtbo-lenovo-tbx505x.img`
   (from the [dtbo-lk2nd releases](https://github.com/barni2000/dtbo-lk2nd/releases/)).
2. Disable AVB verification so an unsigned boot image is accepted:
   `fastboot --disable-verity --disable-verification flash vbmeta vbmeta.img`
   (with the stock `vbmeta.img`).
3. Flash the kernel boot image: `fastboot flash boot boot.img`.
4. Flash the rootfs to `userdata`: decompress `lenovo-tbx505f.img.xz` and run
   `fastboot flash userdata lenovo-tbx505f.img` (or use the web installer's
   chunked download; userdata writes larger than ~500 MB may need chunking by
   hand on some fastboot hosts).
5. Reboot with `fastboot reboot`. The first boot takes longer while the system
   extends onto userdata. Cheip OS answers over USB networking at `172.16.42.1`
   with its log at `http://172.16.42.1/log.txt` (USB networking not yet
   verified on this tablet — Wi-Fi works).

To revert to Android, flash the stock `boot.img` and `dtbo.img` from Lenovo's
stock package and wipe userdata (`fastboot -w`).

## Screen scale

The panel is 800×1280 and `cheip-session` defaults to scaling every screen to
360 points across (`800/360 = 2.2222`), which draws the phone interface 2.2× too
big; the shell classifies a screen as a tablet only from 600 logical points on
its shorter side (`shell/src/controller.rs`).

`device-lenovo-tbx505f/shell.env` sets `SLINT_SCALE_FACTOR=1.3333` (800/1.3333 =
600 points across), and the device package installs it as
`/var/lib/cheip/shell.env`, which `cheip-session` sources after computing its
default. Without that file an image shows the phone UI at 2.2× — this was seen
on the first hardware boot before `shell.env` was in the image.

## GPU (Adreno 505)

`pmaports/linux-postmarketos-qcom-msm89x7/0001-arm64-dts-qcom-sdm429-lenovo-tbx505x-enable-the-gpu.patch`
turns the GPU node on. `msm8937.dtsi` leaves `gpu@1c00000` disabled and the board
file never enables it, so the Adreno never probed and nothing bound. Nothing
else has to change: `sdm439.dtsi` already redefines `adreno_smmu` at `1c48000`
(user context only — `sdm429.dtsi` drops the secure one), the clocks and the
OXILI GDSC come from the GCC, and `a530_pm4.fw`/`a530_pfp.fw` are in the image
(`firmware-qcom-adreno-a530`). a505 has no zap shader, so on first use the
driver switches itself out of secure mode with `SECVID_TRUST_CNTL`.

`device-lenovo-tbx505f/cheip-gpu-tbx505f` loads the driver 15 s after the shell
started, once per boot:

```
modprobe msm separate_gpu_kms=1
```

`separate_gpu_kms` gives the GPU a DRM device of its own: `/dev/dri/renderD128`
and a card node with no connectors. Without it `adreno_probe` registers itself
as a component and waits for an MDSS master that never comes — MDSS and both
DSI controllers stay disabled, so the panel keeps running on the framebuffer
lk2nd hands over and a GPU failure cannot black out the screen. `msm` is not in
`modules-initfs` for the same reason: the option only counts while the module is
loading. What the attempt found is in `/var/log/cheip-gpu.txt`; a marker at
`/var/lib/cheip/gpu-trying` skips the GPU on the next boot if an attempt ever
hangs the tablet.

`device-lenovo-tbx505f/shell.env` sets `FD_MESA_DEBUG=inorder` (Adreno a5xx draws
glyphs out of order without it) and selects `linuxkms-femtovg-swpresent` only
when all of these hold: `/dev/dri/renderD128` exists, `/var/lib/cheip/gpu-ui-off`
does not exist, fewer than two GPU shell starts failed within two minutes, and
the installed shell binary contains the FemtoVG readback renderer. Otherwise it
selects `linuxkms-software` — so stock Cheip shell builds run on the CPU
renderer without failing to start.

The `linuxkms-femtovg-swpresent` renderer itself lives in the vendored
`i-slint-backend-linuxkms` under `shell/vendor/`, so per `CONTRIBUTING.md` it is
submitted in a **separate shared-system pull request** ([cheip-os#657](https://github.com/cheipstudio-cmyk/cheip-os/pull/657))
(`renderer/femtovg_swpresent.rs` draws with FemtoVG/OpenGL ES on a linear gbm
surface on `renderD128`, `glFinish`s, then copies the pixels into the simpledrm
front buffer). Neither the GPU path nor that renderer has been run on hardware
yet; the hardware boot so far used the CPU renderer.

## What is here

- `device.json`, `install.json` — metadata and the installer's steps.
- `device-lenovo-tbx505f/` — the device package: `deviceinfo` (board DTB,
  `append_dtb`, boot image to `boot`, rootfs to `userdata`, extlinux on the
  ext2 boot partition), `kernel-cmdline.conf`, `modules-initfs`, `shell.env`,
  the `cheip-gpu-tbx505f` bring-up script, its OpenRC service and a
  post-install hook that enables the service.
- `pmaports/` — `linux-postmarketos-qcom-msm89x7` 7.1.3-r1 with its kernel
  config and the GPU-node patch next to it (kernel changes live in the vendored
  package rather than an empty `kernel/` folder), plus `soc-qcom-msm89x7` and
  `firmware-qcom-msm89x7`, vendored from the
  [Nura pmaports fork](https://gitlab.nura.eco/nura/pmaports) so the build does
  not need that fork. No vendor binaries.
- `build/prepare-aports.sh` — copies the device package and the three `pmaports/`
  packages into the aports tree.
- `build.sh` — runs it, prefetches the pinned kernel tarball from the URL the
  APKBUILD declares and builds the kernel and device packages. The *Port images*
  workflow calls it, so no local Linux machine is needed to build this port.

## Boot path and lk2nd notes

- `linux-postmarketos-qcom-msm89x7` installs the board DTB separately in
  `/boot/dtbs/qcom/` and has no `CONFIG_BUILD_ARM64_APPENDED_DTB_IMAGE`.
  `deviceinfo_append_dtb="true"` plus `deviceinfo_generate_bootimg="true"`
  produces a boot.img that carries the DTB; `deviceinfo_generate_extlinux_config`
  also writes `/extlinux/extlinux.conf` with `lk2nd,dtb-files` pointing at
  `sdm429-lenovo-tbx505x`.
- On the booted hardware configuration (lk2nd 23.1 image in `boot`, `pmOS_boot`
  as ext2 partition 1 inside userdata's MBR), lk2nd loaded `/vmlinuz`,
  `/sdm429-lenovo-tbx505x.dtb` and `/initramfs` via `/extlinux/extlinux.conf`
  from `pmOS_boot` and booted Cheip OS. Still unconfirmed on hardware: how lk2nd
  chooses between boot.img and extlinux when both are present, and the RNDIS
  function name in the cmdline that lk2nd assembles.
- The `deviceinfo_flash_offset_*` values are **ignored by the bootloader**:
  `project/msm8952.mk` sets `ABOOT_IGNORE_BOOT_HEADER_ADDRS=1`, and lk2nd then
  forces kernel, tags and ramdisk to fixed DDR offsets. They are kept for
  boot-deploy and boot.img tooling only.
- The stock dtbo partition carried an lk2nd minimal DTBO table (`0xD7B7AB1E`
  magic); `lk2nd:version: 23.1` and `lk2nd:panel:qcom,mdss_dsi_boe_icnl9706_800p_video`
  confirmed the panel name reported by lk2nd.

## Known issues

- **Multi-boot to reach the UI**: cold start sometimes takes up to three
  attempts — first boot shows nothing on the panel after the boot logo, second
  boot resets, third boot reaches the Cheip OS setup assistant. Cause not yet
  isolated (suspects: display/CPU renderer handoff or bootcheck/watchdog).
- **Battery percentage wrong**: the charge level reported in the UI does not
  match the real battery level yet (fuel gauge mapping unverified).
- **GPU path unproven on hardware**: the Adreno 505 kernel patch, `cheip-gpu`
  service and `shell.env` GPU selection are included, but GPU acceleration and
  the FemtoVG readback backend still need a run on the tablet.
- **OTA updates**: system (Cheip shell/app) packages are delivered by upstream's
  signed OTA repository once this port is merged into releases. Kernel and
  `device-lenovo-tbx505f` updates are not in upstream's OTA repository today
  (it carries `cheip-shell`, `postmarketos-ui-cheip` and `cheip-device-*`), so
  they ship in new port images until a `cheip-device-lenovo-tbx505f` package is
  split out. A December 0.6.48 rootfs on the tablet currently refuses the
  0.6.51 OTA update; the cause is still being diagnosed on the device.

## Bring-up order from here

GPU verification on hardware (and merging the linked Slint backend PR) →
`cheip-device-lenovo-tbx505f` OTA package → BOE ICNL9706 panel driver and
backlight → battery gauge calibration → audio → Bluetooth → camera.
