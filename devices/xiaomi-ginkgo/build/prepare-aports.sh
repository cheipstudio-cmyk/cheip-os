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
cp "$DEV"/kernel/000[1-4]-*.patch \
	"$PMA/device/testing/linux-postmarketos-qcom-sm6125/"

# Set both device and ui=cheip (OpenRC / edge channel) before creating chroot_native,
# otherwise pmbootstrap init's default UI selects systemd-edge and fails later.
pmbootstrap config auto_zap_misconfigured_chroots yes
pmbootstrap config device xiaomi-ginkgo
pmbootstrap config ui cheip
pmbootstrap -y zap
pmbootstrap checksum device-xiaomi-ginkgo linux-postmarketos-qcom-sm6125
echo "prepared: xiaomi-ginkgo in $PMA/device/testing"
