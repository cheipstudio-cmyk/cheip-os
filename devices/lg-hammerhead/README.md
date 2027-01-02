# Google Nexus 5 (`lg-hammerhead`)

> **Work in progress.** Cheip OS boots to the home and the shell is drawn
> on the GPU. CPU frequency scaling (300–2265.6 MHz), audio (speaker playback
> and handset microphone capture) and the 0.6.51 update work with the kernel
> patches in `kernel/`.

<p align="center">
  <img src="photos/welcome.jpg" width="24%" alt="First start on the Nexus 5">
  <img src="photos/home.jpg" width="24%" alt="Home on the Nexus 5">
  <img src="photos/lock.jpg" width="24%" alt="Lock screen on the Nexus 5">
  <img src="photos/about.jpg" width="24%" alt="About phone: LG Nexus 5, Cheip OS 0.6.34, kernel 6.16.12">
</p>

LG D820/D821: MSM8974 (Snapdragon 800, four Krait cores up to 2.26 GHz),
2 GB RAM, Adreno 330, 1080×1920 IPS, BCM4339 Wi-Fi. Kernel: pmaports
`linux-postmarketos-qcom-msm8974` (6.16) with the audio and cpufreq patches
in `kernel/`.

## Install

Cheip OS runs from the internal memory (userdata). Android is gone after
this; back up the phone first. Steps in [`install.json`](install.json).
The short form:

1. Unlocked bootloader and TWRP.
2. In TWRP, write `lk2nd.img` (`lk2nd-msm8974`) to the `boot` partition.
3. In TWRP, write the Cheip OS image (`lg-hammerhead.img`) to `userdata`.
4. Power off and start the phone. lk2nd starts the kernel from the image.

**Use lk2nd.** With the kernel written straight to `boot` (the usual
fastboot way) the phone stopped at the Google logo on most boots, before
USB came up, with the very same files that sometimes booted fine.

## What's here

- [`device.json`](device.json): status, what works.
- [`pkg/`](pkg): the `cheip-device-lg-hammerhead` package, installed next
  to `postmarketos-ui-cheip`:
  - `60-cheip-hammerhead.conf` (kernel command line):
    `module_blacklist=simpledrm`. `postmarketos-ui-cheip` puts simpledrm in
    the initramfs for the Lumia's UEFI framebuffer; loaded that early here
    it hung the boot before USB and display. An empty
    `/etc/mkinitfs/modules` list does not help: mkinitfs merges the lists.
  - `shell.env`: `SLINT_BACKEND=linuxkms-skia-opengl` and
    `CHEIP_RENDERER=gpu`, as on the Galaxy S4. The `*-mdp` backends poke
    the MSM8226 MDSS through `/dev/mem`.
  - `brcmfmac-hammerhead.conf`, `50-hammerhead-wifi.conf`: the S4's
    BCM4335 settings, for the same family of old Broadcom firmware.
  - `hammerhead-backlight.start`: backlight on once after the shell starts
    (its screen-on path is Lumia-specific), as on the S4.
  - `60-hammerhead-audio.conf`: ALSA's default path for the WCD9320 card:
    playback goes through a softvol `Master` control (the card has none,
    and the shell's volume slider otherwise picked `ADC1`) into MultiMedia1
    (`hw:0,0`); capture goes to MultiMedia2 (`hw:0,1`), so playback and
    capture do not share one DSP routing session. The shell's
    `/etc/asound.conf` still switches to Bluetooth headphones. The plug
    also forces S16_LE/48 kHz stereo: the DSP back end is fixed to 16-bit
    at 48 kHz, and letting GStreamer use S24_LE gave quiet, bass-heavy
    broken audio.
  - `Nexus5.conf`, `Nexus5-HiFi.conf`, `hammerhead-audio.start`: ALSA UCM
    profile for the `Nexus 5` card. At boot it selects `HiFi` with
    `Speaker` and `Mic`: SLIMbus playback/capture routing, speaker path
    and handset microphone (`AMIC1` → `ADC1` → `DEC6` → SLIM `TX7`). The
    UCM file also defines `Headphones`, `Earpiece` and `HeadsetMic`
    devices, but automatic jack switching is not wired yet.
  - `keep-msm-vram`: keeps `msm.vram=192m` in the kernel command line.
    Cheip's `cheip-cmdline` otherwise drops it, the Adreno 330 then gets a
    16 MB carveout, and the 0.6.51 shell loops on `get_pages: -28` / Skia
    `swap failed (out of memory)`.
  - `cheip-device-lg-hammerhead.post-install`: sets the Cheip boot logo at
    install time and skips the first-boot reboot of `cheip-bootfix`.
  - `10-fsck-root.sh`: initramfs `/hooks-extra` hook that runs `e2fsck -p`
    (falling back to `-fy`) on the ext4 root before mounting it, so a power
    loss repairs the journal/orphans automatically on the next boot.
- [`kernel/`](kernel): `linux-postmarketos-qcom-msm8974` support:
  - `0001-ASoC-add-WCD9320-codec-and-MSM8974-sound-card.patch` adds the
    WCD9320 (Taiko) codec, the MSM8974 QDSP6 machine driver, the hammerhead
    audio device tree nodes, SLIMbus/APR/remoteproc fixes and the capture
    fixes.
  - `0002-n5-cpufreq.patch` adds the hammerhead Krait cpufreq driver
    (`n5-cpufreq`, from the `lmsql/nexus5-msm8974-mainline-kernel` work):
    it reads the qfprom speed/PVS fuses, drives the HFPLLs, the L2/APCS SAW
    gang rail (VDD_APC) and VDDCX/VDD_MEM corners, and exposes
    300–2265.6 MHz to schedutil. Starts enabled on speed-bin-1/PVS-1 units
    (this phone), disabled otherwise (`n5_cpufreq.enable=0` keeps it off).
  - `config-additions` enables the audio, APR, SLIMbus, PMIC clock-divider
    and `ARM_N5_CPUFREQ` options.
- [`build.sh`](build.sh) and [`build/prepare-aports.sh`](build/prepare-aports.sh):
  apply `kernel/` to pmaports' kernel package and build it with
  `pkg/` (`sh devices/lg-hammerhead/build.sh`).

## Status

Tested on a D821 (12/2026), Cheip OS 0.6.51.

Works: display (72 Hz), touch, GPU (freedreno, Skia GL), CPU frequency
scaling (300–2265.6 MHz, schedutil), Wi-Fi, Bluetooth, audio (speaker
playback and handset microphone capture), battery and charging, USB
networking and SSH, power and volume keys, sensors (light, proximity,
accelerometer, gyroscope, compass, barometer), Android apps through
Cheip Bridge (armv7 engine; F-Droid and AntennaPod 3.13 open and play,
with the Bridge media-session/AudioTrack fixes in PR #640).

Missing:

- **Headset jack auto-switching**: the UCM profile has `Headphones`,
  `Earpiece` and `HeadsetMic` devices, but nothing switches to them on
  jack insertion yet (the boot default is `Speaker` + `Mic`).
- **Android apps limitations**: 32-bit ARM apps only (no Play services),
  and AntennaPod playback/pause-resume and online search need the Cheip
  Bridge fixes in PR #640. The old Waydroid install is no longer used.
- Modem, camera, suspend.

Audio: tested on the phone with the kernel from `kernel/` (6.16.12).
`aplay -D default` plays 44.1/48 kHz stereo and `arecord -D default`
records 48 kHz mono / 44.1 kHz stereo from the handset mic; both can run
at once. `alsaucm -c "Nexus 5" list _verbs` shows `HiFi`. The boot script
waits for the card (the ADSP takes a few seconds) before applying the UCM
profile and creating the softvol `Master`; the shell's Media volume
slider then controls playback level.

CPU frequency: `n5-cpufreq` starts during boot on this unit (fuses: speed
bin 1, PVS bin 1) and exposes 300–2265.6 MHz; schedutil is set by the Cheip
shell. A 4-core stress test reached 2265.6 MHz at 68 °C with no errors.
The L2 cache stays at 729.6 MHz unless `n5_cpufreq.l2=1` is set (the
driver's opt-in); VDD_MEM is scaled with the CPU corners.

Shell notes for the owner (outside this folder):

- `cheip-report` writes `/run/cheip-www/log.txt` only when
  `/sys/class/power_supply/smbb-usbin/online` is 1 (the Lumia charger);
  the Nexus 5 charger is `bq24190-charger`, so the report never appears.
- `cheip-bootfix` reboots once whenever it rewrites `extlinux.conf`; a
  warm reboot from this kernel could leave the phone at the Google logo
  before lk2nd was in use.
