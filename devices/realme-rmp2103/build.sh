#!/bin/sh
# Builds the postmarketOS side of the realme Pad RMP2103 port.
#   build.sh <pmaports-dir> <repo-dir>
#
# - device-realme-rmp2103: deviceinfo + kernel-cmdline.conf (from this folder)
# - linux-realme-rmp2103: mt6768-mainline/linux at the pinned commit, plus
#   kernel/*.patch and kernel/config-realme-rmp2103.aarch64
#
# The Port images workflow runs it after the Cheip OS packages step; the
# device package goes into aports first (the workflow copies it too). Then
# the workflow runs pmbootstrap install, which uses the built kernel package.
# Nothing here contains vendor files.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
APORTS=${1:-}
REPO=${2:-$ROOT}
[ -n "$APORTS" ] || APORTS=$(${PMB:-pmbootstrap} config aports)
PMB=${PMB:-pmbootstrap}

DEV=device-realme-rmp2103
KERN=linux-realme-rmp2103
DEST="$APORTS/device/testing"

# 1. Device package: deviceinfo, kernel-cmdline.conf.
rm -rf "$DEST/$DEV"
cp -r "$HERE/$DEV" "$DEST/$DEV"

# 2. Kernel package: APKBUILD, our config and the numbered patch series.
rm -rf "$DEST/$KERN"
cp -r "$HERE/pmaports/$KERN" "$DEST/$KERN"
cp "$HERE/kernel/config-realme-rmp2103.aarch64" "$DEST/$KERN/"
cp "$HERE"/kernel/*.patch "$DEST/$KERN/"

# GitHub sometimes answers 429 when fetching the kernel source. Wait and retry.
sleep 120
i=0
until $PMB checksum "$KERN" "$DEV"; do
  i=$((i + 1))
  if [ "$i" -ge 10 ]; then
    echo "checksum failed after $i tries" >&2
    exit 1
  fi
  echo "checksum failed (try $i), retrying in 120s" >&2
  sleep 120
done
$PMB -y build --arch aarch64 "$KERN" "$DEV"
