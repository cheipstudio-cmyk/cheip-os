#!/bin/sh
# Collect read-only facts from a stock Huawei G630-U10 into the research dump.
#
# This script NEVER writes to the phone: no fastboot flash, no adb push, no
# 'dd of=' on a device block, and no files created in the phone's storage.
# Every command reads from the phone and writes to the host only.
#
# Requirements: adb on PATH, USB debugging enabled, and root via `su` for
# the boot image and the protected /proc and /vendor files. Without root,
# the non-root text files are still collected.
#
# Output defaults to ../../../huawei-g630-u10-dump/phone/ (outside the repo).
# Set DUMP_DIR to override.
set -eu

fail() {
    echo "collect.sh: $*" >&2
    exit 1
}

DEVICE_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(CDPATH= cd -- "$DEVICE_DIR/../.." && pwd)
DUMP_DIR=${DUMP_DIR:-$(CDPATH= cd -- "$REPO_ROOT/.." && pwd)/huawei-g630-u10-dump/phone}

command -v adb >/dev/null 2>&1 || fail "adb is not on PATH"

DEVICES=$(adb devices | sed -n 's/^\([^[:space:]]*\)[[:space:]]*device$/\1/p')
[ -n "$DEVICES" ] || fail "no adb device connected"
[ "$(printf '%s\n' "$DEVICES" | wc -l)" -eq 1 ] || fail "more than one adb device connected"

MODEL=$(adb shell getprop ro.product.model 2>/dev/null | tr -d '\r' || true)
echo "Connected device model: ${MODEL:-unknown}"
case "$MODEL" in
    *G630-U10*) ;;
    *) echo "Warning: this does not look like a G630-U10; check before using the dump." >&2 ;;
esac

if adb shell su -c 'true' >/dev/null 2>&1; then
    ROOT=yes
    echo "Root access: yes"
else
    ROOT=no
    echo "Root access: no (boot.img and protected files will be skipped)"
fi

mkdir -p "$DUMP_DIR"
cd "$DUMP_DIR"

run() {
    name=$1
    shift
    echo "collecting $name"
    "$@" > "$name" 2>"$name.err" || true
}

run props.txt adb shell getprop
run cpuinfo.txt adb shell cat /proc/cpuinfo
run meminfo.txt adb shell cat /proc/meminfo
run partitions.txt adb shell cat /proc/partitions
run mounts.txt adb shell cat /proc/mounts
run loaded-modules.txt adb shell lsmod
run build-prop.txt adb shell cat /system/build.prop

if [ "$ROOT" = yes ]; then
    echo "collecting dmesg.txt"
    adb shell su -c dmesg > dmesg.txt 2>dmesg.txt.err || true

    echo "collecting interrupts.txt"
    adb shell su -c 'cat /proc/interrupts' > interrupts.txt 2>interrupts.txt.err || true

    echo "collecting iomem.txt"
    adb shell su -c 'cat /proc/iomem' > iomem.txt 2>iomem.txt.err || true

    echo "collecting device-tree.txt"
    adb shell su -c 'find /proc/device-tree -type f | sort | while read -r f; do echo "=== $f"; cat "$f"; echo; done' \
        > device-tree.txt 2>device-tree.txt.err || true

    echo "collecting mixer-paths.txt"
    adb shell su -c 'for f in /vendor/etc/mixer_paths*.xml /system/etc/mixer_paths*.xml; do [ -f "$f" ] || continue; echo "=== $f"; cat "$f"; echo; done' \
        > mixer-paths.txt 2>mixer-paths.txt.err || true

    echo "collecting firmware-list.txt"
    adb shell su -c 'find /vendor/firmware /system/etc/firmware -type f 2>/dev/null | sort' \
        > firmware-list.txt 2>firmware-list.txt.err || true

    echo "collecting boot.img (streamed to host, nothing written on the phone)"
    adb shell su -c 'dd if=/dev/block/platform/msm_sdcc.1/by-name/boot 2>/dev/null' \
        > boot.img 2>boot.img.err || true

    if [ -s boot.img ]; then
        magic=$(head -c 8 boot.img || true)
        if [ "$magic" = "ANDROID!" ]; then
            echo "boot.img looks valid ($(wc -c < boot.img) bytes)"
        else
            echo "Warning: boot.img did not start with ANDROID! magic" >&2
        fi
    else
        echo "Warning: boot.img is empty; check the block device path" >&2
    fi
fi

echo "Done. Files are in $DUMP_DIR"
echo "Nothing was written to the phone."
