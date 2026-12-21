#!/bin/sh
# Galaxy Tab 3 10.1 Wi-Fi: fix the archived postmarketOS kernel package so
# it builds again. Run by the Port images workflow, or by hand:
#   sh devices/samsung-santos10wifi/build/prepare-aports.sh "$(pmbootstrap config aports)" "$PWD"
#
# - The kernel source repo of the pmOS port (github.com/dpdudek) is gone.
#   The same commit is in github.com/santos10-dev; its tarball has the same
#   sha512 as the one in the APKBUILD.
# - The patches in ../kernel are added to the kernel package (GCC 15).
set -e
A=$1
REPO=${2:-$(cd "$(dirname "$0")/../../.." && pwd)}
K=$(dirname "$(ls "$A"/device/*/linux-samsung-santos10wifi/APKBUILD | head -n 1)")
[ -d "$K" ] || { echo "linux-samsung-santos10wifi not found in $A" >&2; exit 1; }

sed -i 's#https://github.com/dpdudek/#https://github.com/santos10-dev/#' "$K/APKBUILD"

for p in "$REPO"/devices/samsung-santos10wifi/kernel/*.patch; do
	n=$(basename "$p")
	cp "$p" "$K/$n"
	grep -q "^	$n$" "$K/APKBUILD" || sed -i "/^	kernel-use-the-gnu89-standard-explicitly.patch$/a \\	$n" "$K/APKBUILD"
done

pmbootstrap checksum linux-samsung-santos10wifi
grep -n "patch" "$K/APKBUILD" | head -20

# The 3.4 kernel unpacks gzip and lzma initramfs only (RD_GZIP, RD_LZMA),
# while mkinitfs now defaults to zstd: the tablet reboots in a loop at the logo
DI=$(dirname "$(ls "$A"/device/*/device-samsung-santos10wifi/deviceinfo | head -n 1)")
if ! grep -q '^deviceinfo_initfs_compression=' "$DI/deviceinfo"; then
	printf '\n# kernel 3.4: no zstd initramfs\ndeviceinfo_initfs_compression="gzip"\n' >> "$DI/deviceinfo"
fi
pmbootstrap checksum device-samsung-santos10wifi
grep -n "initfs_compression" "$DI/deviceinfo"
