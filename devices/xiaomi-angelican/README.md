# Xiaomi Redmi 9C NFC (`xiaomi-angelican`)

Port of Cheip OS to the Xiaomi Redmi 9C NFC, model M2006C3MNG. Android
reports the device as `angelican`; the folder name is
`xiaomi-angelican` to match the postmarketOS name. The phone has a
MediaTek Helio G35 (MT6765G) with eight Cortex-A53 cores, a PowerVR GE8320
GPU, 2 to 4 GB of RAM and a 720x1600 IPS LCD. The display and touch part is
a Chipone ICNL9911C. The CPU is 64-bit, so the port is `aarch64`.

**Cheip OS boots on the phone.** Since v35 the Cheip OS image built with
pmbootstrap reaches the Cheip UI menu on the mainline 7.4 kernel; since
v36 the stock touch firmware is embedded in the kernel so the touchscreen
works from the initramfs at cold boot, and Wi-Fi and Bluetooth work. Since
v37 the postmarketOS zram service is no longer enabled, because
`cheip-shell` sets up zram itself.
Since v38 the Slint shell renders on the PowerVR GE8320 GPU through Mesa's
PowerVR drivers (`renderer GPU`). v38 used FemtoVG on OpenGL through Zink;
v39 used FemtoVG on wgpu over the PowerVR Vulkan driver, with the GPU kept
at 680 MHz. A v40 frame-stage measurement showed about 2.7 fps. Since the
GPU performance update (test on the phone after v39, no new image) the
shell uses FemtoVG on OpenGL through the native Gallium `powervr` driver
(`SLINT_BACKEND=linuxkms-femtovg`, `GALLIUM_DRIVER=powervr`) with
`mesa-pvr-ge8320` 27.0.0_git135-r1 from the public `ge8320-performance`
branch; the startup burst measured 12.9 fps with average render 94 ms.
With low-resolution FemtoVG rendering on the phone test shell
(`CHEIP_FEMTOVG_SCALE=0.6`, 432x960 pixel grid upscaled to 720x1600 with
the default `bilinear` filter) the startup burst measured 31.7 fps and
home-screen swipes 48.3-54.5 fps across runs; `0.5` gave 39.5 fps startup
and 45.9-54.6 fps swipes, and the `bicubic` and `sharpen` filters cost 7-14
ms per frame (swipes 27.7-38.9 fps).
Wi-Fi and Bluetooth work on the phone: with the v43 image `wlan0`
joins the saved `Vic-Net-6` network by itself after a reboot (ping
5-9 ms, about 1.5 MiB/s downloads at 12 Mbps; it is a shared 2.4 GHz
channel) and `hci0` scans 6-8 Bluetooth devices once Bluetooth is turned
on (BlueZ `AutoEnable` is false, so the adapter starts powered off).
The v43 image (flashed 2027-01-01) now contains this setup:
`cheip-shell` 0.6.49-r1, `cheip-device-xiaomi-angelican` 0.1-r9 and
`mesa-pvr-ge8320` 27.0.0_git135-r1; after boot the shell logs the 432x960
grid upscaled to 720x1600 with bilinear, the FemtoVG OpenGL renderer on
the GPU, and the GPU governor at 680 MHz.
The port selects the `device` cargo feature through `shell-features`.
`device.json` lists `display`, `touch`, `usb`, `wifi`, `bluetooth` and
`gpu` in `works`; 15 subsystems remain in `missing` and there is no `tested`
release yet (`status` is `port`).

## Where the port stands

- **On-grid low-resolution FemtoVG and upscale filter (2027-01-01, test on the phone, then v43 image)**:
  The shared backend (PR #598, commit `0ce3299a`) now lays out and
  rasterizes the screen on the smaller pixel grid: a vendored, patched
  `i-slint-renderer-femtovg` 1.19.1 accepts `set_lowres_scale(factor)`
  and the linuxkms FemtoVG backend passes `CHEIP_FEMTOVG_SCALE` to it;
  offscreen snapshots keep full resolution. `femtovg_lowres.rs` upscales
  the grid to 720x1600 in `swap_buffers` with a selectable GLES2 filter:
  `CHEIP_FEMTOVG_FILTER=bilinear` (default), `bicubic` (Catmull-Rom) or
  `sharpen` (bilinear plus a contrast-adaptive sharpen,
  `CHEIP_FEMTOVG_SHARP`, default 0.35). Test shell on the phone (sha256
  `9f4548fa0ecc2071ade105da1cc3e0735486201b76d2c8f4346ff71ca4d21492`,
  69 199 440 B): with `0.6` (432x960) bilinear the startup burst was
  64 frames in 2018 ms (31.7 fps, render 36.2 ms, max 353.9 ms) and
  home-screen swipes 97 frames in 2006 ms (48.3 fps, render 19.3 ms),
  with other runs at 53.0-54.5 fps; bicubic gave 35.2-38.9 fps swipes
  (render 23.8-26.7 ms) and sharpen 0.35 gave 27.7 fps (render 34.0 ms).
  With `0.5` (360x800) bilinear the startup burst was 39.5 fps and
  swipes were 45.9-54.6 fps (render 17.1-17.4 ms); `0.55` gave 36.0 fps
  startup and 51.9 fps swipes. A swipe profile with `0.6` bilinear shows
  the GPU busy about 98 % of the time (fragment 4816.5 ms, geometry
  1621.4 ms in 6.58 s; main thread CPU 920 ms), and the CPU governor
  `performance` against `schedutil` made no difference. Bilinear is the
  default because the extra filter taps cost more than the sharpness
  they add on this panel. The device package source is 0.1-r9 with
  `CHEIP_FEMTOVG_SCALE=0.6` and `CHEIP_FEMTOVG_FILTER=bilinear`.
  v43 image built and flashed on 2027-01-01 with `cheip-shell` 0.6.49-r1
  (sha256
  `3c98483d004b7f6f729cc3cac3661c1c8a1c60bf379521512d90317a5a915800`),
  `cheip-device-xiaomi-angelican` 0.1-r9 and `mesa-pvr-ge8320`
  27.0.0_git135-r1: `boot-cheip.img` 67 108 864 B, sha256
  `870ea07d823b1294f431f94fbfcfaf1e23a7747fe3379508f906937123893cf6`;
  `xiaomi-angelican.img` 2 022 703 104 B, sha256
  `675fda0092d56a73c6051a305498055a723b8d1ae70fa06217b44f10e5ee448e`.
  After boot the shell logs "femtovg lowres: rendering 432x960, upscaling
  to 720x1600 (bilinear)", "Using FemtoVG OpenGL renderer" and "backend
  linuxkms-femtovg, renderer GPU"; GPU governor is `performance` at
  680 MHz. v39 is no longer the last flashed image.
- **Low-resolution FemtoVG rendering (2027-01-01, test on the phone, no new image)**:
  The test shell on the phone adds an optional path in the shared linuxkms
  FemtoVG backend (`CHEIP_FEMTOVG_SCALE`, default disabled): FemtoVG
  draws into an offscreen framebuffer at that fraction of the display and
  `swap_buffers` upscales it to the scanout buffer. Window size, logical
  360x800 layout and touch mapping are unchanged. With the device setting
  `0.6` (432x960) the startup burst was 63 frames in 2018 ms (31.2 fps,
  render 36.8 ms average, max 356.3 ms, present 0.3 ms) and home-screen
  swipes were 106 frames in 2001 ms (53.0 fps, render 17.5 ms average,
  max 41.4 ms) and 106 frames in 2006 ms (52.8 fps, render 17.7 ms
  average). Other scales tested: `0.5` (360x800) gave 39.0 fps startup
  (render 29.4 ms) and 52.5-54.5 fps swipes (render 16.1-16.3 ms); `0.65`
  (468x1040) gave 27.5 fps startup and 41.8-49.0 fps home swipes; `0.75`
  (540x1200) gave 22.1 fps startup and 34.3-38.1 fps home swipes (render
  24.4-27.5 ms). `0.6` keeps the swipe rate of `0.5` with a sharper image.
  Lock-screen and home-screen screenshots taken with the Power+Volume
  Down key combo are correct at 720x1600, swipe-up unlock works, and the
  log has no powervr errors; screenshots use the full-resolution snapshot
  path, so they check layout, orientation and touch mapping, not the
  sharpness of the upscaled scanout. The shared backend change is in PR
  #598; the device package source is now 0.1-r8 with
  `CHEIP_FEMTOVG_SCALE=0.6`. No new image has been built or flashed.
- **GPU performance update (2027-01-01, test on the phone, no new image)**:
  `mesa-pvr-ge8320` 27.0.0_git135-r1 (7 852 554 B, sha256
  `45bc34415a1cb4adee9f0fa82a6af62a7b84450b999f95268a0b6b5badb5261fff4ea34331936a43b455d71569e6eb482d7c24c0bd49c54d0300168cf63c8fe2`)
  was built from the public branch `ge8320-performance` (commit
  `4461946b58a9eb1bad604b4ad364848d5ba7d57f`) with the native Gallium
  `powervr` driver and installed over the v39 image. `shell.env` sets
  `SLINT_BACKEND=linuxkms-femtovg` and `GALLIUM_DRIVER=powervr`; the
  standard `cheip-shell` 0.6.46-r4 loads the Gallium driver (no
  `libvulkan_powervr`), logs "Using FemtoVG OpenGL renderer", and frame
  stats show 26 frames in 2018 ms (12.9 fps) in the startup burst with
  average render 94.4 ms (max 452.2 ms) and present 0.8 ms, then 7 frames
  in 2592 ms (2.7 fps) with render 89.1 ms in the next window (the
  interval is idle/event-driven redraw). Idle single frames render in
  5-18 ms; dmesg has no powervr faults. The device package source is
  0.1-r7 with this `shell.env`; a new image has not been built or flashed
  yet, so the last flashed image is still v39.
- **v39 Cheip OS image (2027-01-01, last flashed image)**: built with pmbootstrap and
  flashed with fastboot (`boot` and `userdata`); kernel unchanged
  (`7.4.0-rc7-mt6765 #1-postmarketOS`). The shell renders with FemtoVG on
  wgpu over the Mesa PowerVR Vulkan driver and presents dma-bufs on a DRM
  plane (`SLINT_BACKEND=linuxkms-femtovg-wgpu`); the OpenGL/Zink path can
  be selected with `SLINT_BACKEND=linuxkms-femtovg`. The shell is built
  with the shared `device-wgpu` cargo feature, selected for this port by
  `shell-features`; the renderer and frame stats live in the shared shell,
  not in this device folder. `pkg/angelican-cpu-governor.initd`
  also sets the GPU devfreq governor to `performance` (680 MHz;
  `simple_ondemand` dropped to 400 MHz). `pkg/cheip-device-xiaomi-angelican`
  is 0.1-r6, `cheip-shell` is 0.6.46-r3 (75 414 384 B), and `pkg/shell.env`
  sets `CHEIP_FRAME_STATS=1`. The boot image `boot-cheip.img` is
  67 108 864 B, sha256
  `97c0b7078e220359757ab1b2d7fe75d108d343e6db936f2e539369530b61cb90`;
  the root filesystem `xiaomi-angelican.img` is 2 040 528 896 B, sha256
  `7ff3ab05cc3f67c6ba8604d914668f5a15d80ba361ff7607444b42d33a27abe3`.
  Rootfs chroot verified: `cheip-device-xiaomi-angelican-0.1-r6`,
  `cheip-shell-0.6.46-r3`, `mesa-pvr-ge8320-27.0.0_git135-r0`. The kernel,
  `vmlinuz`, initramfs and DTB are unchanged since v37.
- **v38 Cheip OS image (2026-12-31, history)**: built with pmbootstrap and
  flashed with fastboot (`boot` and `userdata`); kernel unchanged
  (`7.4.0-rc7-mt6765 #1-postmarketOS`). Adds GPU userspace:
  `mesa-pvr-ge8320` 27.0.0_git135-r0 (7 138 174 B, sha256
  `adcd40e0fb5967d5b4d250ffd30339baa62fbfc51b5358739229bdca503c64c5`,
  Mesa PowerVR Vulkan driver + Zink, replaces and provides `mesa*`),
  `libdisplay-info` 0.4.0 and the new runtime deps; `pkg/shell.env` uses
  `SLINT_BACKEND=linuxkms-femtovg`, `CHEIP_RENDERER=gpu`,
  `SLINT_SCALE_FACTOR=2.0`, `PVR_I_WANT_A_BROKEN_VULKAN_DRIVER=1` and
  `GALLIUM_DRIVER=zink`, without `MESA_LOADER_DRIVER_OVERRIDE` (it makes
  Mesa use the kopper screen type and GBM front buffers stay empty).
  `pkg/cheip-device-xiaomi-angelican` 0.1-r4 adds `mesa-pvr-ge8320` to
  `depends`. The boot image `boot-cheip.img` is 67 108 864 B, sha256
  `ae35cd165108f0a9759a8a63cbf7b0ec740231562fc4c59619f61b5d662f1e89`;
  the root filesystem `xiaomi-angelican.img` is 1 993 342 976 B, sha256
  `8f11b8cda134b184e781a3b20215d82073d32e47f55c7ee41071f6c8cc618851`.
  Rootfs chroot verified: `mesa-pvr-ge8320-27.0.0_git135-r0`,
  `libdisplay-info-0.4.0-r0`, no `mesa-26.3.3`. The kernel, `vmlinuz`,
  initramfs and DTB are unchanged since v37.
- **v37 Cheip OS image (2026-12-31, history)**: built with pmbootstrap
  (`pmbootstrap install --password cheip --add cheip-device-xiaomi-angelican`,
  kernel `7.4.0-rc7-mt6765 #1-postmarketOS`, built 13:04:09 UTC) and
  flashed with fastboot (`boot` and `userdata`). The only change since
  v36 is in `pkg/cheip-device-xiaomi-angelican` 0.1-r3: the post-install
  and post-upgrade scripts remove `postmarketos-zram-swap` from the
  default runlevel. Its `zramstart` asks for `zstd`, which the built-in
  zram does not offer (`lzo-rle` and `lzo` only), so the service ended
  `stopped`; `cheip-shell` sets up `/dev/zram0` itself. The kernel config
  is unchanged. The boot image `boot-cheip.img` is 67 108 864 B, sha256
  `967f8fbab9f22d8564c05a343bde4eff0215df0600cfb489e03a229b7cb74f56`; the
  root filesystem `xiaomi-angelican.img` is 2 014 314 496 B, sha256
  `84b286b3e0f7449fee669aa3b61ed3e3b087f8f2cbbfb1690065c5e353ede402`;
  `vmlinuz` is 11 563 768 B, sha256
  `1872673862ff8194d1a60d812bb3dde84debe97e8dab76ca1610c3be66cd0112`
  (kernel package `linux-xiaomi-angelican-mainline-7.4.0-r0.apk`,
  13 430 668 B, sha256
  `4f20b1e04b56eb00e4c3a4db9ced1fdbad07ad20484268a9f03edb1ca3a9c5df`);
  the initramfs is 9 494 830 B, sha256
  `c97812202c3b13e68ef58068041495b4a2aa2938bb68e306f5df3b6996f64f33`
  (same as v36); the DTB is 64 452 B, sha256
  `9c5b2cf9c972a69dd64829950a450fa1511869278e7347a5d8f5a71cb45819fb`.
  The kernel config is 214 738 B, sha256
  `78d872525cdfe51b0916b95da61c5692f9ce10515f2bc50b6a75c9ab17eaee7b`
  (`angelican_defconfig` and its alias are identical).
- **v36 Cheip OS image (2026-12-31, history)**: built with pmbootstrap
  (`pmbootstrap install --password cheip --add cheip-device-xiaomi-angelican`,
  kernel `7.4.0-rc7-mt6765 #1-postmarketOS`, built 12:31:37 UTC) and
  flashed with fastboot (`boot` and `userdata`). Changes: the stock touch
  firmware `chipone_firmware.bin` is embedded in the kernel through
  `CONFIG_EXTRA_FIRMWARE`; `CONFIG_ZSMALLOC=y` and `CONFIG_ZRAM=y` are
  built in; `modemmanager` and `polkit` are no longer in the OpenRC
  default runlevel (both are D-Bus activated on demand);
  `angelican-cpu-governor` is in `default` instead of `boot`; and
  `pkg/cheip-device-xiaomi-angelican` 0.1-r2 adds a `.post-upgrade`
  script so the runlevel changes also apply on package upgrades
  (apk-tools 3 does not run `.post-install` on an upgrade). The boot image
  `boot-cheip.img` is 67 108 864 B, sha256
  `91abe0d6abab638ce2b9b8dfc3f8ddbae8eb12ac806f84c2ffbd021f2080973f`;
  the root filesystem `xiaomi-angelican.img` is 2 014 314 496 B, sha256
  `0a3b2e8535d87517a6e14bf488b981d1ca33daa9fdf234ae7e8836c5e66c0604`;
  `vmlinuz` is 11 563 768 B, sha256
  `3a74bb640f74c50d57b57ed6e31ce5d7ef8e7bb22bf440ed952d214d3184733c`
  (kernel package `linux-xiaomi-angelican-mainline-7.4.0-r0.apk`,
  13 430 685 B, sha256
  `81335cca6fe004d687cb0edde60bdf726d67a27367b607bc953936b2865fb2ce`);
  the initramfs is 9 494 830 B, sha256
  `c97812202c3b13e68ef58068041495b4a2aa2938bb68e306f5df3b6996f64f33`;
  the DTB is 64 452 B, sha256
  `9c5b2cf9c972a69dd64829950a450fa1511869278e7347a5d8f5a71cb45819fb`.
  The kernel config is 214 738 B, sha256
  `78d872525cdfe51b0916b95da61c5692f9ce10515f2bc50b6a75c9ab17eaee7b`
  (`angelican_defconfig` and its alias are identical).
- **v35 Cheip OS image (2026-12-31, history)**: built with
  `pmbootstrap install --password cheip --add cheip-device-xiaomi-angelican`
  (UI `cheip`, device `xiaomi-angelican`). The root filesystem
  `xiaomi-angelican.img` is 2 014 314 496 B, sha256
  `f2119f897db0bf90f52e2b3359dde0e809706c2edf479e153bce588ac5f7d035`
  (GPT: 487 MiB boot FAT/ext2 partition with vmlinuz, initramfs and dtbs,
  and a 1.4 GiB Linux root partition with 552 packages, including
  `cheip-device-xiaomi-angelican`, `cheip-shell`,
  `postmarketos-ui-cheip`, `device-xiaomi-angelican` and
  `linux-xiaomi-angelican-mainline`). The kernel `vmlinuz` is
  11 501 583 B, sha256
  `1f8d9e2e26d7822c82c654dbb1525de0f72d71c38b0cc84b9e0151e486a78ebc`;
  the untouched pmOS initramfs is 9 494 708 B, sha256
  `661d0c42fc94f8269767e6e7917c14b1432a7f48dfebe506f8cca5d1001e8f79`.
  Both were flashed with fastboot: `boot` and `userdata`. Android was
  replaced; the stock MIUI fastboot ROM is the way back.
- **Boot image recipe**: the raw pmbootstrap `boot.img` does not boot on
  this LK. The working image is repacked from `boot-mainline-v34.img`
  with magiskboot: unpack with `unpack -n -h`, replace
  `ramdisk.cpio` with the untouched pmOS initramfs, set the header
  cmdline to `quiet splash plymouth.ignore-serial-consoles
  plymouth.prefer-fbcon bootopt=64S3,32N2,64N2 buildvariant=user
  pmos_boot_uuid=8caca4c2-d0bc-42ba-981c-0e72c2e52bcd
  pmos_root_uuid=e0cc0d31-70bf-4a0f-b6bf-36a4361aadca
  pmos_rootfsopts=defaults watchdog.handle_boot_enabled=1` and repack.
  The resulting `boot.img` is 67 108 864 B, sha256
  `7042bc4ace2ae02be8261fe98373e54e5aafc2b68b9402f50cfadb672420b19e`
  (kernel, DTB, AVB footer and header from v34, ramdisk and cmdline as
  above). `build.sh` builds this image in step 6 of the image export:
  with `STOCK_BOOT` set to the stock `boot.img` from the MIUI fastboot
  ROM it copies the AVB tail and `os_version` from the stock boot image,
  appends `watchdog.handle_boot_enabled=1` to the cmdline and pads to
  64 MiB. `$OUT/boot-cheip.img` is byte-identical to
  `boot-cheip-normal2.img` for the v35 export.
- **UI, display, touch, USB, Wi-Fi and Bluetooth in Cheip OS**:
  `cheip-shell` starts on `card2-DSI-1` (Chipone ICNL9911C panel,
  720x1600) and the Cheip UI menu is visible on the screen. The touch
  device is `chipone-tddi` (the earlier `cheip-tddi` spelling in this
  README was wrong) and is registered as `/dev/input/event2`; since v36
  the stock touch firmware is loaded from the kernel at cold boot and tap
  and swipe work in the UI. Wi-Fi and Bluetooth were tested on the phone
  and work. USB is a composite gadget (`1d6b:0104`, ACM serial + NCM);
  the host gets 172.16.42.16/24 from the phone's DHCP server and SSH
  works as `cheip` at 172.16.42.1.
- **Touch firmware**: the stock `chipone-tddi` driver requests
  `chipone_firmware.bin`. The vendor file `chipone-tddi-truly.bin`
  (62 012 B, sha256
  `d0452b9b15dce423dc7b557d396d68848b7726ce9ecd802f13deb057f94ec86c`,
  sha512
  `9932caa19defb288b1d19d3bc03d9b2d3bc0b8e185f1abe59d4a369ebb7ea12c8a95f39de01fdcdf4d517505f2f7c7fc63dcdea8b6ca970c5f4e0d23e7cc7df1`)
  is proprietary and not in this repository: `build.sh` verifies its
  SHA-512 and copies it next to `mainline/APKBUILD` as
  `chipone_firmware.bin`; `mainline/APKBUILD` verifies it again and
  copies it to `firmware/` so that
  `CONFIG_EXTRA_FIRMWARE="powervr/rogue_22.87.104.18_v1.fw chipone_firmware.bin"`
  embeds it in `vmlinuz`. At cold boot the initramfs probe finds the
  firmware in the kernel: dmesg shows `Update firmware to sram ver: 0231
  size: 62012` at 5.602 s and `Start device successfully` at 5.849 s,
  before the root filesystem is mounted (6.787 s in the v36 boot, 6.653 s
  in v37). The
  earlier `angelican-touch-rebind` service and the rootfs copy of the
  firmware are no longer used; the post-install and post-upgrade scripts
  remove the old service from the default runlevel.
- **Renderer**: `pkg/shell.env` sets `SLINT_BACKEND=linuxkms-femtovg`,
  `CHEIP_RENDERER=gpu`, `SLINT_SCALE_FACTOR=2.0`,
  `PVR_I_WANT_A_BROKEN_VULKAN_DRIVER=1`, `GALLIUM_DRIVER=powervr`,
  `CHEIP_FEMTOVG_SCALE=0.6`, `CHEIP_FEMTOVG_FILTER=bilinear` and
  `CHEIP_FRAME_STATS=1`. Slint's FemtoVG renderer uses OpenGL through the
  native Gallium `powervr` driver in `mesa-pvr-ge8320` (the v39 image
  used 27.0.0_git135-r0 with Zink/wgpu; the performance update and the
  shared recipe use public branch `ge8320-performance`, commit
  `4461946b`, as 27.0.0_git135-r1). `CHEIP_FEMTOVG_SCALE=0.6` makes
  FemtoVG lay out and rasterize the scene on a 432x960 pixel grid and
  `swap_buffers` upscales it to 720x1600, with a bilinear filter by
  default (bicubic and sharpen are optional and slower); window size,
  logical 360x800 layout and touch input are unchanged (shared backend
  change in PR #598; unset or `1.0` keeps full resolution). The process
  loads `libgallium-27.0.0-devel.so` and
  logs "Using FemtoVG OpenGL renderer", "backend linuxkms-femtovg,
  renderer GPU", "Rendering at 720x1600" and "fps: fixed 60 (panel 60
  Hz)". The kernel `powervr` driver loads `rogue_22.87.104.18_v1.fw` and
  exposes `renderD129`. With wgpu on the Vulkan driver, the Vulkan surface
  path failed with "Failed to find suitable drm device" and the shell fell
  back to dma-buf presentation on a DRM plane; the OpenGL path through
  Zink was also slower. Do not set `MESA_LOADER_DRIVER_OVERRIDE=zink`: it
  makes Mesa select the kopper screen type for the GBM device and
  `gbm_surface_lock_front_buffer` returns NULL ("Could not lock gbm front
  buffer").
- **CPU governor**: `pkg/angelican-cpu-governor.initd` runs from the
  default runlevel after `cheip-shell`, sets `performance` on all eight
  cores and re-applies it every 5 s for 24 rounds (120 s), because
  `cheip-shell` writes `schedutil` for the first 60 s after start. The
  post-install and post-upgrade scripts remove it from `boot` and add it
  to `default`. On v36 and v37 cpu0 to cpu7 report `performance` after boot.
  Since v39 the same script sets `performance` on
  `/sys/class/devfreq/13000000.gpu/governor` as well; after the v39 boot
  `cur_freq` reads `680000000`.
- **Reboot observations (v36)**: flashed `boot` (4.23 s) and `userdata`
  (91.56 s) and ran `fastboot reboot` at 12:41:31 UTC on 2026-12-31.
  The phone answered ping at 12:41:46 UTC (15 s after reboot) and SSH at
  12:41:58 UTC (27 s after reboot, uptime 19.8 s). dmesg shows firmware
  0231 and `Start device successfully` at 5.85 s and rootfs mounted at
  6.79 s; after touch IRQ 15 had risen from 0 to 58. `/proc/swaps` lists
  `/dev/zram0` 1 048 572 KiB, priority 100 (compressor `lzo-rle`;
  `cheip-shell` sets zram up itself at boot, so `postmarketos-zram-swap`
  reports `stopped` while the swap is active). `rc-status --all` has no
  failed service; `angelican-cpu-governor` runs in the default runlevel
  and cpu0 to cpu7 are on `performance`; `cheip-shell` logs the software
  renderer. `user.cheip` shows `stopped` after the SSH session (an
  SSH-login artifact, see Known issues). The 6-minute delay before SSH
  answered, seen once in v35, did not reproduce (21 s in v35b, 27 s in
  v36).
- **Reboot observations (v37)**: flashed `boot` (4.28 s) and `userdata`
  (91.71 s) and ran `fastboot reboot` at 13:24:59 UTC on 2026-12-31. The
  phone answered ping at 13:25:15 UTC (16 s after reboot) and SSH at
  13:25:25 UTC (20 s after reboot, uptime 19.0 s). dmesg shows firmware
  0231 at 5.602 s, `Start device successfully` at 5.841 s, rootfs mounted
  at 6.653 s and `Switching root` at 6.738 s. `rc-status --all` lists no
  `postmarketos-zram-swap` entry and no failed service; `/proc/swaps`
  lists `/dev/zram0` 1 048 572 KiB, priority 100, compressor `lzo-rle`;
  `angelican-cpu-governor` runs in the default runlevel and cpu0 to cpu7
  are on `performance`; `cheip-shell` logs the software renderer.
  `user.cheip` shows `stopped` after the SSH session as in v36. The
  6-minute delay before SSH answered, seen once in v35, did not
  reproduce (21 s in v35b, 27 s in v36, 20 s in v37).
- **Reboot observations (v38)**: flashed `boot` (4.17 s) and `userdata`
  (94.14 s) and ran `fastboot reboot` at 16:39:04 UTC on 2026-12-31. Ping
  answered 20 s after reboot; SSH worked within 30 s (uptime 0 min). No
  failed service in `rc-status --all`; `/usr/bin/cheip-shell` runs with
  RSS 111 776 kB and 0 % CPU at idle; `/var/log/cheip-shell.log` shows the
  GPU renderer at 720x1600 and "fps: fixed 60 (panel 60 Hz)" with no
  crash; dmesg has no powervr page fault or guilty lockup.
- **Reboot observations (v39)**: flashed `boot` (4.553 s) and `userdata`
  (112.589 s) and ran `fastboot reboot` at 01:21:18 UTC on 2027-01-01. At
  uptime 47 s SSH answered, the GPU governor reported `performance` with
  `cur_freq` 680000000, and `/var/log/cheip-shell.log` showed the wgpu
  renderer at 720x1600 with dma-buf presentation, "fps: fixed 60 (panel
  60 Hz)", no panic and `cheip-shell` running. Smoothness on the screen
  was not checked at v39; the v40 frame-stage measurement is below.
- **Frame timing observation (v40 diagnostic)**: an instrumented debug
  shell (not in the repository, no new image) measured stage times on the
  phone: first frame render about 189 s, then steady render 17-51 ms,
  release/wait 82-526 ms (mostly about 345 ms), submit 2.7-18 ms and
  present 0.3-0.4 ms, about 2.7 fps. The release/wait stage dominated;
  the post-v39 performance update below replaces this path.
- **GPU performance observation (post-v39 update, no new image)**: with
  `mesa-pvr-ge8320` 27.0.0_git135-r1 (native Gallium `powervr`) and
  `SLINT_BACKEND=linuxkms-femtovg` + `GALLIUM_DRIVER=powervr`, the shell
  logs "Using FemtoVG OpenGL renderer"; the startup burst was 26 frames in
  2018 ms (12.9 fps, render 94.4 ms average, max 452.2 ms, present 0.8 ms)
  and the next idle window 7 frames in 2592 ms (2.7 fps, render 89.1 ms;
  the interval follows idle/event-driven redraw). Single idle frames
  render in 5-18 ms; `/proc/<pid>/maps` shows `libgallium-27.0.0-devel.so`
  and no `libvulkan_powervr`; dmesg has no powervr faults. With the new
  Mesa the wgpu path still measured about 2.4 fps (release wait 360-515 ms,
  first frame about 19 s), and the old OpenGL/Zink path 1.1-1.7 fps with
  render 875-1463 ms.
- **Network checks (v43 image, 2027-01-01)**: Wi-Fi connects
  automatically to the saved `Vic-Net-6` profile after a reboot
  (`192.168.10.113/24`, ping 5-9 ms, 20 MiB downloads in 13 s, no
  dropped or error packets, CPU 97 % idle); the association negotiates
  HT20, and the 11 Mbps rate shown by `iw link` is the driver's legacy
  fallback in `get_station`. Only 2.4 GHz networks (channels 1-13) were
  visible. Bluetooth `hci0` is up; BlueZ `AutoEnable` is false, so the
  adapter is powered off after a reboot until the Settings toggle runs
  `cheip-helper bt on`; a scan then finds 6-8 devices in 8-12 s. Details
  in PROGRESS.md section v44.
- **Pending**: boot time and performance tuning, and the subsystems
  still in
  `missing`: storage, modem, calls, sms, mobile-data, camera, microphone,
  audio, sensors, rotation, suspend, charging, battery, fingerprint and
  waydroid.
- Mainline test images v15 to v34 reach a root shell on the phone (kernel
  bring-up before the Cheip OS image). The base is
  [Linux-Mainline-on-MT6765/linux-mt6765](https://github.com/Linux-Mainline-on-MT6765/linux-mt6765)
  commit `00bf501d5d6c2ba18a177b35226c5b0a870431f6` (Linux `7.4.0-rc7`)
  with the 13 dandelion patches. The v28 `Image` is 29 175 816 B, sha256
  `3bdc002bbbbdc3d77e853f60aacae8a0daaaf1b6acb1da2a8621b009ce0b1528`, and
  the v28 DTB is 64 420 B, sha256
  `8bea1e5d9616287980377fe23e4c6bcfb555e16bc834364f4870e9f31abdd6ff`.
  Build details and the full hardware results are in `mainline/README.md`.
  The DTB only boots if it carries the stock-style reserved-memory layout,
  the `scp@10500000` node and disabled label stubs for the 49 symbols the
  stock dtbo overlay needs, and is built with `DTC_FLAGS="-@"`; otherwise
  LK cannot apply the overlay and the phone hangs with no USB.
- Mainline 7.4 is the kernel `build.sh` packages. `mainline/` has the
  seventeen patches (`0000` to `0016`; `0000` is the `chipone_tddi` base
  that `0005` replaces and `0008` to `0016` are the dandelion changes),
  the `APKBUILD` for `linux-xiaomi-angelican-mainline`, the config alias
  and `wrap-mtk-dtb.py`; `device/APKBUILD` depends on that kernel and
  `deviceinfo_dtb` is `mediatek/mt6765-xiaomi-angelican`. `build.sh`
  builds the three packages with pmbootstrap and the fork mainline package
  test v34 booted on the phone with full hardware parity with v33 on one of
  two boots (the other boot left CONNSYS not ready; cause not
  established).
- What worked in the mainline test images before the Cheip OS image: the
  USB gadget console and root shell, CONSYS and Wi-Fi with the built-in
  firmware (`phy0` and `wlan0` registered), PowerVR firmware loaded,
  `rtc0` from `mt6397-rtc`, `reboot2 bootloader` reaching fastboot in
  2.1 s through the RTC reboot-mode, touch input on the Chipone TDDI on
  SPI3 since v21j (multitouch events on `/dev/input/event2`, IRQ 15), and
  since v24 the Chipone ICNL9911C panel: `mediatek-drm` card,
  `mediatekdrmfb` fb0 at 720x1600, fbcon text on the screen and backlight
  control (`panel-icnl9911c`, 0 to 2047). Since v25 DCS readback works
  too: 0x04 (ID) returns the 3-byte payload `80 81 5d` and 0x0A (status)
  returns `0x9c`. Since v26 the panel driver checks 0x0A every 2 s and
  recovers the panel (reset, init table, brightness) when the check fails.
- Touch bring-up: the ChipOne TDDI part on SPI3 works on the mainline test
  kernel since v21j. The stock v1.3.17 vendor `chipone_tddi` driver (in
  `mainline/` as patch 0005) probes after the v18 GPIO descriptor fix and
  reads `hwid 991110`; the stock `chipone-tddi-truly.bin` (62 012 B,
  version 0231) is loaded to SRAM, the chip enters normal mode and the
  driver registers `input2` `chipone-tddi`. The key fix was a fixed 500 us
  delay between the SPI header and data phase
  (`CTS_SPI_HDR2DATA_DELAY_US` = 500), plus `regulator-always-on` on the
  two panel bias rails and the 1.8 V LCM LDO so they are not turned off at
  `regulator_init_complete`. A touch test during v21j produced real
  `EV_ABS` multitouch events and IRQ 15 rose from 18 to 125. The SPI path
  forces `to_flash=false`, so the flash was not written.
- Panel: since v24 the Chipone ICNL9911C (`chipone,icnl9911c`,
  `status = "okay"`) is driven by `panel-chipone-icnl9911c.c` (patch
  0003): a 720x1600 4-lane video-mode panel with reset GPIO45, TPS65132
  bias on i2c6 at 0x3e (enable GPIO168/173), 1.8 V LCM LDO on GPIO178 and
  backlight on GPIO154 plus DCS 0x51. `mediatek-drm` creates a card, fb0
  is `mediatekdrmfb` (720x1600), fbcon console text shows on the screen at
  boot and brightness works through
  `/sys/class/backlight/panel-icnl9911c`. v22/v23 stayed black: v22 used
  `enable-gpios` on `regulator-fixed` (ignored), and v23 used `gpios`
  without `enable-active-high`, so gpiolib-of kept GPIO178 active-low and
  physically low (LDO off). v24 adds `enable-active-high`. Since v25 patch
  0004 fixes DCS readback on MT6765 (DCS 0x37 set-maximum-return-size entry
  before each read, four `readl()` RX words): 0x04 returns the
  long-response payload `80 81 5d` and 0x0A returns `9c` (the stock ESD
  check value). The stock `compare_id` expects `00 80 00` for 0x04; the
  driver only logs the ID. Since v26 the driver polls 0x0A every 2 s while
  enabled and, on a failed check or read error, resets the panel, re-sends
  the init table and restores the backlight; the boolean parameter
  `esd_force_fail` (readable and writable at
  `/sys/module/panel_chipone_icnl9911c/parameters/esd_force_fail`) makes
  the next check fail on purpose to test recovery.
- Power, audio and sensors on the v26 DTS: the BQ25601 charger, the
  MT6357 fuel gauge (`mt6357-battery`: Full, 100 %, 4.446 V, 28.5 C),
  the thermal zones, ALSA card 0 (`NFC`) with the MT6357 codec, the
  SC7A20 accelerometer on SPI4 (about 1 g on Z) and the STK3335-X light
  sensor on I2C1 all bind and report. Since v27 (patch 0006) the light
  sensor driver uses the STK3335-X integration-time tables, so the ALS
  responds (raw 24 at x64 gain and 800 ms in dim ambient light; the lux
  scale is not calibrated). Playback/capture and a real charge cycle
  were not checked yet.
- Camera and I2C on v28: the base DTS sets `mediatek,ch-offset = <0x100>`
  on i2c3/i2c4/i2c6 (the stock `ch_offset_default`), which makes
  `i2c-mt65xx` use the AP shadow register bank and enable the channel via
  SMC; i2c6 stays disabled (panel bias stays on the i2c-gpio bus). In a
  separate v28cam test image with the hi1337 driver and camera DTS
  plus the media config, i2c2/i2c4 transfers worked and hi1337, seninf
  and camsv1 registered (`/dev/media0`, `/dev/video0`); this needed
  `num-lanes` on the CSI PHY nodes (`mipi_csi0` 2, `mipi_csi2` 4).
  Full RAW capture, ISP/demosaic, front HI556/depth OV02B, EEPROM and AF
  are still pending or not ported.
- Downstream kernel (reference only, not built by `build.sh`): Linux 4.9.196
  from [steftim/kernel_xiaomi_angelican](https://github.com/steftim/kernel_xiaomi_angelican),
  commit `7b1c75eac39a268307812e9f3aec3fe32dd87af1`. It builds on WSL with
  GCC 13.3.0 (`aarch64-linux-gnu-gcc`): `Image.gz-dtb` is 11 359 268 B,
  release `4.9.196-shironeko+`, no modules. The three patches in `kernel/`
  apply cleanly to that commit and the config passes `olddefconfig` without
  changes. It has no modern DRM/KMS or Mesa driver for the GE8320, so it
  stays as a reference for bring-up; `build.sh` uses the mainline kernel.
- Root and logs on stock MIUI: the stock boot image was patched with Magisk
  v31.1 (`new-boot.img`, 67 108 864 B, sha256
  `409930a440f09b7a9c94ef5a9089708c1f6f569a90eb8fba15a912ebbb30212a`; the
  kernel still reports `4.9.190-perf-g726745c074e7`) and ADB shell had
  root. Procedure in `magisk/README.md`. The stock logs summary is in
  `logs/README.md`; the raw files (194 files, 22 MB) stay out of this
  repository because they contain device data (Wi-Fi SSIDs, BSSIDs and
  similar).
- Stock firmware: MIUI V12.0.14.0.QCSEUXM (Android 10, `angelican_eea`,
  4 040 831 430 bytes, MD5 `045e97ab3c8fd2aac35eab67f7eb4568`). Fastboot on
  this phone cannot read partitions (`fastboot fetch` fails with
  `Unable to get max-fetch-size` in both bootloader and fastbootd), so the
  stock `boot.img` and the way back to Android come from this ROM.
- Boot image layout from the stock `boot.img`: Android header v2, page
  2048, kernel at 0x40080000, ramdisk at 0x51B00000, second at 0x40F00000,
  tags/dtb at 0x47880000. Those offsets are in `device/deviceinfo`.
- The bootloader is unlocked (`verifiedbootstate orange`). Waydroid and
  Android are not part of this port; flashing the Cheip OS rootfs image
  replaced Android on the test phone.

## Files

- `device.json`: status and what works. `works` is `display`,
  `touch`, `usb`, `wifi`, `bluetooth` and `gpu`; 15 subsystems remain in
  `missing` and there is no `tested` field yet.
- `install.json`: install steps for the web installer (English, Spanish
  and Arabic).
- `shell-features`: cargo feature used to build the shell for port images
  (`device`).
- `PROGRESS.md`: record of v1 to v42: what was tried, what happened, what
  failed and what is left.
- `kernel/`: downstream package `linux-xiaomi-angelican` (`APKBUILD`,
  config, patches 0001 to 0003, notes in `README.md`), kept as reference;
  `build.sh` does not build it.
- `device/`: package `device-xiaomi-angelican` (`APKBUILD`,
  `deviceinfo`, `kernel-cmdline.conf`).
- `pkg/`: package `cheip-device-xiaomi-angelican` source 0.1-r8 (the v39
  image shipped 0.1-r6) (`APKBUILD`, `shell.env` with the FemtoVG OpenGL
  renderer on Gallium powervr and `CHEIP_FEMTOVG_SCALE=0.6`, CPU and GPU
  governor init script, post-install and post-upgrade).
- `mainline/`: mainline 7.4 files used by `build.sh`: DTS,
  `angelican_defconfig` and its alias
  `config-xiaomi-angelican-mainline.aarch64`, seventeen patches (`0000`
  to `0016`: `chipone_tddi` ROCKNIX base, DTS, PowerVR, ICNL9911C panel,
  MT6765 DSI DCS readback fix, stock chipone_tddi v1.3.17 touch driver,
  STK3335-X light sensor, SC7A20 accelerometer, wifi-fwdl fixes, STP BT
  LE commands, speaker on lineout, MMC HS400, DSI lane rate, MT6357 fuel
  gauge SoC, PowerVR MIPS page flush, STP firmware assert text and
  earlycon memcon), `APKBUILD`, `wrap-mtk-dtb.py`, `SHA256SUMS`
  and notes in `README.md`. The compiled DTB is not committed.
- `magisk/README.md`: how the stock boot image was patched with Magisk v31.1
  and how ADB shell gets root, for collecting logs. Not part of the install.
- `logs/README.md`: summary of the logs collected on the stock system and
  the mainline/Cheip OS tests.
- `build.sh`: downloads the pinned mainline kernel tarball to a temporary
  file and checks its SHA-512 before it uses it (a bad cached file is
  downloaded again), needs the PowerVR firmware
  (`rogue_22.87.104.18_v1.fw`) from `FW=<dir>` or
  `~/CheipOS/angelican/mainline-kernel/firmware/powervr/` and checks its
  SHA-512, needs the stock touch firmware `chipone-tddi-truly.bin` from
  `$CNS_DIR` (or `~/CheipOS/angelican/firmware-stock/`), verifies its
  SHA-512 and copies it to `mainline/` as `chipone_firmware.bin`, copies
  the mainline kernel package (`APKBUILD`, config alias, patches `0000`
  to `0016`, `wrap-mtk-dtb.py`, the PowerVR firmware, the touch firmware
  and the five CONNSYS/wifi-fwdl blobs, the latter seven flat next to the
  `APKBUILD` where `prepare()` expects them), the device package and the
  Cheip OS package into pmaports, and builds them with `pmbootstrap`. It
  builds with `--force`, so a changed APKBUILD is rebuilt.

## Known issues

- GPU: the PowerVR GE8320 runs with the out-of-tree `mesa-pvr-ge8320`
  package (native Gallium `powervr` driver, PowerVR Vulkan driver and
  Zink; shared recipe in `packaging/mesa-pvr-ge8320`, pinned to public
  source commit `4461946b` of the `ge8320-performance` branch as
  27.0.0_git135-r1). Upstream Mesa `pvr` has no entry for BVNC
  22.87.104.18. The GPU renderer works, the shell logs `renderer GPU` and
  "Using FemtoVG OpenGL renderer", and `angelican-cpu-governor` keeps the
  GPU at 680 MHz. The post-v39 performance test measured 12.9 fps in the
  startup burst with average render 94.4 ms (max 452.2 ms) and present
  0.8 ms, and 5-18 ms for single idle frames; the next window was 2.7 fps
  because redraws are event-driven. The old wgpu path measured about 2.7
  fps with 82-526 ms release wait and the old OpenGL/Zink path 1.1-1.7 fps.
  The low-resolution FemtoVG path (`CHEIP_FEMTOVG_SCALE=0.6`, shared
  backend change in PR #598) measured 31.2 fps in the startup burst
  (render 36.8 ms) and 52.8-53.0 fps on home-screen swipes (render
  17.5-17.7 ms); it keeps the full window and touch mapping. The shared
  recipe, the low-resolution backend and the updated `shell.env` (device
  package source 0.1-r8) still need to be built into a new image; the
  0.6.49 port in main keeps the software renderer until that image is
  tested. `CHEIP_FRAME_STATS=1` prints frame timing every 2 s while
  frames are drawn.
- Touch firmware: the stock `chipone-tddi-truly.bin` (embedded in
  `vmlinuz` as `chipone_firmware.bin`) is proprietary and not in this
  repository; `build.sh` needs it in `$CNS_DIR` or
  `~/CheipOS/angelican/firmware-stock/` and checks its SHA-512. Since
  v36 the initramfs probe loads it at cold boot (firmware 0231, "Start
  device successfully" at 5.85 s), so no rebind service is needed.
- The raw pmbootstrap `boot.img` has no AVB tail and does not boot on this
  LK (the phone loops at the Redmi logo). `build.sh` (image step,
  `STOCK_BOOT`) repacks it with the AVB tail and `os_version` from the
  stock boot image; recipe in `PROGRESS.md` (v37) and
  `mainline/README.md`.
- Services/residual state: `modemmanager` and `polkit` are D-Bus
  activated on demand and no longer start from the OpenRC default
  runlevel; `rc-status --all` shows no failed service after the v36 and
  v37 boots. Since v37 `postmarketos-zram-swap` is also removed from
  `default`: its `zramstart` asks for `zstd`, which the built-in zram does
  not offer (`lzo-rle` and `lzo` only), so it ended `stopped`;
  `cheip-shell` configures `zram0` itself and `/proc/swaps` lists
  `/dev/zram0` (1 GiB, priority 100). `user.cheip` exits with status 255
  (`XDG_RUNTIME_DIR unset`) when it is started as part of an SSH login; it
  is an SSH-session artifact, not a boot failure. A 6-minute delay before
  SSH answered was seen once in v35 and did not reproduce (21 s in v35b,
  27 s in v36, 20 s in v37).
- DCS readback works since v25 (patch 0004): 0x04 returns the
  long-response payload `80 81 5d` and 0x0A returns `0x9c`. The stock
  `compare_id` expects `00 80 00` for 0x04 and the reason this panel
  answers `80 81 5d` is not confirmed; the driver only logs the ID and
  does not fail on it. Periodic ESD check (0x0A every 2 s) and panel
  recovery work since v26 (patch 0003), tested with the `esd_force_fail`
  hook; how the short video stop for each read looks on the physical panel
  and a recovery after a real panel fault were not checked yet.
- Charger, PMIC and GPIO nodes are copied from dandelion's DTS or taken from
  the live phone tree. On v26 they bind and report: BQ25601 charger, MT6357
  fuel gauge (status Full, 100 %, 4.446 V, 28.5 C), thermal zones, ALSA
  card 0 with the MT6357 codec, SC7A20 accelerometer and STK3335-X light
  sensor (since v27 the ALS and proximity respond; the lux scale is not
  calibrated). Still unchecked or missing: a real charge/discharge, audio
  playback/capture, microphone, modem, calls, SMS, mobile data, camera
  capture (hi1337/seninf/camsv register in v28cam; i2c6 stays disabled on
  the bit-bang for now), suspend, fingerprint and Waydroid.
- The downstream 4.9 kernel has no DRM/KMS or Mesa driver for the PowerVR
  GE8320, so it cannot run the Cheip shell.
- Fastboot on this phone cannot read partitions (`fastboot fetch` fails), so
  the stock `boot.img` and the way back come only from the official MIUI
  fastboot ROM.
- `fastboot boot` does not run the image on this LK. It accepts the command
  but boots the flashed boot partition; `fastboot flash boot` must be used.
  A mainline boot image also needs an AVB vbmeta and footer copied from the
  stock boot image or LK loops at the Redmi logo.
- If mainline hangs, the phone does not recover by itself. Hold Power for
  about 15 seconds, then Volume Down and Power to enter fastboot.
- Magisk on the stock boot logs `lsetxattr '/sbin/setlockstate' ... Read-only
  file system` and `post-fs-data: Magisk environment incomplete, abort`.
  Root and `su` work; Zygisk and modules are not available.
- `logcat -L` fails on this device (`logcat read failure`). Last-boot kernel
  logs come from pstore (`console-ramoops`) and dropbox `SYSTEM_LAST_KMSG`;
  there is no user-space logcat from earlier boots. ADB drops for about
  70 seconds under heavy dumps; the phone does not reboot.
- Stock MIUI blocks `adb install`, `input`, `settings put` and `pm grant`;
  the Magisk app has to be installed by hand from the phone.

## Install

The full Cheip OS install was run on the test phone: `boot.img` to
`boot` and `xiaomi-angelican.img` to `userdata`, as in `install.json`.
That replaced Android with Cheip OS and the phone booted to the UI menu
(v35, v36, v37, v38 and v39; v39 is the last flashed image, and the GPU
performance update after it was tested on the phone without a new image).
It is a test build, not a release; `device.json` has no `tested` version.

Before flashing anything, save the official MIUI fastboot ROM for
`angelican_eea` (V12.0.14.0.QCSEUXM) and check its MD5
`045e97ab3c8fd2aac35eab67f7eb4568`. Fastboot on this phone cannot read
partitions (`fastboot fetch` fails), so this ROM is the only backup and way
back to Android.

1. Unlock the bootloader. This erases all data. The test phone already had
   the bootloader unlocked.
2. Enter fastboot: turn the phone off, hold Volume Down and Power until the
   fastboot screen shows, then connect the USB cable. If Android is running
   with USB debugging, `adb reboot bootloader` also works. On Windows I had
   to attach the phone to WSL with `usbipd`; the native Windows fastboot
   did not see it.
3. Flash the Cheip OS images from a computer with fastboot:

   ```sh
   fastboot flash boot boot.img
   fastboot flash userdata xiaomi-angelican.img
   fastboot reboot
   ```

   Use the repacked `boot.img` from `build.sh` (`boot-cheip.img`, see
   `PROGRESS.md` v37 and `mainline/README.md`); the raw pmbootstrap
   `boot.img` does not boot.
   The boot image contains the pmOS initramfs and the `pmos_boot_uuid` /
   `pmos_root_uuid` of the flashed rootfs image.
4. To go back to Android, enter fastboot again (if the screen is stuck on the
   Redmi logo, hold Power for about 15 seconds, then Volume Down and Power)
   and flash the stock MIUI fastboot ROM with MiFlash or the `flash_all`
   script from the ROM folder. Flashing the Magisk-patched stock boot image
   (`new-boot.img`, see `magisk/README.md`) plus the stock userdata
   restores the rooted Android 10 as well.

Risks:

- The bootloader is unlocked and verified boot reports orange. A bad boot
  image can leave the phone stuck at the Redmi logo with no USB. It does not
  recover by itself; use the key combo.
- `fastboot boot` does not run the image on this LK. `fastboot flash boot`
  must be used.
- Do not write to vendor, modem, nvram, bootloader (lk/lk2), para, recovery
  or super. The test steps only touched boot and userdata.
- Writing userdata erases Android and its data. Back up photos and files
  first.

`install.json` has the full Cheip OS steps with the backup and revert
details.

## Kernel source and checks

`build.sh` pins the mainline kernel to `Linux-Mainline-on-MT6765/linux-mt6765`
commit `00bf501d5d6c2ba18a177b35226c5b0a870431f6`, downloads the tarball
from that commit and checks its SHA-512 before it copies anything into
pmaports:

```
8c9cdb25bd60416c211dc51ccf6cd8c5270abc5240c3f7266a3be15db35cf5cdd8c91ff9a6e77b8aa279f5586c3c9640227e434f2bf2ac07ebdaf741b9ec5ed3
```

The same hash is in `mainline/APKBUILD` for the package source. The script
checks the hash on a temporary file and only then moves it into the cache,
so a cut download never stays in the cache.

The kernel config embeds two firmware files through
`CONFIG_EXTRA_FIRMWARE`: `powervr/rogue_22.87.104.18_v1.fw` (PowerVR
GE8320) and `chipone_firmware.bin` (stock touch firmware, copied from
`chipone-tddi-truly.bin`). Both are proprietary and not in this
repository. `build.sh` takes the PowerVR file from
`$FW/rogue_22.87.104.18_v1.fw` (or
`$FW/powervr/rogue_22.87.104.18_v1.fw`), or from
`~/CheipOS/angelican/mainline-kernel/firmware/powervr/` when `FW` is not
set, and checks its SHA-512

```
f01a4708439c407cbf7704cc4a3f2bdd1ed95c576842e44d8b62d6606d8a4bd5eb57b52b044b6200a166e38b8c27ecd2b91f2f0f4fbdcc279d4f7e015d2ac13c
```

It takes the touch firmware from `$CNS_DIR/chipone-tddi-truly.bin` or
`~/CheipOS/angelican/firmware-stock/chipone-tddi-truly.bin`, checks its
SHA-512

```
9932caa19defb288b1d19d3bc03d9b2d3bc0b8e185f1abe59d4a369ebb7ea12c8a95f39de01fdcdf4d517505f2f7c7fc63dcdea8b6ca970c5f4e0d23e7cc7df1
```

and copies it next to the kernel APKBUILD as `chipone_firmware.bin`.
`mainline/APKBUILD` checks both hashes again in `prepare()`, copies them
to `firmware/` in the kernel tree and stops if a file is missing or
wrong.

The downstream 4.9 kernel (`kernel/APKBUILD`) still pins
`steftim/kernel_xiaomi_angelican` commit
`7b1c75eac39a268307812e9f3aec3fe32dd87af1` (SHA-512
`ae1c4a05dcff18114b921e99267d4ac4af30fcdc414d0052acdbb1ed114bd72c94136a41b2c70906363bffebf7af04e27a39eadc19b7830bfaacd034a98a4a7f`)
as a reference; `build.sh` no longer builds it.

## Credits

- Kernel source: steftim/kernel_xiaomi_angelican.
- Mainline MT6765 work: Linux-Mainline-on-MT6765/linux-mt6765 and
  the Redmi 9A (dandelion) port in this repository.
- postmarketOS references: `linux-xiaomi-cereus` (same drvgen step) and
  `device-xiaomi-rosemary-downstream`.
