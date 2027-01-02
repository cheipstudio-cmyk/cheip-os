#!/bin/sh
# Builds the postmarketOS side of the Lenovo Tab M10 HD (TB-X505F) port:
# the device package and the mainline msm89x7 kernel it depends on.
#   build.sh <pmaports-dir> <repo-dir>
#
# The Port images workflow runs it after the Cheip OS packages step, then
# installs and exports boot.img and the rootfs. Nothing here contains vendor
# files; the kernel source is the public msm89x7-mainline/linux tree.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
APORTS=${1:-}
REPO=${2:-$ROOT}
PMB=${PMB:-pmbootstrap}
[ -n "$APORTS" ] || APORTS=$($PMB config aports)

sh "$HERE/build/prepare-aports.sh" "$APORTS" "$REPO"

KERN=linux-postmarketos-qcom-msm89x7
CODENAME=lenovo-tbx505f
DEV=device-$CODENAME
APKBUILD="$APORTS/device/testing/$KERN/APKBUILD"

# 1. Prefetch the pinned kernel tarball. GitHub answers 429 to archive
#    downloads of this size. Fetch the exact URL the APKBUILD declares, because
#    the sha512 recorded there is over those bytes: /archive/refs/tags/X and
#    /archive/X differ by ~90 MB of gzip output, and a git-archive reproduction
#    differs again, so only the declared URL can pass the check. A cached file
#    with the wrong hash is dropped and pmbootstrap downloads it the normal way.
WORK=$($PMB config work)
CACHE="$WORK/cache_distfiles"
mkdir -p "$CACHE"
PKGVER=$(sed -n 's/^pkgver=//p' "$APKBUILD" | head -n1)
PKGREL=$(sed -n 's/^pkgrel=//p' "$APKBUILD" | head -n1)
# The tarball is the fork's own tag (_tag in the APKBUILD): it does not move
# when a local patch bumps pkgrel
TAGSUF=$(sed -n 's/^_tag="\$pkgver-//p' "$APKBUILD" | head -n1 | tr -d '"')
TAG="$PKGVER-${TAGSUF:-r$PKGREL}"
TARBALL="$CACHE/$KERN-v$TAG.tar.gz"
WANT=$(awk -v f="$KERN-v$TAG.tar.gz" '$2==f {print $1}' "$APKBUILD" | head -n1)
URL="https://github.com/msm89x7-mainline/linux"

good() { [ -s "$1" ] && [ "$(sha512sum "$1" | awk '{print $1}')" = "$2" ]; }

if [ -n "$WANT" ] && ! good "$TARBALL" "$WANT"; then
	rm -f "$TARBALL"
	curl -fsSL --retry 4 --retry-delay 10 -o "$TARBALL" \
		"$URL/archive/v$TAG.tar.gz" || rm -f "$TARBALL"
	if good "$TARBALL" "$WANT"; then
		echo "prefetched $KERN v$TAG" >&2
	else
		echo "prefetch failed or hash mismatch, pmbootstrap will download it" >&2
		rm -f "$TARBALL"
	fi
fi

# 2. Device and kernel packages. "config device" takes the codename, not the
#    package name - passing device-<codename> here makes the later
#    "pmbootstrap install" fail with "Device 'device-...' not found".
$PMB config device "$CODENAME"
$PMB checksum "$KERN" "$DEV"
$PMB -y build --arch aarch64 "$KERN" "$DEV"
