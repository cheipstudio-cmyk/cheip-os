# Xiaomi Redmi Note 8 (`xiaomi-ginkgo`)

Qualcomm Snapdragon 665 (SM6125 / `trinket`, Kryo 260), 4 GB RAM, Adreno 610 GPU, 6.3" 1080×2340 IPS LCD, eMMC + microSD, single `boot` partition (no A/B slots). 64-bit (`aarch64`).

Status: `port` (bring-up in progress, maintainer: `syazkhondoker`).

## Display Panel Variants

Redmi Note 8 (`ginkgo`) shipped with Tianma (`NT36672A`) and Huaxing (`FT8719`) panels. This port currently targets the **Tianma NT36672A** panel (`qcom/sm6125-xiaomi-ginkgo`).

## Install

Cheip OS replaces Android: everything on `userdata` is erased. Back up first, and keep a copy of the stock MIUI fastboot ROM. Never write to `modem`, `persist`, or bootloader partitions.

1. Unlock the bootloader (Xiaomi Mi Unlock).
2. With the phone off, hold Volume Down + Power until `FASTBOOT` appears.
3. Disable AVB verification on `vbmeta` if needed:
   ```sh
   fastboot --disable-verity --disable-verification flash vbmeta vbmeta.img
   ```
4. Flash the Cheip OS boot image, rootfs (`userdata`), erase `dtbo`, and reboot:
   ```sh
   fastboot flash boot boot.img
   fastboot flash userdata xiaomi-ginkgo.img
   fastboot erase dtbo
   fastboot reboot
   ```

To test only the kernel/initramfs from RAM without writing to flash:
```sh
fastboot boot boot.img
```

Back to Android: boot into fastboot (`Volume Down + Power`) and flash the stock MIUI fastboot ROM.

## What's Here

- [`device.json`](device.json): device metadata and bring-up status.
- [`pmaports/device-xiaomi-ginkgo/`](pmaports/device-xiaomi-ginkgo): postmarketOS device package and `deviceinfo` (bootimg v2 offsets for SM6125).
- [`pmaports/linux-postmarketos-qcom-sm6125/`](pmaports/linux-postmarketos-qcom-sm6125): mainline Linux `7.0` kernel package + `ginkgo.fragment` config.
- [`pkg/`](pkg): `cheip-device-xiaomi-ginkgo` package (`shell.env` for Adreno 610 / `SLINT_SCALE_FACTOR=3`, backlight udev rule, USB SSH bring-up).
- [`build/prepare-aports.sh`](build/prepare-aports.sh): injects the local `pmaports` packages during Cheip OS image builds.
- [`tools/`](tools): bring-up and boot-image analysis scripts used while porting ginkgo.
