#!/bin/sh
# Builds what the OnePlus 5T needs besides the shared system: the msm8998 6.1
# kernel with its patches, pd-mapper (Wi-Fi needs it), and the SoC, firmware
# and device packages in pmaports/.
#   build.sh [pmaports-dir] [repo-dir]
# pmbootstrap must be installed and initialised.
# Contains no vendor files: firmware-oneplus-msm8998 downloads them while it
# is built (docs/adr/0002).
set -eu
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
APORTS=${1:-$(pmbootstrap config aports)}
REPO=${2:-$(CDPATH= cd -- "$HERE/../.." && pwd)}
PKGS="pd-mapper sns-reg linux-postmarketos-qcom-msm8998 soc-qcom-msm8998 firmware-oneplus-msm8998 device-oneplus-dumpling"

sh "$HERE/build/prepare-aports.sh" "$APORTS" "$REPO"
pmbootstrap config device oneplus-dumpling
# pmbootstrap would pick systemd and compile all of it under QEMU (docs/adr/0003)
pmbootstrap config service_manager openrc

# one at a time, in this order: the later packages depend on the earlier ones
for p in $PKGS; do
	pmbootstrap checksum "$p"
	pmbootstrap -y build --arch aarch64 "$p"
done
