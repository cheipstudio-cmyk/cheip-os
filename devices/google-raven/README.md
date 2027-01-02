# Google Pixel 6 Pro (`google-raven`, Tensor GS101)

Standalone mainline Linux `7.2.0-rc3` bring-up, kernel/DTS fixes, `cheip-shell v5` enhancements, and 10 zero-dependency native Rust/GTK4/Cairo AMOLED apps for **Google Pixel 6 Pro (`raven`)**.

## Highlights
- **Kernel Oops fix (`patches/gs101-camera-cma-a0000000.patch`):** moves `camera-cma` from `0xd0000000` to `0xa0000000` to avoid overlapping the bootloader's misaligned `no-map` `log_s2d` (`0xd8810000–0xda00ffff`).
- **Display & GPU:** `1440×3120` @ `120 Hz` (`patches/panel-samsung-s6e3hc3.c`), Panfrost `Mali-G78 MC20` (`min_freq 455 MHz`), `schedutil 500 µs`.
- **Audio stereo (`CS35L41`) + AoC mic (`48 kHz`)** and **Haptics (`CS40L25A`)**.
- **Camera (`imx386`, `/dev/video1`):** V4L2 `RG10` capture with 10-bit black-level subtraction (`64.0`), upright rotation, DMA-BUF heaps.
- **`cheip-shell v5` enhancements (`patches/`):**
  - Pill-less Android-style swipe-up App Drawer
  - Snappy HyperOS 4 / Android 17 animation curves (`app-in 350ms`, `app-out 290ms`, `shade 310ms`)
  - Interactive FIFO notifications (`/run/cheip-notify.fifo`: `app_id|title|body|reply`) + deep-link to source app
  - Lower OLED minimum brightness (`12/4095`), real `CS35L41` volume slider, `Browser` → Firefox Mobile (`mobile-config-firefox`)
- **10 native Rust/GTK4/Cairo AMOLED apps (`apps/`, ~6 MB total):**
  `Camera`, `Files`, `Focus`, `Gallery`, `Live`, `Monitor`, `Notes` (`Qwen2.5-3B` offline), `Recorder` (`Whisper base` offline), `Translate`, `Updater` (read-only GitHub + filtered `apk` guard).
- **Power / Suspend findings (aligned with `omamobile/omamobile`):**
  - `UFS spm_lvl=5` fixes `hibern8 exit failed 5` on resume.
  - Always use `s2idle` on GS101 `7.2.0-rc3` (`deep` hangs).
