#!/bin/sh
# Puts this device's postmarketOS packages into the aports tree.
#   prepare-aports.sh <pmaports-dir> <repo-dir>
#
# The msm89x7 kernel, SoC and firmware packages come from the Nura pmaports
# fork (gitlab.nura.eco/nura/pmaports, device/testing). They are copied in
# here as vendored files, so nothing is fetched at build time. pmbootstrap is
# not required to reach that fork. Contains no vendor binaries.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
SRC=$(cd "$HERE/.." && pwd)
APORTS=${1:-}
[ -n "$APORTS" ] || APORTS=$(${PMB:-pmbootstrap} config aports)
DEST="$APORTS/device/testing"
mkdir -p "$DEST"

rm -rf "$DEST/device-lenovo-tbx505f"
cp -r "$SRC/device-lenovo-tbx505f" "$DEST/device-lenovo-tbx505f"

for p in linux-postmarketos-qcom-msm89x7 soc-qcom-msm89x7 firmware-qcom-msm89x7; do
	rm -rf "$DEST/$p"
	cp -r "$SRC/pmaports/$p" "$DEST/$p"
done
