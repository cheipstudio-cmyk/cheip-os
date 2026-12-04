# Porting Cheip OS to a new device

Cheip OS runs on any phone or tablet that boots a **mainline** Linux kernel
under postmarketOS. Porting means getting that kernel to run well on your
device; the shell and the apps come along unchanged.

Read [OTA.md](OTA.md) first: it explains which parts are common and which
are per device, and how a port reaches other people.

## Can your device run it?

You need all of these:

- **An unlockable bootloader.** Android: fastboot with `oem unlock` or an
  unlock tool. Windows Phone Lumia: supported by
  [WPInternals](https://github.com/ReneLergner/WPinternals).
- **A mainline kernel**, or a SoC close enough to one that has it. Check the
  [postmarketOS device list](https://wiki.postmarketos.org/wiki/Devices):
  devices in *main* or *community* with "mainline" are the easy start.
  Downstream (vendor) kernels can't run the shell: it needs DRM/KMS and a
  Mesa GPU driver.
- **1 GB of RAM** or more, and 8 GB of storage (internal or microSD).

The Lumia 735 (Snapdragon 400, `qcom-msm8226`) is the reference port.
Other Snapdragon 400 and 410 devices are the shortest path.

## The parts of a port

| Part | Lumia 735 example | Yours goes in |
|---|---|---|
| Boot chain | `boot/BootShim.efi`, lk1st built in `release.yml`, `lk/cheip-sd.patch` | `devices/<codename>/boot/` |
| Kernel | `linux-postmarketos-qcom-msm8226` + `kernel/*.patch` + `kernel/*.config` | `devices/<codename>/kernel/` |
| Device tree | upstream DTB + `scripts/dtb-lumia.py` additions | `devices/<codename>/dtb.py` or a DTS patch |
| Firmware | Wi-Fi, modem and DSP blobs copied from the Windows partition by `system/cheip-firmware` | `devices/<codename>/firmware/` (only what is redistributable) |
| Audio | `system/ucm/Lumia 735.conf` | `devices/<codename>/ucm/` |
| Device info | `qcom-msm8226` in pmaports | `devices/<codename>/deviceinfo` or the pmaports device name |
| Status | this file and the README | `devices/<codename>/device.json` |

The shell never checks which device it is on. It reads what the hardware
offers (Wi-Fi, battery, modem, sensors, screen size) at run time. Don't add
device checks to `shell/`; put the difference in the device folder.

## Step by step

### 1. Boot postmarketOS without Cheip OS

Get plain postmarketOS (console UI) booting first, with
[pmbootstrap](https://wiki.postmarketos.org/wiki/Pmbootstrap):

```sh
pmbootstrap init          # pick your device, or the closest SoC
pmbootstrap install --sdcard=/dev/sdX   # or: pmbootstrap flasher flash_rootfs
```

**Lumia:** unlock with WPInternals, then boot BootShim + lk1st from the
Windows boot menu. Build lk1st with your phone's compatible string:

```sh
git clone https://github.com/msm8916-mainline/lk2nd && cd lk2nd
git apply ../cheip-os/lk/cheip-sd.patch     # boot from microSD
make TOOLCHAIN_PREFIX=arm-none-eabi- lk1st-msm8226 \
     LK2ND_COMPATIBLE="microsoft,<codename>" LK2ND_DTB_HINT="<dtb name>"
```

Windows Phone UEFI parks CPU 1 to 3. `kernel/0001-ARM-qcom-Lumia-parking-protocol.patch`
wakes them; take the mailbox addresses from your phone's ACPI MADT.

**Android:** flash or `fastboot boot` the pmOS boot image. On Qualcomm
devices supported by lk2nd, lk2nd makes this easier.

Done when: the phone boots and `ssh user@172.16.42.1` works over the USB
cable.

### 2. Bring up the hardware, in this order

1. Display (simple framebuffer first, then the real display driver)
2. Touch
3. USB networking and storage
4. Battery and charging
5. Wi-Fi
6. GPU (`/dev/dri/renderD128`, Mesa)
7. Sensors (rotation, light, proximity)
8. Bluetooth
9. Modem: calls, SMS, mobile data
10. Audio
11. Camera
12. Deep sleep

Write each fix as a kernel patch in `devices/<codename>/kernel/`, numbered,
with a header saying what it does and why. Generic fixes also go to the
upstream mailing lists.

Useful while debugging:

- `pmbootstrap sideload <package>` installs a fresh build without reflashing.
- lk2nd with `LK2ND_RAMOOPS_DEFAULT=1` keeps the last kernel log after a
  crash in `/sys/fs/pstore`.
- A driver that can crash the boot goes in behind a module parameter, off by
  default (see `bringup` in `kernel/0008-ASoC-codecs-add-WCD9306.patch`).

### 3. Add Cheip OS

```sh
mkdir -p "$(pmbootstrap config aports)/cheip"
cp -r packaging/cheip-shell packaging/postmarketos-ui-cheip "$(pmbootstrap config aports)/cheip/"
git archive --format=tar.gz --prefix="cheip-os-$(cat RELEASE)/" \
    -o "$(pmbootstrap config aports)/cheip/cheip-shell/cheip-os-$(cat RELEASE).tar.gz" HEAD
pmbootstrap checksum cheip-shell postmarketos-ui-cheip
pmbootstrap config ui cheip
pmbootstrap install --zap
```

`.github/workflows/release.yml` does the same and is the reference when
something differs. armv7 is built today; aarch64 needs its own build job,
which is welcome as a pull request.

Done when: the phone starts into the Cheip OS lock screen.

### 4. Fill in `device.json`

```json
{
  "name": "Lumia 640",
  "codename": "microsoft-dempsey",
  "arch": "armv7",
  "pmos_device": "qcom-msm8226",
  "status": "port",
  "maintainer": "your-github-name",
  "works": ["display", "touch", "wifi", "charging", "gpu"],
  "missing": ["audio", "modem", "camera", "suspend"],
  "install": "sd"
}
```

`python3 tools/device_check.py devices/<codename>` checks it. Add the
phone's USB names to `site/devices.json` so the installer recognises it.

### 5. Send it

Open a pull request that touches only `devices/<codename>/` (and
`site/devices.json`), with a photo of the phone running Cheip OS and its
report from `http://172.16.42.1/log.txt`.

The owner merges your first pull request. After that you are the
maintainer: your later pull requests that touch only your folder merge
themselves once *Device check* is green. With every release you install it
from the test channel and, if it works, set `"tested"` to its version: that
is what lets your phone move to the stable channel. Details in
[OTA.md](OTA.md).

## Open a device request

No time to port it yourself? Open an issue with the *Device request*
template. The devices people ask for most get done first.
