#!/bin/sh
# Assemble an Android boot.img for the Huawei Ascend G630-U10.
#
# This is a bring-up tool, not a release build. The default offsets come
# from the G630 TWRP BoardConfig.mk, which was checked into a public device
# tree. Verify them against your own stock boot.img before flashing anything.
#
# Required inputs:
#   KERNEL        mainline zImage
#   INITRAMFS     Cheip/postmarketOS initramfs (Android ramdisk image)
#   CMDLINE       kernel command line, e.g. 'root=UUID=<uuid> rw console=tty0'
#   QCDT or DTB   QCDT is preferred: a Qualcomm dt.img (the G630 TWRP tree
#                 has one). DTB is a single compiled .dtb; it is appended
#                 to the kernel for header v0/v1 or passed as --dtb for v2.
#
# Optional inputs (defaults measured from the G630 TWRP BoardConfig):
#   BASE=0x00000000          BOARD_KERNEL_BASE
#   KERNEL_OFFSET=0x00008000 mkbootimg default
#   RAMDISK_OFFSET=0x02000000 from BOARD_MKBOOTIMG_ARGS
#   TAGS_OFFSET=0x01e00000   from BOARD_MKBOOTIMG_ARGS
#   PAGESIZE=2048            BOARD_KERNEL_PAGESIZE
#   BOARD=huawei-g630-u10    15-byte board name in the boot header
#   HEADER_VERSION=0         Android 4.3 stock boot image header
#   BOARD_CONFIG=path        read the values above from a BoardConfig.mk
#   CHEIP_OUT=<repo>/boot-huawei-g630-u10
#
# Output:
#   $CHEIP_OUT/boot-huawei-g630-u10.img
set -eu

fail() {
    echo "build.sh: $*" >&2
    exit 1
}

DEVICE_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(CDPATH= cd -- "$DEVICE_DIR/../.." && pwd)
MKBOOTIMG="$REPO_ROOT/kernel/mkbootimg.py"

command -v python3 >/dev/null 2>&1 || fail "python3 is not on PATH"
[ -f "$MKBOOTIMG" ] || fail "missing $MKBOOTIMG (run this from a Cheip OS checkout)"

: "${KERNEL:?set KERNEL to the mainline zImage}"
: "${INITRAMFS:?set INITRAMFS to the Cheip/initramfs image}"
: "${CMDLINE:?set CMDLINE, e.g. root=UUID=<rootfs-uuid> rw console=tty0}"

if [ -z "${QCDT:-}" ] && [ -z "${DTB:-}" ]; then
    fail "set QCDT to a Qualcomm dt.img, or DTB to a compiled device tree blob"
fi

BASE=${BASE:-0x00000000}
KERNEL_OFFSET=${KERNEL_OFFSET:-0x00008000}
RAMDISK_OFFSET=${RAMDISK_OFFSET:-0x02000000}
TAGS_OFFSET=${TAGS_OFFSET:-0x01e00000}
PAGESIZE=${PAGESIZE:-2048}
BOARD=${BOARD:-huawei-g630-u10}
HEADER_VERSION=${HEADER_VERSION:-0}
OUT_DIR=${CHEIP_OUT:-$REPO_ROOT/boot-huawei-g630-u10}

# If a BoardConfig.mk is supplied, use it for any value not set explicitly.
if [ -n "${BOARD_CONFIG:-}" ]; then
    [ -f "$BOARD_CONFIG" ] || fail "not a file: BOARD_CONFIG=$BOARD_CONFIG"
    if [ -z "${BASE+x}" ]; then
        v=$(sed -n 's/^[[:space:]]*BOARD_KERNEL_BASE[[:space:]]*:=[[:space:]]*\(0x[0-9a-fA-F]*\).*/\1/p' "$BOARD_CONFIG" | head -1)
        [ -z "$v" ] || BASE=$v
    fi
    if [ -z "${RAMDISK_OFFSET+x}" ]; then
        v=$(sed -n 's/.*--ramdisk_offset[[:space:]]\+\(0x[0-9a-fA-F]*\).*/\1/p' "$BOARD_CONFIG" | head -1)
        [ -z "$v" ] || RAMDISK_OFFSET=$v
    fi
    if [ -z "${TAGS_OFFSET+x}" ]; then
        v=$(sed -n 's/.*--tags_offset[[:space:]]\+\(0x[0-9a-fA-F]*\).*/\1/p' "$BOARD_CONFIG" | head -1)
        [ -z "$v" ] || TAGS_OFFSET=$v
    fi
    if [ -z "${PAGESIZE+x}" ]; then
        v=$(sed -n 's/^[[:space:]]*BOARD_KERNEL_PAGESIZE[[:space:]]*:=[[:space:]]*\([0-9]*\).*/\1/p' "$BOARD_CONFIG" | head -1)
        [ -z "$v" ] || PAGESIZE=$v
    fi
fi

for f in "$KERNEL" "$INITRAMFS"; do
    [ -f "$f" ] || fail "not a file: $f"
done
if [ -n "${QCDT:-}" ]; then
    [ -f "$QCDT" ] || fail "not a file: QCDT=$QCDT"
    [ "$HEADER_VERSION" -eq 0 ] || fail "QCDT images need HEADER_VERSION=0"
fi
if [ -n "${DTB:-}" ]; then
    [ -f "$DTB" ] || fail "not a file: DTB=$DTB"
fi

case "$PAGESIZE" in
    2048|4096|8192|16384) ;;
    *) fail "PAGESIZE must be 2048, 4096, 8192 or 16384" ;;
esac
case "$HEADER_VERSION" in
    0|1|2) ;;
    *) fail "HEADER_VERSION must be 0, 1 or 2 for this boot chain" ;;
esac
[ "${#BOARD}" -le 15 ] || fail "BOARD must be at most 15 characters"

mkdir -p "$OUT_DIR"
KERNEL_IMAGE=$KERNEL

if [ -n "${QCDT:-}" ]; then
    # The stock G630 boot image uses a Qualcomm qcdt DT image.
    KERNEL_IMAGE=$KERNEL
elif [ "$HEADER_VERSION" -eq 2 ]; then
    KERNEL_IMAGE=$KERNEL
else
    # Header v0/v1 without qcdt: append the single DTB to the kernel.
    # The kernel must be built with CONFIG_ARM_APPENDED_DTB.
    KERNEL_IMAGE=$OUT_DIR/zImage-dtb-huawei-g630-u10
    cat "$KERNEL" "$DTB" > "$KERNEL_IMAGE"
fi

set -- \
    --kernel "$KERNEL_IMAGE" \
    --ramdisk "$INITRAMFS" \
    --cmdline "$CMDLINE" \
    --base "$BASE" \
    --kernel_offset "$KERNEL_OFFSET" \
    --ramdisk_offset "$RAMDISK_OFFSET" \
    --tags_offset "$TAGS_OFFSET" \
    --pagesize "$PAGESIZE" \
    --board "$BOARD" \
    --header_version "$HEADER_VERSION" \
    -o "$OUT_DIR/boot-huawei-g630-u10.img"

if [ -n "${QCDT:-}" ]; then
    set -- "$@" --qcdt "$QCDT"
elif [ "$HEADER_VERSION" -eq 2 ]; then
    set -- "$@" --dtb "$DTB"
fi

python3 "$MKBOOTIMG" "$@"

echo "Wrote $OUT_DIR/boot-huawei-g630-u10.img"
if [ -n "${QCDT:-}" ]; then
    echo "Using Qualcomm DT image: $QCDT"
elif [ -z "${DTB:-}" ] || [ "$HEADER_VERSION" -ne 2 ]; then
    echo "Kernel + appended DTB: $KERNEL_IMAGE"
fi
echo "Test it with 'fastboot boot', never flash the boot partition until it works."
