# G630-U10 to-dos

Short actionable list. The fuller level-by-level status is in
[`ROADMAP.md`](ROADMAP.md).

## Finished

- [x] Research hardware and bootloader situation
- [x] Download vendor kernel, TWRP tree and mainline MSM8212 sources
- [x] Recover exact boot offsets and DTB from public sources
- [x] Create the Cheip OS device port scaffold and draft PR #31
- [x] Replace the maintainer placeholder with `mohammadhossein-asadi`
- [x] Write the first-stage mainline DTS and numbered DTS patch
- [x] Verify the patch applies cleanly and device-check passes

## Next on this host

1. [ ] Install a `dtc` binary and compile
       `dts/qcom-msm8212-huawei-g630-u10.dts`.
2. [ ] Build the mainline kernel with
       `kernel/0001-arm-dts-qcom-msm8212-add-huawei-g630-u10.patch`.
3. [ ] Confirm the GitHub *Device check* result on PR #31.

## Needs a physical G630-U10

4. [ ] Run `collect.sh` with the phone in fastboot/adb, keeping all output
       outside the repo. This is read-only; it will not flash or erase.
5. [ ] Compare the dumped `boot.img` offsets with the TWRP-derived values.
6. [ ] RAM-boot the kernel with `fastboot boot`; never flash `boot`.
7. [ ] Get USB networking and read `dmesg`; fix one thing per boot.

## Major open work

8. [ ] Write/port MDP3 DRM/KMS for MSM8x12 — the display blocker.
9. [ ] Bring up touch, Wi-Fi, battery, audio, sensors, camera, modem.
10. [ ] Promote `device.json` from `port` to `preview` and then `ready`.
