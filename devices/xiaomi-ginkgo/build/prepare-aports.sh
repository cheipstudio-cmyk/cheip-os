#!/bin/sh
# Inject xiaomi-ginkgo device and kernel packages into pmaports before
# building with pmbootstrap.
# Usage: prepare-aports.sh <pmaports-dir> <repo-dir>
set -eu
PMA="$1"; REPO="$2"; DEV="$REPO/devices/xiaomi-ginkgo"

mkdir -p "$PMA/device/testing"
rm -rf "$PMA/device/testing/device-xiaomi-ginkgo" "$PMA/device/testing/linux-postmarketos-qcom-sm6125"
cp -r "$DEV/pmaports/device-xiaomi-ginkgo" "$PMA/device/testing/"
cp -r "$DEV/pmaports/linux-postmarketos-qcom-sm6125" "$PMA/device/testing/"

# Ensure pmbootstrap uses xiaomi-ginkgo (edge/OpenRC) before creating chroot_native,
# avoiding a systemd-edge vs edge chroot mismatch from the default init device.
pmbootstrap config auto_zap_misconfigured_chroots yes
pmbootstrap config device xiaomi-ginkgo
pmbootstrap checksum device-xiaomi-ginkgo linux-postmarketos-qcom-sm6125
echo "prepared: xiaomi-ginkgo in $PMA/device/testing"
