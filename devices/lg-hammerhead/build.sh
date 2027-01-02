#!/bin/sh
# Builds the Nexus 5 kernel (linux-postmarketos-qcom-msm8974 with kernel/
# patches and config additions) and the device package in pkg/.
#   build.sh <pmaports-dir> <repo-dir>
# pmbootstrap must be installed and initialized (device lg-hammerhead).
# Nothing here contains vendor files.
set -eu
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PMA=${1:-$(pmbootstrap config aports)}
REPO=${2:-$(CDPATH= cd -- "$HERE/../.." && pwd)}
sh "$HERE/build/prepare-aports.sh" "$PMA" "$REPO"
pmbootstrap config device lg-hammerhead
pmbootstrap checksum linux-postmarketos-qcom-msm8974 cheip-device-lg-hammerhead
pmbootstrap -y build --force --arch armv7 linux-postmarketos-qcom-msm8974 cheip-device-lg-hammerhead
