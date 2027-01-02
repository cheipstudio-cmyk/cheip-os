# Pixel 6 Pro (`google-raven`) Mainline Linux Patches

Clean standalone patches for **Google Pixel 6 Pro (`raven`, Tensor GS101)** on mainline Linux `7.2.0-rc3`:

- `panel-samsung-s6e3hc3.c` — Dedicated `s6e3hc3-c10` MIPI DSI panel driver (`1440x3120` @ `60/120 Hz`), preserves bootloader TE link, adds smooth quadratic OLED brightness fade (`~224 ms` off / `~176 ms` on).
- `gs101-raven.dts` — Fixes `&spitouch` (`s6sy791` SPI + IRQ + reset GPIO, removes conflicting `fts,*` props), fixes `&fuel_gauge` (`max17042_battery`), adds `trusty` SMC/virtio/log node.
- `s6sy761-sense-on.patch` — Adds `S6SY761_SENSE_ON` during `s6sy761_hw_init()`.
- `oriole-cma-256m.patch` — Sets `cma=256M` in U-Boot bootargs so `gs101-drm` + Panfrost `Mali-G78 MC20` can allocate multiple `1440x3120x32` scanout buffers.
- `init-raven-standalone.sh` — Complete standalone init script (auto-loads Panfrost GPU, `linuxkms-femtovg` without `MESA_LOADER_DRIVER_OVERRIDE=panfrost`, Wi-Fi 5 GHz, Bluetooth `BTFW_B.hcd`, GPS `bcm47765`, NFC `st-nci_i2c`, cameras `s5kgn1`/`imx386` + dual flash `lm3644` + PMIC `slg51000`, `tensor-tmu`, Waydroid binderfs).

## TODO for next build
- **libcamera native camera fix:** add `"gs101-mipi-csis"` to `supportedDevices[]` in `src/libcamera/pipeline/simple/simple.cpp` so Cheip OS Camera app, Firefox, and GStreamer see `/dev/video0` (`s5kgn1`) and `/dev/video1` (`imx386`) natively.
- **boot_b reflash:** repack with updated `rootfs/init` (persistent `/proc`, `/sys`, `/dev`, `/dev/pts`, `/dev/snd`, `/run` bind-mounts + `raven-audio-setup` + `iw dev wlan0 set power_save off` + `system_heap.ko` + `cma_heap.ko` + `/usr/lib/libcamera` symlink).
- **cheip-shell v5 (DEPLOYED & LIVE, `65.0M`, `24m 47s`, `OOPS=0`):** animazioni HyperOS 4 / Android 17 (`app-in 350ms`, `app-out 290ms`, `shade 310ms`, `spatial 300ms`, curve `glide`/`settle`), `Browser` dock → `Firefox Mobile` (`mobile-config-firefox`), notifiche FIFO interattive (`|reply` → `actions=1`), deep-link `linux.desktop.raven-*`, `raven-boot-fix.sh` v2 (NTP, `Europe/Rome`, GPU `455 MHz` floor, `schedutil 500us`, `vm.swappiness=10`, 15 wrappers), `raven-sleep` (`s2idle` + `udhcpc`), porta `80` (`httpd`) chiusa.

## TODO for next iteration (`boot_b` repack & `v6`)
- **Repack `boot_b` initramfs:** integrare `sh /cheip_run/usr/local/bin/raven-boot-fix.sh` + disabilitare `httpd` (`80`) in `/init`.
- **Merge `cheip-shell v0.6.51`:** mantenere le patch `v4`/`v5` sopra la release ufficiale `v0.6.51` (app Android più veloci, Store progress bar, live tiles).
- **Widget AI in home (stile Nothing Essential Widgets):** mini-card nativa `/run/raven-widget.json` aggiornata da `Qwen2.5-3B`.
- **OmaMobile `raven` kernel cherry-picks (`omamobile/omamobile/device/raven/`):**
  - `UFS spm_lvl=5` (già applicato live in `raven-boot-fix.sh` — risolve `hibern8 exit failed 5`!)
  - `exynos-pmu` CPU idle hint in `s2idle` (`5dc5cbb48`)
  - `ACPM` `MIF 2028→1014 MHz` (`-70 mA`) + `13` domini power `gs101-pd` spenti (`-45 mA`)
  - `DECON0` HW trigger masked a schermo spento (`-67 mA`)
  - Nota: MAI `echo deep > /sys/power/mem_sleep` su GS101 `7.2.0-rc3` (anche OmaMobile usa solo `s2idle`).
- **Updater one-tap:** aggiungere pulsante `APPLICA SICURI` nella GUI `raven-updater-rs` che esegue solo il comando filtrato `apk upgrade <safe_pkgs>` proposto da `raven-update-check` (mai `mesa`/`libgallium`/`cheip`/`linux-`/`alpine-release`/`musl`).
- **Notifiche deep-link per app sorgente:** in `cheip-shell v5` + tutte le app `raven-*` (`Notes`, `Focus`, `Monitor`, `Updater`, ecc.), passare il proprio `app_id` (es. `linux.desktop.raven-notes`) invece di `"messages"` così il tap sul banner apre **l'app che ha generato la notifica** (e non Messaggi!).
- **Browser di default → Firefox Mobile:** collegare l'icona `Browser` integrata in `cheip-shell v5` direttamente a `/usr/bin/firefox` (con `mobile-config-firefox` + `HOME=/tmp/ff-root`).
- **Animazioni HyperOS 4 / Android 17 (`shell/ui/theme.slint`):** ridurre `app-in` (`680ms → 340ms`), `app-out` (`600ms → 280ms`), `shade` (`560ms → 300ms`), `slow` (`380ms → 240ms`), `spatial` (`460ms → 300ms`), sostituire `glide`/`settle` con `spring(0.35)` / `cubic-bezier(0.22, 1.0, 0.36, 1.0)` + indagare `interval 18.2ms` (`~55 fps`) in `cheip-frames.txt` per sbloccare i veri `8.3ms` (`120 fps`).

## Verified Milestones (2027-01-02)
- **boot_b p0-v2 FLASHED & AUTO-BOOT VERIFIED (`3bff4670...`, 2-line diff over `haptics-v2.img`):**
  - Port `80` (`httpd`) permanently disabled.
  - Non-blocking `raven-boot-fix.sh` runs automatically before `cheip-shell`: NTP sync + `Europe/Rome`, `GPU min_freq 455 MHz`, `UFS spm_lvl=5`, `11` `raven-*` apps, `15` wrappers (incl. `Firefox Mobile` 120 Hz + `Keysmith`/`Alligator`/`Kasts`), `raven-audio-setup`, `OOPS=0`.
