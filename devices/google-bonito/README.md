# Google Pixel 3a XL (`google-bonito`)

SDM670 (Snapdragon 670), 4 GB RAM, 64 GB storage, Adreno 615, 1080×2160
OLED, A/B slots, no microSD. 64-bit (aarch64). The kernel is the
postmarketOS mainline one (`linux-postmarketos-qcom-sdm670`), with no
patches here. The stock bootloader starts the boot image directly: no lk2nd.

Status: `port`, just started (12/2026). Plain Nura (postmarketOS) starts on
the phone; Cheip OS has not been tried on it yet.

**Two screens.** The phone was sold with a Samsung (`sofef00`) or a Tianma
(`nt37700f`) screen, each with its own kernel. This port builds the Samsung
one. To see which one a phone has, start any Nura boot image from memory and
read `msm_drm.dsi_display0` in `/proc/cmdline` from its debug shell
([Nura wiki](https://wiki.postmarketos.org/wiki/Google_Pixel_3a_XL_(google-bonito))).

## Install

Cheip OS replaces Android: everything on the phone is erased. Back up
first. Never write to the `modem`, `persist` or bootloader partitions.

1. Unlock the bootloader: Developer options, *OEM unlocking*, then
   `fastboot flashing unlock`. Phones sold by Verizon cannot be unlocked.
2. Start fastboot: with the phone off, hold Volume Down + Power.
3. Unpack the system (`xz -dk google-bonito.img.xz`) and write both files:

   ```
   fastboot flash boot google-bonito-boot.img
   fastboot flash userdata google-bonito.img
   fastboot reboot
   ```

Back to Android: flash Google's
[factory image](https://developers.google.com/android/images#bonito).

No login and a black screen? Hold Volume Up while the phone starts: that
gives the postmarketOS debug shell over USB (`telnet 172.16.42.1`).

## What's here

- [`device.json`](device.json): status and what works.
- [`build.sh`](build.sh): picks the Samsung-screen kernel for the image.
- [`pkg/`](pkg): the `cheip-device-google-bonito` package. At the first
  start it grows the file system to the whole storage (Nura's startup only
  grows the partition). It also brings OpenRC in before the shell: without
  that, the Cheip services are installed but never start.
