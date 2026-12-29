# Xiaomi Redmi Note 8 Pro (`xiaomi-begonia`) — Cheip OS Port

Working **Cheip OS (`aarch64`)** port for the **Xiaomi Redmi Note 8 Pro** (`MT6785` / MediaTek Helio G90T, 6 GB RAM) running on top of the verified **`PedrinSEP/begonia-pmos-wifi`** hardware stack (`postmarketOS edge`, kernel `6.16.4`, systemd).

## Verified Live Setup

- **Shell & Graphics:** Cheip OS at **60 FPS** using **117.8 MB RAM** on **FemtoVG OpenGL** (`Mali-G76` / `Panfrost`, `SLINT_BACKEND=linuxkms-femtovg`, `PAN_MESA_DEBUG=noafbc`, `MESA_NO_ERROR=1`, `SLINT_SCALE_FACTOR=3` -> `360×780` logical on the `1080×2340` FHD+ panel).
- **Android Runtime (Waydroid):** **Android 13** (`LineageOS 20.0`, 2026) ARM64 container booting in **21s**, fullscreen **`720×1504 @ 360 dpi`** (`SCALE=2`), with **`2.7 GB` free RAM combined** (Cheip OS + Android 13 running together).
- **Kernel Readiness:** `CONFIG_ANDROID_BINDER_IPC=y` (`binder,hwbinder,vndbinder`), `CONFIG_MEMFD_CREATE=y`, `CONFIG_PSI=y`, `CONFIG_CGROUP_FREEZER=y`, `OVERLAY_FS`, `SQUASHFS`, `VETH`, `BRIDGE`, `TUN`, `NF_TABLES` — no kernel rebuild required for Waydroid.

## Hardware Status

- **Working:** Display (`1080×2340` @ `3x`), Touch, GPU (`Mali-G76` / `Panfrost`), Wi-Fi (`wlan_gen4m`), Bluetooth 5.0 (`bt_mtk_wmt`), Audio 4/4 (`TFA9874` speaker, `MT6359` P2 + auto `ACCDET EINT0`, earpiece `RCV`, **stereo dual-mic `VUL12`**), IR Blaster (`/dev/lirc0`), Battery & Charging (correct polarity on `6.16.4`), **LVTS Thermal + eFuse `nvmem0`** (`cpu-big0`, `cpu-little0`, `gpu0`), USB.
- **Missing / Pending:** Camera (`seninf` + `camsv` + `ov8856`), Fingerprint (TEE-locked), Modem / Calls / SMS, Deep sleep (`suspend`).

## Device-Specific Fixes Included in `files/`

- **`52_waydroid.nft`:** nftables rules allowing `waydroid0` DHCP (UDP 67), DNS (UDP/TCP 53), and forwarded outbound/established traffic — fixes Waydroid internet (**`13.7 ms`** latency verified).
- **`50-cheip-network.rules`:** polkit rule allowing `cheip-shell` (running outside an active logind seat) to scan and toggle Wi-Fi via NetworkManager.
- **`waydroid-container.service`:** removes `-w` from `ExecStart` (`ExecStart=/usr/bin/waydroid container start`) so the container D-Bus service starts cleanly under systemd on `begonia`.
- **`cheip-helper-begonia` (`lxc 7.0` `mnt_extra` fix):** patches `tmpfs` mount entries (`mnt_extra`, `tmp`, `var`, `run`) in `/var/lib/waydroid/lxc/waydroid/config_nodes` with `create=dir,optional` after `waydroid init`, and sets `ro.hardware.gralloc = gbm`, `ro.hardware.egl = mesa`.
- **`cheip-session-begonia`:** sets `SLINT_BACKEND=linuxkms-femtovg`, `PAN_MESA_DEBUG=noafbc`, `MESA_NO_ERROR=1`, `SLINT_SCALE_FACTOR=3`, and preserves the native PipeWire + Begonia audio helpers.
- **`cheip-pre-begonia` & `90-cheip-begonia.rules`:** grants DRM/input/tty/backlight/LED permissions and starts `begonia-mic-init.service` / `begonia-jackd.service` when enabled.
- **`50-cheip-sensors.rules`, `cheip-sudoers`, portal units:** SensorProxy permission, restricted sudoers entry for `/usr/libexec/cheip/cheip-helper`, and XDG desktop portal systemd user units.

## Build & Deploy

1. Cross-compile `cheip-shell` (`device-skia`, `aarch64-unknown-linux-musl`) and `cheip-gpuflip`:
   ```sh
   ./devices/xiaomi-begonia/build.sh
   ```
   Requires `rustup` (`aarch64-unknown-linux-musl`), `clang`, `lld`, and `llvm`.
2. Deploy staged files to the Linux rootfs (leaves `/boot`, bootloader, and `greetd`/Plasma Mobile untouched):
   ```sh
   ./devices/xiaomi-begonia/deploy.sh user@172.16.42.1
   ```
3. Enable and start `cheip-shell.service` on the phone (disable `greetd.service` only after testing):
   ```sh
   sudo loginctl enable-linger user
   sudo systemctl stop greetd.service && sudo systemctl start cheip-shell.service
   ```

## License & Credits

Licensed under **GPL-3.0-or-later**.

- Upstream **Cheip OS** by **Cheip Studio**: [cheipstudio-cmyk/cheip-os](https://github.com/cheipstudio-cmyk/cheip-os)
- **Artur ([`@darkonline`](https://github.com/darkonline), Telegram `@x0cooper` / Kreata Media):** original `xiaomi-begonia` device request ([Issue #220](https://github.com/cheipstudio-cmyk/cheip-os/issues/220)) and author/maintainer of the **[`darkonline/nura-xiaomi-begonia`](https://github.com/darkonline/nura-xiaomi-begonia)** Linux port (kernel patches `0001–0136`, out-of-tree modules, services, and packages)
- **[`@vicentolabs`](https://github.com/vicentolabs):** co-maintainer and author of [PR #478](https://github.com/cheipstudio-cmyk/cheip-os/pull/478) (Cheip OS `xiaomi-begonia` integration on top of `darkonline/nura-xiaomi-begonia`, including `cheip-device-xiaomi-begonia`, session/service & `pre-begonia`, systemd and `/run/user/10000` fixes, kernel config optimisation, Tianma touch patches `0137–0138`, power-off patches `0139–0140`, camera fixes, documentation, and on-device testing)
- Device port template and systemd/Waydroid conventions adapted from **`devices/xiaomi-beryllium/`** by **[`sabbirbbs`](https://github.com/sabbirbbs)**
- **[`@PedrinSEP`](https://github.com/PedrinSEP)** ([`PedrinSEP/begonia-pmos-wifi`](https://github.com/PedrinSEP/begonia-pmos-wifi)): independent zero-blob 4/4 audio drivers (`mt6785_afe_begonia`, `tfa9874_begonia`, `mt6359_begonia`), `bt_mtk_wmt`, `0020` IR blaster, safe FunctionFS MTP (`cheip-usb-begonia`), Skia Ganesh GLES + AFBC `cortex-a55` shell work, Waydroid Android 13 integration, and live hardware validation
