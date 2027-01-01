#!/bin/sh
# Copies the OnePlus 5T pmaports packages into a pmbootstrap pmaports clone.
#   prepare-aports.sh <pmaports-dir> <repo-dir>
# Nothing in git contains proprietary firmware blobs: firmware-oneplus-msm8998
# fetches them at build time.
set -eu
PMA="$1"
REPO="$2"
SRC="$REPO/devices/oneplus-dumpling/pmaports"

for pkg in \
	pd-mapper \
	sns-reg \
	linux-postmarketos-qcom-msm8998 \
	soc-qcom-msm8998 \
	firmware-oneplus-msm8998 \
	device-oneplus-dumpling
do
	rm -rf "$PMA/device/archived/$pkg" "$PMA/device/testing/$pkg"
	cp -r "$SRC/$pkg" "$PMA/device/testing/$pkg"
done

# The UI package offers only systemd to pmbootstrap, which then ignores
# "service_manager openrc". This phone runs OpenRC (docs/adr/0003): say so in
# the copy used for the build.
UI="$PMA/cheip/postmarketos-ui-cheip/APKBUILD"
if [ -f "$UI" ]; then
	sed -i '/^options=/s/ *pmb:[a-z]*-systemd//g' "$UI"
fi
