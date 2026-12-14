# Google Pixel 3a XL (`google-bonito`)

SDM670 (Snapdragon 670), 4 GB RAM, 64 GB storage, Adreno 615, 1080×2160
OLED, A/B slots, no microSD. 64-bit (aarch64). The kernel is the
postmarketOS mainline one (`linux-postmarketos-qcom-sdm670`), with no
patches here. The stock bootloader starts the boot image directly: no lk2nd.

Status: `port` (12/2026), tried on one phone. The screen, touch, buttons,
Wi-Fi, both speakers, wired headphones and the microphone work. Recordings
start with a short click (a setting the kernel's device tree lacks). Cameras,
calls, SMS, mobile data and suspend have not been tried.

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
  start it grows the file system to the whole storage (in some images Nura's
  startup grows only the partition). At every start it switches the sound on
  and then follows the headphone plug: music always goes to both outputs, and
  the speakers are off while a plug is in, so a song carries on. Ringtones and
  alarms then play only in the headphones. One volume moves everything, one
  app can play at a time. The package also brings OpenRC in before the shell:
  without that, the Cheip services are installed but never start.
