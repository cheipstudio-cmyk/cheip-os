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

# 3. Prefetch the kernel source tarball into pmbootstrap's distfiles cache.
#    GitHub answers 429 to unauthenticated abuild fetches in CI, so we
#    download it here with the runner token when it is available. A cached
#    file makes abuild checksum/build skip the network entirely.
WORK=$($PMB config work)
echo "WORK=[$WORK]" >&2
CACHE="$WORK/cache_distfiles"
mkdir -p "$CACHE"
ls -ld "$CACHE" >&2
touch "$CACHE/.wtest" && echo "cache writable" >&2 && rm -f "$CACHE/.wtest"
TAG=$(sed -n 's/^_tag="\([^"]*\)"/\1/p' "$DEST/$KERN/APKBUILD" | head -n1)
[ -n "$TAG" ] || { echo "could not read _tag from APKBUILD" >&2; exit 1; }
TARBALL="$CACHE/$TAG.tar.gz"
URL="https://github.com/vicentolabs/cheip-os/releases/download/kernel-source/kernel-mt6768-3691632d.tar.gz"
if [ ! -s "$TARBALL" ]; then
  i=0
  until [ -s "$TARBALL" ]; do
    i=$((i + 1))
    if [ "$i" -ge 6 ]; then
      echo "kernel source download failed after $i tries" >&2
      exit 1
    fi
    echo "downloading kernel source (try $i)" >&2
    rm -f "$TARBALL.tmp" "/tmp/ksrc.tmp"
    if [ -n "${GITHUB_TOKEN:-}" ]; then
      curl -fsSL --location-trusted \
        -H "Authorization: Bearer $GITHUB_TOKEN" \
        -o "/tmp/ksrc.tmp" "$URL" || true
      [ -s "/tmp/ksrc.tmp" ] && mv "/tmp/ksrc.tmp" "$TARBALL.tmp"
    else
      curl -fsSL -o "/tmp/ksrc.tmp" "$URL" || true
      [ -s "/tmp/ksrc.tmp" ] && mv "/tmp/ksrc.tmp" "$TARBALL.tmp"
    fi
    if [ -s "$TARBALL.tmp" ]; then
      mv "$TARBALL.tmp" "$TARBALL"
    else
      rm -f "$TARBALL.tmp" "/tmp/ksrc.tmp"
      echo "download failed, retrying in 60s" >&2
      sleep 60
    fi
  done
fi

# 4. Checksum and build. Retry a few times in case of transient errors.
i=0
until $PMB checksum "$KERN" "$DEV"; do
  i=$((i + 1))
  if [ "$i" -ge 5 ]; then
    echo "checksum failed after $i tries" >&2
    exit 1
  fi
  echo "checksum failed (try $i), retrying in 60s" >&2
  sleep 60
done
$PMB -y build --arch aarch64 "$KERN" "$DEV"
