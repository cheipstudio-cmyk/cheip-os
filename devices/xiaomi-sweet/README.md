# Xiaomi Redmi Note 10 Pro (`xiaomi-sweet`): Cheip OS port

**Status: scaffold, not tested on a device yet.** Cheip OS on the Redmi Note 10 Pro
(Snapdragon 732G / SM7150, codename `sweet`, India variant `sweetin`) on top of postmarketOS
and the `sm7150-mainline` kernel.

Started from the Poco F1 port (`xiaomi-beryllium`): same method (postmarketOS first, then the
Cheip OS shell deployed over SSH). Files in `files/` are copies with the names changed; every
hardware-specific line still has to be checked on a real `sweet`.

## Plan (order from docs/PORTING.md)

1. Boot plain postmarketOS (`pmbootstrap init`, vendor `xiaomi`, device `sweet` / generic `qcom-sm7150`), SSH over USB works.
2. Check in order: display, touch, USB, battery, Wi-Fi, GPU (`/dev/dri/renderD128`), sensors, Bluetooth, modem, audio, camera, suspend.
3. `deploy.sh`, run `cheip-shell`, set the screen scale (1080x2400).
4. Fill `works` / `missing` in `device.json`, then open the pull request.

## Known facts (from the upstream sm7150-mainline `sm7150-xiaomi-sweet.dts`)

- Panel Samsung AMS667YR01, touch Goodix GT9896 (I2C7), speaker amps AW88263S, GPU, Wi-Fi, modem and sound card nodes present.
- Nothing above is confirmed working on hardware by this port.

## Safety

Xiaomi anti-rollback: run `fastboot getvar anti` before flashing anything, never flash firmware older than what is on the phone.
