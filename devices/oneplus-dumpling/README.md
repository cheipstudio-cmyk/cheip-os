# OnePlus 5T (`oneplus-dumpling`)

MSM8998 (Snapdragon 835), 6 or 8 GB RAM, Adreno 540, 1080×2160 AMOLED, UFS
storage, a single `boot` partition (no A/B slots). 64-bit (aarch64). The
kernel is the community 6.1 fork for this chip (`msm8998-mainline/linux`)
with the patches in `pmaports/linux-postmarketos-qcom-msm8998/`.
The stock bootloader starts the boot image directly: no lk2nd.

Status: `port`, experimental. It boots to the shell. It is tested on one
phone only (A5010, 01/2027). The 6.1 kernel fork gets no regular security
updates: do not use it for sensitive data.

## Install

Cheip OS replaces Android: everything on the phone is erased. Back up
first. Never write to the `modem`, `persist` or bootloader partitions.
Steps for the installer are in [`install.json`](install.json). By hand:

1. Unlock the bootloader (Developer options, OEM unlocking, then
   `fastboot oem unlock`). This erases the phone.
2. Start fastboot: with the phone off, hold Volume Up + Power.
3. Write the boot image to `boot` and the system to `userdata`:

   ```
   fastboot flash boot boot.img
   fastboot flash userdata oneplus-dumpling.img
   fastboot reboot
   ```

If the system image ends in `.xz`, unpack it first (`xz -d`).

Back to Android: restore a stock OxygenOS or LineageOS build for the
OnePlus 5T. The steps above do not touch the recovery partition.

## What's here

- [`device.json`](device.json): status, what works.
- [`build.sh`](build.sh): builds the packages below with pmbootstrap.
- [`pmaports/`](pmaports): the kernel, SoC, firmware, `pd-mapper` and device
  packages.
- [`pkg/`](pkg): the `cheip-device-oneplus-dumpling` package, installed next
  to `postmarketos-ui-cheip`: screen backend, permissions, services.
- [`docs/adr/`](docs/adr): why this kernel, firmware and init system.
- [`GLOSSARY.md`](GLOSSARY.md): the words used in this port.

No vendor firmware is in this repository. `firmware-oneplus-msm8998`
downloads it from a public repository while the image is built.

## Status

Works: display, touch, GPU (freedreno, FemtoVG), USB network, Wi-Fi, battery
level, Bluetooth, flashlight.

Not working or not confirmed: sound, sensors,
mobile data and calls, camera, sleep.

Known issues:

- The GPU is kept awake and at one fixed speed: it hangs when it is
  suspended.
- The CPU runs without frequency scaling, so the fast cores are slow.
- The speaker is off on purpose: its amplifier (TFA9891) has no working
  driver here, and a wrong setup could damage the speaker.
- The fingerprint reader has no open driver.

## Building

```
pmbootstrap init
sh devices/oneplus-dumpling/build.sh
```

This builds the device packages only. The image also needs `cheip-shell`,
`postmarketos-ui-cheip` and `pkg/`, as in the *Port images* workflow.
