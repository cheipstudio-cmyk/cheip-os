# OnePlus 5T (`oneplus-dumpling`) Port

Porting Cheip OS to the OnePlus 5T (`msm8998`) as an experimental device, built in a fork via GitHub Actions and flashed from Windows.

## Language

### Device and images

**Target Device**:
The OnePlus 5T (`oneplus-dumpling`, Snapdragon 835 / `msm8998`, single `boot` partition, UFS storage) used as an experimental port machine rather than a daily driver.
_Avoid_: Phone, daily driver

**Mainline Fork Kernel**:
The community `msm8998-mainline/linux` `mainline/6.1` kernel tree used as the starting point for this port, with the archived postmarketOS `6.0` kernel kept only as a fallback reference.
_Avoid_: Stock kernel, downstream kernel

**Vendor Blobs**:
Proprietary firmware files (GPU, Wi-Fi, modem, DSP) required by hardware on the **Target Device**, fetched during cloud builds and never committed to git.
_Avoid_: Firmware, drivers

**Dump Folder**:
The local directory `../oneplus-dumpling-dump/` outside the repository where backups, logs, and extracted device files are stored.
_Avoid_: Backup folder, repo folder

**Temporary Boot**:
Starting a boot image from RAM with `fastboot boot`, without writing to storage. It has not worked on the **Target Device**, so a **Boot Flash** is used instead.
_Avoid_: Flash, install

**Boot Flash**:
Writing a boot image to the `boot` partition with `fastboot flash boot`, with the previous working image kept in the **Dump Folder** to go back to.
_Avoid_: Temporary boot, install

**OxygenOS Firmware Package**:
The official OxygenOS 10.0.1 full firmware zip for the **Target Device**, kept in the **Dump Folder** for recovery and for extracting the reference boot image and device tree; it is not installed on the phone.
_Avoid_: Stock ROM (when installing), Evolution X

**Original System**:
The Evolution X 11.4.1 installation that was on the **Target Device** before the port. Cheip OS has replaced it in `boot` and `userdata`; the firmware partitions under it were kept.
_Avoid_: Current system, stock Android, OxygenOS

**Console Baseline Image**:
A plain postmarketOS command-line image built first to verify that the **Target Device** boots and is reachable over USB networking, before the Cheip OS graphical interface is enabled.
_Avoid_: Final image, installer image

**Hardware Bring-up Step**:
One item in the agreed bring-up sequence (display, touch, USB, battery, Wi-Fi, GPU, sensors, Bluetooth, audio, modem, camera, deep sleep), skipped if 3 consecutive tests show no progress (except display and USB).
_Avoid_: Feature, milestone

### Hardware and services

**Protection Domain Mapper**:
The `pd-mapper` service that tells the modem and audio processors which firmware parts to start. The modem itself boots without it, but Wi-Fi and the sound card never appear until it answers.
_Avoid_: Modem driver, Wi-Fi driver

**Sensor Registry**:
The sensor settings and calibration of one phone, read from its `persist` partition at every start and served to the **Sensor Processor** by `sns-reg`. It is never committed to git.
_Avoid_: Sensor driver, sensor firmware

**Sensor Processor**:
The separate processor (SLPI) that owns the sensors. It offers them through its Sensor Manager (SMGR) only after the **Sensor Registry** answers; the `qcom_smgr` kernel driver reads them from there.
_Avoid_: Sensor hub, ADSP

**Fuel Gauge**:
The chip that reports battery level, voltage and temperature. On the **Target Device** it uses the bq27541 register layout, not the bq27411 one the **Mainline Fork Kernel** assumed.
_Avoid_: Charger, battery driver

**Modem Data Path**:
The IPA v3.1 hardware and its `ipa` driver, which carry mobile data between Linux and the modem. Wi-Fi and the modem firmware run without it.
_Avoid_: Modem, modem driver

**Single-ring GPU**:
The Adreno 540 limited to one command queue, because switching between queues never completes on the **Target Device**.
_Avoid_: GPU workaround (there is more than one)

**GPU Always-on Rule**:
The udev rule that stopped the GPU from sleeping when idle. It was removed after GPU sleep passed a day of normal use with patches 0014 and 0015. It was separate from the **Single-ring GPU** patch, which stays.
_Avoid_: GPU workaround, performance mode

**Split Packet Bug**:
The `ath10k` fault where the firmware splits one combined packet (A-MSDU) in two and Linux then refuses all received data (`rx_confused`), while Wi-Fi still looks connected.
_Avoid_: Wi-Fi drop, packet loss

**Wi-Fi Off Crash**:
The modem firmware crash that follows switching Wi-Fi off. The modem recovers by itself.
_Avoid_: Split packet bug, modem bug
