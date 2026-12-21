#!/bin/sh
# Builds what the Galaxy Tab 3 10.1 Wi-Fi needs besides the shared system:
# the postmarketOS 3.4.34 kernel with the patches in kernel/, the device
# package and the initramfs with the kernel 3.x fixes (build/prepare-aports.sh).
#   build.sh <pmaports-dir> <repo-dir> [odin]
# With "odin" it also installs the image and packs boot.img and system.img
# into cheip-santos10wifi.tar.md5 for the AP slot of Odin. The user's
# password comes from CHEIP_INSTALL_PASSWORD (required for "odin").
# pmbootstrap must be installed and initialised. Contains no vendor files.
set -eu
A=$1 REPO=$2
sh "$REPO/devices/samsung-santos10wifi/build/prepare-aports.sh" "$A" "$REPO"
pmbootstrap config device samsung-santos10wifi
# no sccache for 32-bit x86 in Alpine; the port is archived in pmaports, so
# its firmware package is not on the mirror and is built here
pmbootstrap --no-ccache -y build --arch x86 linux-samsung-santos10wifi device-samsung-santos10wifi \
	firmware-samsung-santos10wifi postmarketos-initramfs

[ "${3:-}" = odin ] || exit 0
: "${CHEIP_INSTALL_PASSWORD:?set CHEIP_INSTALL_PASSWORD to the user password for the image}"
pmbootstrap --no-ccache -y install --no-fde --password "$CHEIP_INSTALL_PASSWORD" \
	--add "cheip-device-samsung-santos10wifi"
OUT=$(mktemp -d)
pmbootstrap export "$OUT"
cd "$OUT"
# Odin writes each file to the partition of the same name in the PIT
cp -L boot.img boot.img.odin && mv boot.img.odin boot.img
img2simg "$(readlink -f samsung-santos10wifi.img)" system.img
tar -H ustar -cf cheip-santos10wifi.tar boot.img system.img
md5sum -t cheip-santos10wifi.tar >> cheip-santos10wifi.tar
mv cheip-santos10wifi.tar "$REPO/cheip-santos10wifi.tar.md5"
echo "$REPO/cheip-santos10wifi.tar.md5"
