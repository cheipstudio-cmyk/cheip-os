# Motorola Moto G8 Power (sofiar)

Experimental device port for [#561](https://github.com/cheipstudio-cmyk/cheip-os/issues/561).
The original prototype boots Cheip OS 0.6.46 on one unlocked XT2041-family
handset with Snapdragon 665 (SM6125, trinket). The exact regional suffix is
unverified. Other Moto G8 and G Power variants are outside the test scope.

**Credits.** OpenAI Codex (ChatGPT) implemented the port under the direction
of @chunmingdrone, including the kernel adaptations, boot scripts, hardware
service integration and diagnostics. @chunmingdrone supplied the phone,
tested it in person and reported the failures below.

## Hardware report

| Area | Observations on the original handset |
| --- | --- |
| Display and touch | 1080 × 2300 Tianma panel via DRM/KMS and Slint software rendering. FocalTech FT8756 touch responds. GPU acceleration is unverified. |
| Wi-Fi | NetworkManager scans and connects. Web pages loaded. Switching between arbitrary networks needs more testing. |
| Audio | Speaker playback works via PulseAudio. Microphone and call audio untested. |
| Bluetooth | **Unreliable.** BlueZ discovered nearby devices and registered audio profiles. Pairing and connections have been intermittent. The kernel logged ACL packets for unknown handle 3804. Cause unconfirmed. |
| Browser | **Crashes during use.** The owner saw the browser close unexpectedly. An earlier Firefox ESR bridge also exited in the background. No confirmed cause or fix. |
| Power | Power off blanks the backlight. Suspend, battery reporting and charging management need testing. |
| Other | The prototype also used McBopomofo for Traditional Chinese input. That shell change is separate. Calls, mobile data, GPS and camera are unverified. |

## Architecture and limits

This is a downstream experiment. The device kernel boots a Droidian 101 host
for hardware services. Cheip runs in a separate Alpine arm64 filesystem with
a private mount namespace and shares the host kernel, D-Bus and PulseAudio.
The helper sockets in lab/runtime implement a subset of the menu commands.
The H4 radio service retains the UART clock, so idle power needs measurement.
There is no verified postmarketOS target, OTA path or standalone installer.
Do not add this to the release image matrix yet.

The lab scripts use generic guest paths and omit the prototype's USB status
endpoint and device-specific identifiers. They have passed offline checks
only. The on-device results above predate this repack. No boot images,
proprietary firmware, signing keys or user files are included.

## Build

1. Start from [Motorola kernel-msm](https://github.com/MotorolaMobilityLLC/kernel-msm/tree/38fff7664a2078f7b89fb81e61dc538b7d8c76be)
   at commit `38fff7664a2078f7b89fb81e61dc538b7d8c76be`. Apply both numbered
   kernel patches in order with `git apply`. Merge kernel/config-additions
   into the matching working sofiar Linux configuration. The prototype used
   Clang and LLD 14, ARCH=arm64 and LOCALVERSION=+ (4.14.180-perf+).
   Keep module signature enforcement. Match the sensor, touch and WLAN
   module ABI and trusted public certificates, or rebuild and sign your own.
2. Use a trusted, matching sofiar Linux donor. The packer expects an Android
   v2 header page with the software graphics and permanent install flags,
   a gzip arm64 kernel, matching DTB and the unpacked donor ramdisk.
   See lab/pack-boot.py for the exact helper binaries and module list.
   The original lab header disables SELinux enforcement. Use an isolated
   test phone without personal accounts.
3. In this directory with Python 3, GNU cpio and the above local inputs, run
   `sh build.sh header Image.gz dtb donor-ramdisk boot-sofiar.img`.
   This assembles a boot image only. The helper binaries, host and guest
   still need independent preparation. The normal pmbootstrap workflow
   cannot build this prototype from the repository alone.

## Install

**RAM trial only on an already prepared test phone.** Stop on stock Android.
Keep backups of the boot partition and both original filesystems off-device.
Confirm recovery access first. The trial writes to the staged filesystems
and changes host service configuration. Use disposable copies.

1. Confirm a single device, Fastboot product `sofiar`, active slot `a`
   and adequate retry count with `fastboot getvar slot-retry-count:a`.
   Boot success marking remains unresolved. Repeated boots can exhaust
   retries. Stop if the count is low or the layout differs.
2. Verify the reference RPES31.Q4U-47-35-12 firmware layout in recovery.
   The scripts expect mmcblk0p79 super with ext4 vendor at sector 2590920
   (512-byte sectors), p80 directly mountable F2FS userdata, p35 firmware,
   p48 persist and p67 bluetooth_a. The target supplies its own radio
   address and calibration. Never copy another handset's identifiers.
3. Prepare an 8 GiB ext4 Droidian host with droidian UID/GID 32011, systemd,
   Python 3, util-linux, libdrm, NetworkManager, BlueZ, rfkill, PulseAudio
   with Bluetooth support, working audio routing and the matching Android
   runtime at `/var/lib/lxc/android/android-rootfs.img` for cnss-daemon.
   Prepare a 1792 MiB ext4 Alpine guest with Cheip, its runtime dependencies,
   Python 3, dbus-run-session, the cheip account and writable private home
   (UID/GID 32011). Put `sofiar-cheip-v1` in the guest's
   `/etc/sofiar-review`. The guest needs the paths used by lab/runtime/desktop.
4. From trusted recovery, stage the files under a new directory at the
   actual F2FS root. Use private permissions, check hashes against the
   workstation copies, and write the marker last. Sync and unmount.

       sofiar-lab/host/rootfs.img   8589934592 bytes
       sofiar-lab/cheip.ext4        1879048192 bytes
       sofiar-lab/host/.layout      one line containing sofiar-hybrid-v1

5. Recheck product and slot, then run `fastboot boot boot-sofiar.img`.
   Never flash these filesystems to partitions. Check touch, Wi-Fi,
   speaker playback, Bluetooth pairing and browser stability separately.

**Recovery.** Reboot into the existing boot image. If stalled, hold Power
and Volume Down to reach Fastboot and select Start. The RAM trial has
no automatic return timer. Keep the original boot image and slot B intact.

## Offline checks

Run `python3 tools/device_check.py devices/motorola-sofiar` from the repository
root and `python3 lab/test_helpers.py` from this folder. The helper tests use
local socket pairs and mocked commands. They cannot verify the hardware.
