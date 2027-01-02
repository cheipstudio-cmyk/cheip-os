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

As of 2027-01-01, on one phone. [`device.json`](device.json) is the list the
tools read.

| Part | State | Notes |
|---|---|---|
| Display, touch, USB network | Works | |
| GPU | Works | Fixed at 342 MHz, Single-ring GPU, sleeps when idle (patches 0014, 0015) |
| Wi-Fi | Works | Switching it off no longer crashes the modem (patch 0016, 10 of 10 off/on rounds); idle pings lose ~10–20% regardless of `power_save` |
| Battery | Works | bq27541 layout |
| Bluetooth | Works | A headset pairs and connects |
| Flashlight | Works | |
| Sensors | Works | Automatic rotation tested; the others are only detected |
| Headphone jack | Works | Left and right heard through a powered speaker. Plugging in and out is followed, and a plug already in at boot is detected (patch 0022). One earlier session had a silent right channel, likely a loose plug |
| Speaker | Off on purpose | No working driver for the TFA9891 amplifier, and a wrong setup could damage the speaker |
| USB-C headphones | Missing | No USB sound driver, no USB host mode |
| Mobile data | Not usable | `ipa` is blacklisted. With patches 0017 and 0018 it connects and stays up, but about half the pings are lost |
| Calls, SMS | Untested | Calls also need sound |
| Camera | Missing | Patches drafted and compiled, never run on the phone |
| Deep sleep | In testing | s2idle only, nothing starts it yet. With the display driver and the shell running, six 60 s sleeps woken by the RTC alarm and one woken by the power key pass (needs patch 0019) |
| Fingerprint | Missing | No open driver |

### Modem Data Path

`modprobe.blacklist=ipa` on the kernel command line keeps the driver from
loading. ModemManager then finds no modem. Loaded by hand, the phone
registers on LTE, and three separate things showed up:

1. **Sending stops after the first packet.** The driver gives normal channels
   a scheduling weight of 0. With a weight of 1, sending works.
2. **The modem crashes soon after the first reply.** The hardware reads address
   `0x38`, most likely because the driver never says where its header table is.
   With the table set (patch 0018) it no longer crashes; the zeroed test
   area at address 0 is not needed.
3. **Pings are lost.** In the run with byte counters, 4 and 12 of 100 were
   lost, all beyond the modem's own count, with a very weak signal (-118 dBm).
   An earlier run lost 39% and had no counters. At the window (-105 dBm,
   patches 0017 and 0018 only) about half were lost, so a weak signal is not
   the whole cause.

Patches 0017 and 0018 are in the kernel; `ipa` stays blacklisted until the
loss is understood. GPS found a fix in 50 s at the same window, before `ipa`
was loaded.

### Camera

- The camera clock driver leaves out a divider setting, so a sensor would get
  about 300 MHz instead of 24 MHz. Fix and check this before powering a sensor.
- The 6.1 camera driver (`camss`) does not know this chip. The plan is to port
  that support to 6.1, front camera (IMX371) first, not to move the whole phone
  to a newer kernel.

### Deep sleep and GPU

- Turning on `CONFIG_SUSPEND` needs the kernel and all modules from one build.
- Patches 0014 (reset the GPU when it wakes) and 0015 (always reset it after a
  hang) are in. GPU sleep passed two 5 minute tests and a day of normal use
  with no lock-up, so the GPU now sleeps when idle (the always-on udev rule is
  gone).
- Whole-phone sleep (s2idle, tested without the GPU driver): the freezer,
  `devices` and `platform` steps pass, and so does a real 60 s sleep woken by
  the PMIC RTC alarm. Without patch 0019 the USB power domain goes off in the
  noirq step, the gadget fails (`failed to enable ep0out`) and USB networking
  is gone until a restart. Unbinding `dwc3-qcom` in that state hangs the phone.
- With the display driver and the shell running (screen off first), the same
  steps pass: `devices` and `platform` three times each, six real 60 s sleeps
  (three with the GPU forced on), and one sleep woken by a short press of the
  power key. Picture and touch work after waking. Without patch 0023 each
  display off logs `Failed to set display off: -22` and `Failed to
  un-initialize panel: -22`: in 6.1 the DSI host is off before the panel
  driver sends its commands. 0023 sends them earlier; with it the log is clean.
- Some off-screen GPU work hangs the GPU even when it is never suspended (seen
  with a small GLES test program, not with the shell). The reset after the hang
  fails (`gpu hw init failed: -22`): only a restart brings it back.
- The CPU runs without frequency scaling, so the fast cores are slow.

## Gotchas

- **`fastboot boot` hangs.** The bootloader accepts the image and stays on the
  fastboot screen. Use `fastboot flash boot` instead.
- **`reboot bootloader` only restarts the phone.** The `reboot` command drops
  the argument. The `reboot` syscall with the argument `bootloader` does reach
  fastboot without touching the buttons.
- **Start `pd-mapper` before `rmtfs`.** The modem boots without `pd-mapper`,
  but it starts its Wi-Fi part (and audio) only once `pd-mapper` answers.
  Alpine does not package it, so it is built here.
- **NetworkManager did not start at boot** because of install order: the device
  package ran `rc-update` before OpenRC was installed (not a boot race). The
  package now depends on `openrc`; keep that dependency.
- **Do not load `ipa` in normal use.** After a stuck send, taking `rmnet_ipa0`
  down hangs the driver and the phone no longer restarts: hold Power.
- **A wrong Fuel Gauge name gives believable nonsense**: 0%, 0 V, -273.1 C and
  "Full" at the same time. Check the register layout before the battery.
- **The Split Packet Bug (`rx_confused`) was never observed on this phone.**
  Patches 0007 to 0009 are preventive, because other phones with this Wi-Fi
  chip hit it (`failed to extract amsdu: -11`).
- **Patch 0016 stops the Wi-Fi Off Crash.** Tested on r12: 10 rounds of Wi-Fi off
  and on, reconnect in 5–7 s, no modem crash. `failed to install key ... -110`
  is still logged at every disconnect and is harmless now.
- **Changing the kernel can break test modules.** The sensor patch changed
  shared modem symbols, and an older `ipa.ko` was refused. Rebuild, never force.
- **The sound card gave the codec too many SLIMbus slots.** `msm8998.c` passed
  14 RX / 17 TX slots; WCD9335 holds 13 / 16, and the extra TX slot overwrote
  the jack fields. Patches 0020 and 0021 fix it (0021 alone stops the card from
  probing). 0022 starts jack detection armed for an insertion.

## Building

```
pmbootstrap init
sh devices/oneplus-dumpling/build.sh
```

This builds the device packages only. The image also needs `cheip-shell`,
`postmarketos-ui-cheip` and `pkg/`, as in the *Port images* workflow.
