# Contributing to Cheip OS

Anyone can help: kernel developers, Rust developers, designers,
translators, and people with an old phone and an afternoon to test.

## Where help is needed most

| Area | State | Start here |
|---|---|---|
| Calls and SMS | missing on the Lumia 735 | modem below |
| Audio | codec found, bring-up crashes | audio below |
| Deep sleep and battery | phone never suspends | power below |
| Camera | no sensor driver in mainline | camera below |
| NFC | not started | NFC below |
| Wireless charging | not shown in the UI | wireless charging below |
| New devices | Lumia 830, 640, 640 XL next | [docs/PORTING.md](docs/PORTING.md) |
| Shell and apps | always | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| Translations | English and Italian today | `tools/site_build.py`, `site/app.js`, `shell/ui` |

## Drivers

Every driver task has two halves: the kernel (in `kernel/` or
`devices/<codename>/kernel/`) and the place where the shell shows it.
You can work on either half alone.

Before starting, open an issue saying what you're taking, so two people
don't do the same work.

An AI coding agent with the phone on USB and the stock firmware at hand
speeds driver work up a lot: see
[Porting with an AI agent](docs/PORTING.md#porting-with-an-ai-agent).

### Modem: calls, SMS, mobile data

- Kernel: the MSM8926 modem runs as a remote processor (`qcom_q6v5_mss`)
  with its firmware from the Windows partition, `rmtfs` for its storage and
  QRTR/QMI to talk to it. The device tree node and the firmware paths are
  what's missing.
- Userspace: ModemManager. If `mmcli -m any` shows the modem, the shell
  already does the rest.
- Shell: `shell/src/modem.rs` (all `mmcli` calls), `shell/src/ctl_comm.rs`
  (Phone and Messages).
- Test: `mmcli -m any`, then a call and an SMS both ways.

### Audio

- Kernel: `kernel/0008-ASoC-codecs-add-WCD9306.patch` drives the WCD9306
  codec on SLIMbus. It loads with bring-up off; turn it on with
  `snd_soc_wcd9306.bringup=1` on the kernel command line. Today the
  bring-up oopses in `slim_do_transfer` (`ctrl->dev` is NULL right after
  "SLIM controller Registered"). The sound card is described in
  `scripts/dtb-lumia.py`, part 6.
- Userspace: ALSA UCM in `system/ucm/`.
- Shell: `shell/src/ctl_audio.rs` (volume, outputs).
- Test: `aplay -l`, then `speaker-test` on the speaker and the headphones.

### Power: deep sleep and battery

- The screen turns off but the phone stays awake, so the battery drains.
  Wanted: the display pipe stopped with the screen off, then working
  `echo mem > /sys/power/state` and wake on power key, calls and alarms.
- Shell: `shell/src/ctl_battery.rs`, screen off in `shell/src/controller.rs`.
- Test: battery percentage after 3 hours with the screen off, and
  `cat /sys/power/wakeup_count` before and after.

### NFC

- Kernel: find the NFC controller in the phone's ACPI tables (DSDT of the
  Windows image) and check for a mainline driver (`nxp-nci`, `pn544`,
  `st-nci`). Add it to the device tree.
- Userspace: `neard`.
- Shell: nothing yet. A Settings switch and reading tags are the first step;
  payments are out of scope.

### Wireless charging

- The receiver usually charges the battery on its own. The work is in
  reporting it: the charger driver or a GPIO tells Linux whether the power
  comes from a pad, and it shows in `/sys/class/power_supply`.
- Shell: `shell/src/ctl_battery.rs` and the battery screen in Settings
  ("Charging wirelessly").
- Test: on a Qi pad, `cat /sys/class/power_supply/*/uevent`.

### Camera

- Kernel: the CSI/ISP drivers (`qcom-camss`) and a driver for the sensor.
- Userspace: libcamera.
- Shell: the Camera app (`CameraApp` in `shell/ui/apps.slint`) already has the screen; it needs a
  stream.

## Getting logs from a phone

- With the phone on USB, a full report is rebuilt every 20 seconds at
  `http://172.16.42.1/log.txt` (`system/cheip-report`).
- SSH over the same cable: `ssh user@172.16.42.1`.
- The last crash: `/sys/fs/pstore` after a restart.

Attach the report to issues and pull requests that touch hardware.

## Working on the shell

```sh
cd shell
cargo run                                                  # 360x640 window
cargo test --no-default-features --features screens --lib  # tests
cargo run --release --no-default-features --features screens --bin cheip-screens -- ../screens
```

The last command renders every screen to PNG. Pull requests that change
the UI include the before and after screenshots.

Rules for the shell:

- No device checks. Read what the hardware offers at run time.
- Anything needing root goes through `system/cheip-helper` and nothing else.
- It has to stay fast on 1 GB of RAM: no new background services, no
  polling under one second.

## Pull requests

1. One topic per pull request.
2. Kernel changes as numbered patch files with a header (what, why, how
   tested), not edits to a kernel tree.
3. Say how you tested: on which device, which version (Settings, About phone),
   and what you saw.
4. By sending a pull request you agree to license it under GPL-3.0-or-later.

Releases, the stable channel and the signing key stay with the project
owner. How updates reach phones is in [docs/OTA.md](docs/OTA.md).

## Questions

Open an issue, or write to cheipstudio@gmail.com.
