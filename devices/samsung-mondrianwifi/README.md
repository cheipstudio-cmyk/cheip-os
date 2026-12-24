# Samsung Galaxy Tab Pro 8.4 Wi-Fi (`samsung-mondrianwifi`)

> **Work in progress.** Cheip OS 0.6.46 runs from a microSD card and is in
> daily use on one SM-T320. Not done yet: a clean install from exactly these
> files, and a long-run test.

SM-T320: APQ8074 (Snapdragon 800, four Krait 400 cores up to 2.26 GHz), 2 GB
RAM, Adreno 330, 1600x2560 dual-DSI panel. Wi-Fi model only, no modem.

## Status

| | |
|---|---|
| Works | display, touch, GPU (freedreno), Wi-Fi, Bluetooth, speakers, rotation, battery gauge, USB network, CPU frequency scaling, video decoding (Venus), power, Home, menu and back keys, Android apps (Waydroid) |
| Being tested | suspend (s2idle), charging over a full cycle |
| Not tested | microphone, headphones, vibration |
| Missing | camera |

Known issues:

- USB to the computer is sometimes gone after a restart, until the cable is
  replugged.
- With Android running, the 128 MB reserved for the display can run out
  (`get_pages: -28` in the kernel log).
- The light sensor driver reports an error at boot.
- Deep CPU idle is off (`cpuidle.off=1`): with it a core froze now and then.
  Without it 30 minutes of the same video load ran fine.

Suspend: two runs (26 s and 4 minutes) woke up on the RTC alarm, with Wi-Fi
back. Battery current was about 245 mA asleep, against 484 mA awake with the
screen off. `cheip-sleep` is included; its use by the shell and waking with the
power button still need a test.

## Install

The steps are in [`install.json`](install.json). In short: back up the boot
partition, write the image to a microSD card, write lk2nd to the boot partition
from TWRP. The internal system and data partitions stay as they are, so writing
the backup back brings Android back.

## Building

1. [`build.sh`](build.sh) builds lk2nd with the patches in [`lk2nd/`](lk2nd).
2. [`build/prepare-aports.sh`](build/prepare-aports.sh) copies the packages into
   a pmaports checkout; build and install them with pmbootstrap.

**Firmware is not included**, it is not ours to share. Take these files from
your own tablet's Android system partition (`vendor/firmware`) and put them in
`firmware-samsung-mondrianwifi/`: `wlan/prima/WCNSS_qcom_wlan_nv.bin`,
`a330_pm4.fw`, `a330_pfp.fw`. The other firmware is read from the tablet's own
partitions at boot (`msm-firmware-loader`).

## What's here

- `kernel/`: `linux-postmarketos-qcom-msm8974` 6.16.12 with our patches and
  `mondrianwifi.config`.
- `device-samsung-mondrianwifi/`: the postmarketOS device package. The panel,
  its backlight bus and the GPU firmware are in the initramfs; without them the
  boot waits 10 seconds for a display.
- `pkg/`: `cheip-device-samsung-mondrianwifi`: shell settings, speaker route,
  backlight, `cheip-sleep`, and warm restarts.
- `mesa/`: Mesa with two a3xx fixes.
- `lk2nd/`: device tree, microSD, and a USB reset fix.

Good to know: Samsung's bootloader stores "start recovery" in the `param`
partition and clears it only for restart reason `0x12345678`, after a warm
restart. Patch 0076 and `mondrianwifi-reboot.start` take care of that.

## Credits

- Patches 0003-0040: [MahanHD/postmarketos-amami](https://github.com/MahanHD/postmarketos-amami)
  (Xperia Z1 Compact).
- Audio, 0041-0045: [maskelog/postmarketos-samsung-kltekor](https://github.com/maskelog/postmarketos-samsung-kltekor),
  [RobLymm/xperia-sirius-linux](https://github.com/RobLymm/xperia-sirius-linux),
  [KorelisLabs/lumia-1520-mainline](https://github.com/KorelisLabs/lumia-1520-mainline)
  and z3ntu's WCD9320 driver.
- `cheip-sleep` comes from [`pantech-ef65s`](../pantech-ef65s).
- The [msm8974-mainline](https://github.com/msm8974-mainline/linux) kernel and
  [lk2nd](https://github.com/msm8916-mainline/lk2nd).

Much of this port was written with Claude (AI) and tested on the tablet by its
maintainer.
