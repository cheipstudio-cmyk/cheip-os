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

## License, Credits & Provenance Breakdown

Licensed under **GPL-3.0-or-later**.

### Authorship & Code Provenance (Zero Code Taken from PR #478)

- **100% Original Work by [`@PedrinSEP`](https://github.com/PedrinSEP)** (built on top of [`PedrinSEP/begonia-pmos-wifi`](https://github.com/PedrinSEP/begonia-pmos-wifi)):
  - **PR #481 (`devices/xiaomi-begonia/`):** `build.sh`, `deploy.sh`, `files/cheip-helper-begonia` (LXC 7.0 `mnt_extra` fix, MT6785 no-hotplug governor tuning avoiding `ncpus=7` RCU stalls, Waydroid setup), `files/cheip-ir` (`38 kHz` LIRC transmitter), `files/cheip-usb-begonia` (safe FunctionFS MTP preserving postmarketOS USB networking with automatic rollback), `files/cheip-session-begonia` (`linuxkms-skia-opengl` + AFBC + `CHEIP_ACCEL_MOUNT_MATRIX`), `files/52_waydroid.nft`, `files/50-cheip-network.rules`, `files/90-cheip-begonia.rules`, and `shell/` Skia Ganesh GLES (`cortex-a55`) + Waydroid/touch fixes.
  - **Independent Kernel/Hardware Drivers (`PedrinSEP/begonia-pmos-wifi`):** zero-blob 4/4 audio stack (`mt6785_afe_begonia`, `mt6785_afe_begonia_mic`, `tfa9874_begonia`, `mt6359_begonia`), `bt_mtk_wmt`, `0020` IR blaster DTB, `91-begonia-als.rules` (`tsl2591`/`stk3310` routing), and Waydroid + Magisk v31.1 overlay integration.
- **Template Conventions Adapted From:**
  - Upstream **Cheip OS** by **Cheip Studio**: [cheipstudio-cmyk/cheip-os](https://github.com/cheipstudio-cmyk/cheip-os)
  - **`devices/xiaomi-beryllium/`** port layout (`cheip-session-<device>`, `cheip-pre-<device>`, `cheip-helper-<device>`, systemd/Waydroid structure) by **[`sabbirbbs`](https://github.com/sabbirbbs)**
- **Related Community Work & Cross-References (Explicit Attribution):**
  - **Artur ([`@darkonline`](https://github.com/darkonline), Telegram `@x0cooper` / Kreata Media):** opened the original `xiaomi-begonia` device request ([Issue #220](https://github.com/cheipstudio-cmyk/cheip-os/issues/220)) and authored/maintains **[`darkonline/nura-xiaomi-begonia`](https://github.com/darkonline/nura-xiaomi-begonia)** (kernel patches `0001–0136`, OOT modules, services, and packages). *Note: zero files in this `devices/xiaomi-begonia/` Cheip OS PR come from `nura-xiaomi-begonia`; in our separate hardware repository (`PedrinSEP/begonia-pmos-wifi/nura-port/`), selected kernel/camera/fingerprint/SPM/fuel-gauge patches from `darkonline/nura-xiaomi-begonia` were later integrated with full attribution and strict `GPL-2.0-only` / `MIT` / `LGPL-2.1-or-later` license headers from the initial commit (`83df9b6`).*
  - **[`@vicentolabs`](https://github.com/vicentolabs):** author of the separate, parallel Cheip OS `xiaomi-begonia` port in [PR #478](https://github.com/cheipstudio-cmyk/cheip-os/pull/478) (built directly on top of `darkonline/nura-xiaomi-begonia` with Alpine `APKBUILD`, firmware scripts, and `kernel/0001–0140.patch`). *Note: PR #481 was developed independently on top of `PedrinSEP/begonia-pmos-wifi` and the `xiaomi-beryllium` template and shares zero code (`0` lines) with PR #478; referenced here for full transparency and credit to parallel community work.*
