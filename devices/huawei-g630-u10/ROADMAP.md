# G630-U10 port roadmap

Status is updated after each level finishes. **Done** means the work can be
checked on this host; **Blocked** means it needs a physical phone, a firmware
dump, or a driver that does not exist yet.

Last updated: 2026-12-06

## Level 0 — Feasibility research ✅ DONE

- [x] Identify the device as MSM8610 from vendor sources (spec sheets say MSM8212)
- [x] Confirm no postmarketOS device entry and no `lk2nd` target
- [x] Confirm Huawei ended bootloader unlock codes in July 2018
- [x] Confirm the mainline blocker: MDP3 has no DRM/KMS driver
- [x] Record findings in `README.md` and the research dump

**Definition of done:** a clear yes/no/maybe answer with sources. Answer:
*maybe, with major driver work required*.

## Level 1 — Vendor facts and boot parameters ✅ DONE

- [x] Download public vendor kernel with the exact G630-U10 DTS
- [x] Download G630 TWRP tree with `BoardConfig.mk`, `recovery.fstab` and `dt.img`
- [x] Extract the exact G630-U10 DTB from `dt.img`
- [x] Recover panel, touch, Wi-Fi, sensor, camera, battery and partition values
- [x] Measure boot offsets: base `0x0`, kernel `0x8000`, ramdisk `0x02000000`,
      tags `0x01e00000`, page `2048`, qcdt DT image

**Definition of done:** no hardware value in the port is guessed. See
[`HARDWARE-FACTS.md`](../../../huawei-g630-u10-dump/HARDWARE-FACTS.md).

## Level 2 — Port scaffold and pull request ✅ DONE

- [x] Create `device.json`, `install.json`, `README.md`, `build.sh`
- [x] Create the bring-up and DTS notes
- [x] Pass `tools/device_check.py` and JSON/shell syntax checks
- [x] Smoke-test boot image generation with the real `dt.img`
- [x] Open draft PR #31 with only device-folder changes

**Definition of done:** a reviewable PR that changes only this device folder.

## Level 3 — First-stage mainline device tree ✅ DONE

- [x] Write `dts/qcom-msm8212-huawei-g630-u10.dts` from recovered values
- [x] Enable SoC, memory, eMMC, microSD, USB, PMIC and Synaptics touch
- [x] Deliberately omit display, camera and modem nodes
- [x] Package the DTS as `kernel/0001-arm-dts-qcom-msm8212-add-huawei-g630-u10.patch`
- [x] Verify the patch applies cleanly to the MSM8212 tree
- [x] Add `kernel/config-additions`

**Definition of done:** host-validated DTS patch, not compiled or booted.

## Level 4 — Host build validation ⚠️ PARTIAL

- [x] Device check passes
- [x] Boot image generation tested with qcdt and appended-DTB paths
- [x] Boot header inspector verified against generated images
- [ ] Install `dtc` and compile the first-stage DTS
- [ ] Build the full mainline kernel with the patch applied
- [ ] Verify GitHub *Device check* goes green on PR #31

**Blocked by:** no `dtc` on this Windows host; no cross-toolchain build done.

## Level 5 — Phone-side data collection 🔴 BLOCKED

- [ ] Dump stock `boot.img` from the phone
- [ ] Verify boot offsets against that image
- [ ] Collect `dmesg`, `/proc/device-tree`, `/proc/interrupts`, `lsmod`, `getprop`
- [ ] Collect `/vendor/etc/mixer_paths*.xml` and the `/vendor/firmware` list
- [ ] Identify the actual panel variant (four exist in the vendor DTS)
- [ ] Identify Synaptics vs Goodix touch controller

**Blocked by:** no physical device connected. `collect.sh` is ready to run
when one is available; it never writes to the phone.

## Level 6 — Kernel boots to a USB shell 🔴 BLOCKED

- [ ] Build mainline zImage + DTB
- [ ] `fastboot boot` the image, no flashing
- [ ] Get USB networking and `ssh user@172.16.42.1`
- [ ] Read `dmesg` and fix one issue per boot

**Blocked by:** Level 4 and Level 5.

## Level 7 — Display / MDP3 DRM 🔴 BLOCKED (major work)

- [ ] Write or port a mainline MDP3 DRM/KMS driver for MSM8x12
- [ ] Add the BOE NT35521 panel from the vendor timing data
- [ ] Get `/dev/dri/renderD128` and Mesa freedreno running
- [ ] Confirm the Cheip shell draws

**Blocked by:** upstream driver does not exist. This is the core reason the
device is not a daily-driver port yet.

## Level 8 — Peripherals 🔴 BLOCKED

- [ ] Touch through a mainline Synaptics/Goodix driver
- [ ] Wi-Fi (WCN3620 / `CONFIG_WCN36XX`)
- [ ] Battery and charging (PM8110)
- [ ] Audio (UCM from the vendor mixer paths)
- [ ] Sensors, Bluetooth, camera, modem, deep sleep

**Blocked by:** Level 6 and, for the shell, Level 7.

## Level 9 — Official port status 🔴 BLOCKED

- [ ] Fill `works` in `device.json` as parts come up
- [ ] Set `tested` to a release version after a real install
- [ ] Move `status` from `port` to `preview`, then `ready`
- [ ] Add USB match rules to `site/devices.json` in a separate PR
- [ ] Add a photo and `log.txt` to the promotion PR

**Blocked by:** Levels 6–8.
