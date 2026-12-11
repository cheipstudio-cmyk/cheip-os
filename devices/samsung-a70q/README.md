# Samsung Galaxy A70 (`samsung-a70q`)

SM6150 (Snapdragon 675), 6 GB RAM, Adreno 612, 6.7" 1080×2400 Super
AMOLED, 128 GB UFS, microSD. 64-bit (aarch64).

Status: `port`, **not booted yet**. This folder is the start of the port:
the device, the plan and the install steps. `works` in
[`device.json`](device.json) stays empty until each part is tested on the
phone.

## Plan

postmarketOS has this phone in *testing* with a close-to-mainline kernel
(`samsung-a70q`). The port follows [oneplus-fajita](../oneplus-fajita):

1. Boot plain postmarketOS (console) from the postmarketOS kernel, no
   patches here.
2. Install `postmarketos-ui-cheip`: the shell on the plain `linuxkms-*`
   backends (the screen is on the msm DPU driver, so the Lumia `*-mdp`
   backends do not apply).
3. A `cheip-device-samsung-a70q` package in this folder for what only this
   phone needs (shell environment, audio routing, sleep), as fajita does.
4. Test display, touch, Wi-Fi and updates, then ask for `testing`.

## Install

Cheip OS replaces Android: everything on the phone is erased. Back up
first, and keep the stock firmware for your model and region (Bifrost or
samfw.com) on the computer. Never write to the `EFS`, `SEC_EFS`, modem or
bootloader partitions. Steps for the installer are in
[`install.json`](install.json). By hand:

1. Unlock the bootloader: Developer options, **OEM unlocking**. Then, with
   the phone off, hold Volume Up + Volume Down and plug in the USB cable;
   on the blue screen, a long press on Volume Up unlocks (and erases the
   phone).
2. Samsung has no fastboot. Images go in with Heimdall, and the
   partitions take sparse images only:

   ```
   img2simg samsung-a70q-boot.img boot-sparse.img
   img2simg samsung-a70q.img root-sparse.img
   heimdall flash --SYSTEM boot-sparse.img --USERDATA root-sparse.img
   ```

Back to Android: Download mode and the stock firmware with Odin (AP, BL,
CP, CSC).

## Test phone

SM-A705FN, region CAU, bootloader `A705FNXXU5DXD2` (binary 5), Android 11.
