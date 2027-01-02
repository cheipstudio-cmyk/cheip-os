#!/usr/bin/env bash
# Reproduces the Xiaomi Redmi Note 9T (cannong) kernel and boot image.
#
#   bash devices/xiaomi-cannong/build.sh [output dir, default out]
#
# Fetches the pinned mt6853-mainline/linux commit, checks its sha512, applies
# the board patches (DTS, simpledrm, J22 panel, LM36273 backlight, FT8720M
# touchscreen) and the cannong config, builds the kernel, builds the
# initramfs from the pinned mt6853-mainline/initramfs commit, and packs
# boot.img with tools/construir-boot.sh.
#
# The FT8720M has no flash and its firmware is not distributed here. Set
# FIRMWARE_DIR to a host directory that contains focaltech_ft8720m.fw (the
# driver requests it at runtime) to append it to the initramfs as
# /usr/lib/firmware/postmarketos/focaltech_ft8720m.fw (the pmOS initramfs sets
# firmware_class.path=/lib/firmware/postmarketos) and also as
# /usr/lib/firmware/focaltech_ft8720m.fw. The file stays outside the repo.
#
# For an image the LK bootloader accepts, set AVB_STOCK_BOOT to a stock
# boot.img of the phone (kept outside the repo): its AVB vbmeta blob and
# footer are copied.  Without AVB_STOCK_BOOT the image is packed without the
# AVB footer and LK will not load it.
#
# Host needs: git, curl, tar, make, aarch64-linux-gnu-gcc, dtc, mkbootimg,
# fdtput, cpio, gzip, sha512sum.  Nothing from a phone is required.
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
OUT=${1:-out}; mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
WORK=${WORK:-$HOME/cannong-build}; mkdir -p "$WORK"; WORK=$(cd "$WORK" && pwd)
JOBS=${JOBS:-$(nproc)}

for t in git curl tar make aarch64-linux-gnu-gcc dtc mkbootimg fdtput cpio gzip sha512sum; do
  command -v "$t" >/dev/null 2>&1 || { echo "missing host tool: $t" >&2; exit 1; }
done

KERNEL_REPO="https://github.com/mt6853-mainline/linux"
KERNEL_COMMIT="43bc14ae190f2fc181113e4f1fd594b937bb24f9"
KERNEL_SHA512="52fd3688577634c16d9f58a698852a0e91f737ee7649519f4a15e3fd642a93cd1377ba5d17aa1a34889ee775a6655c89e56684949e213dafbaa2127670bb90ce"

INITRAMFS_REPO="https://github.com/mt6853-mainline/initramfs"
INITRAMFS_COMMIT="88bd3e7ffa7875ba9d615632632d28484e1e45b3"

echo "== kernel source"
TARBALL="$WORK/linux-$KERNEL_COMMIT.tar.gz"
if [ ! -s "$TARBALL" ] || [ "$(sha512sum "$TARBALL" | awk '{print $1}')" != "$KERNEL_SHA512" ]; then
  rm -f "$TARBALL"
  curl -fL -o "$TARBALL" "$KERNEL_REPO/archive/$KERNEL_COMMIT.tar.gz"
fi
GOT=$(sha512sum "$TARBALL" | awk '{print $1}')
[ "$GOT" = "$KERNEL_SHA512" ] || { echo "sha512 mismatch for kernel tarball" >&2; echo "  expected $KERNEL_SHA512" >&2; echo "  got      $GOT" >&2; exit 1; }
echo "kernel source sha512 OK"

KDIR="$WORK/linux"
rm -rf "$KDIR"
mkdir -p "$KDIR"
tar -xzf "$TARBALL" -C "$KDIR" --strip-components=1

# apply the board DTS patch
(cd "$KDIR" && git init -q && git add -A && git -c user.email=build -c user.name=build commit -q -m base)
for p in "$HERE"/kernel/0001-*.patch "$HERE"/kernel/0002-*.patch \
         "$HERE"/kernel/0003-*.patch "$HERE"/kernel/0004-*.patch \
         "$HERE"/kernel/0005-*.patch "$HERE"/kernel/0006-*.patch \
         "$HERE"/kernel/0007-*.patch; do
  [ -s "$p" ] || { echo "missing kernel patch: $p" >&2; exit 1; }
  git -C "$KDIR" apply "$p"
done

echo "== initramfs source"
IDIR="$WORK/initramfs"
if [ ! -d "$IDIR/.git" ]; then
  git init -q "$IDIR"
  git -C "$IDIR" remote add origin "$INITRAMFS_REPO"
fi
git -C "$IDIR" fetch --depth 1 origin "$INITRAMFS_COMMIT"
git -C "$IDIR" checkout -q -f FETCH_HEAD
[ "$(git -C "$IDIR" rev-parse HEAD)" = "$INITRAMFS_COMMIT" ] || { echo "initramfs checkout failed" >&2; exit 1; }

echo "== build initramfs"
(cd "$IDIR" && CROSS_COMPILE=aarch64-linux-gnu- ./scripts/build.sh)
INITRAMFS_CPIO="$IDIR/initramfs.cpio.gz"
[ -s "$INITRAMFS_CPIO" ] || { echo "initramfs build produced no output" >&2; exit 1; }

if [ -n "${FIRMWARE_DIR:-}" ]; then
  FW="$FIRMWARE_DIR/focaltech_ft8720m.fw"
  [ -s "$FW" ] || { echo "missing firmware: $FW" >&2; exit 1; }
  echo "== initramfs firmware"
  FWD="$WORK/fw-extra"; rm -rf "$FWD"; mkdir -p "$FWD/usr/lib/firmware/postmarketos"
  cp "$FW" "$FWD/usr/lib/firmware/focaltech_ft8720m.fw"
  cp "$FW" "$FWD/usr/lib/firmware/postmarketos/focaltech_ft8720m.fw"
  (cd "$FWD" && printf 'usr/lib/firmware\nusr/lib/firmware/focaltech_ft8720m.fw\nusr/lib/firmware/postmarketos\nusr/lib/firmware/postmarketos/focaltech_ft8720m.fw\n' | \
    cpio -o -H newc --quiet) > "$WORK/fw-extra.cpio"
  gzip -dc "$INITRAMFS_CPIO" > "$WORK/initramfs-base.cpio"
  cat "$WORK/initramfs-base.cpio" "$WORK/fw-extra.cpio" | gzip -9 > "$WORK/initramfs-fw.cpio.gz"
  mv "$WORK/initramfs-fw.cpio.gz" "$INITRAMFS_CPIO"
  rm -f "$WORK/initramfs-base.cpio" "$WORK/fw-extra.cpio"
  echo "appended $FW as /usr/lib/firmware/postmarketos/focaltech_ft8720m.fw and /usr/lib/firmware/focaltech_ft8720m.fw"
fi

echo "== kernel build"
B="$WORK/build"
mkdir -p "$B"
cp "$HERE/kernel/config-xiaomi-cannong.aarch64" "$B/.config"
make -C "$KDIR" O="$B" ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- olddefconfig
make -C "$KDIR" O="$B" ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- -j"$JOBS" Image.gz
make -C "$KDIR" O="$B" ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- -j"$JOBS" \
  mediatek/mt6853-cannong.dtb

DTB="$B/arch/arm64/boot/dts/mediatek/mt6853-cannong.dtb"
KERNEL_IMG="$B/arch/arm64/boot/Image.gz"
[ -s "$KERNEL_IMG" ] && [ -s "$DTB" ] || { echo "kernel build failed" >&2; exit 1; }

echo "== boot image"
KERNEL_OUT="$B" DTB="$DTB" INITRAMFS="$INITRAMFS_CPIO" \
  bash "$HERE/tools/construir-boot.sh" "$OUT/boot.img"

cp "$KERNEL_IMG" "$OUT/Image.gz"
cp "$DTB" "$OUT/mt6853-cannong.dtb"
cp "$INITRAMFS_CPIO" "$OUT/cannong-initramfs.cpio.gz"

echo
echo "Artifacts in $OUT:"
ls -l "$OUT"
sha256sum "$OUT"/* 2>/dev/null || true