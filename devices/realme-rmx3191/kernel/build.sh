#!/usr/bin/env bash
# Build a reference MT6768 mainline kernel tree with local RMX3191 patches.
# This is a compile test, NOT an RMX3191 boot image.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
WORK_DIR="${WORK_DIR:-${SCRIPT_DIR}/.work}"
KERNEL_SRC="${KERNEL_SRC:-${WORK_DIR}/linux}"
KERNEL_OUT="${KERNEL_OUT:-${WORK_DIR}/out}"
KERNEL_REPO="${KERNEL_REPO:-https://github.com/mt6768-mainline/linux.git}"
KERNEL_REF="${KERNEL_REF:-cleanup}"
JOBS="${JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2)}"
ARCH="${ARCH:-arm64}"
CROSS_COMPILE="${CROSS_COMPILE:-aarch64-linux-gnu-}"
LLVM="${LLVM:-0}"

for tool in git make; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "Missing required tool: $tool" >&2
        exit 1
    }
done

if [[ ! -d "$KERNEL_SRC/.git" ]]; then
    mkdir -p "$WORK_DIR"
    git clone --filter=blob:none --depth=1 --branch "$KERNEL_REF" \
        "$KERNEL_REPO" "$KERNEL_SRC"
else
    git -C "$KERNEL_SRC" fetch --depth=1 origin "$KERNEL_REF"
    git -C "$KERNEL_SRC" reset --hard FETCH_HEAD
    git -C "$KERNEL_SRC" clean -fd
fi

if [[ "$LLVM" == "1" ]]; then
    command -v clang >/dev/null 2>&1 || {
        echo "LLVM=1 requested, but clang is not installed." >&2
        exit 1
    }
else
    command -v "${CROSS_COMPILE}gcc" >/dev/null 2>&1 || {
        echo "Missing ${CROSS_COMPILE}gcc. Install an AArch64 cross compiler or set LLVM=1." >&2
        exit 1
    }
fi

shopt -s nullglob
PATCHES=("$SCRIPT_DIR"/patches/*.patch)
for patch in "${PATCHES[@]}"; do
    echo "Applying $(basename "$patch")"
    git -C "$KERNEL_SRC" apply --check "$patch"
    git -C "$KERNEL_SRC" apply "$patch"
done

mkdir -p "$KERNEL_OUT"
echo "Kernel source: $KERNEL_SRC"
echo "Kernel commit: $(git -C "$KERNEL_SRC" rev-parse HEAD)"
echo "Output:        $KERNEL_OUT"
echo "Architecture:  $ARCH"
echo "Toolchain:     LLVM=$LLVM CROSS_COMPILE=$CROSS_COMPILE"

make -C "$KERNEL_SRC" O="$KERNEL_OUT" ARCH="$ARCH" \
    CROSS_COMPILE="$CROSS_COMPILE" LLVM="$LLVM" mt6768_defconfig

make -C "$KERNEL_SRC" O="$KERNEL_OUT" ARCH="$ARCH" \
    CROSS_COMPILE="$CROSS_COMPILE" LLVM="$LLVM" \
    -j"$JOBS" Image.gz dtbs

echo
echo "Reference build completed."
echo "Kernel: $KERNEL_OUT/arch/arm64/boot/Image.gz"
echo "RMX3191 DTB: $KERNEL_OUT/arch/arm64/boot/dts/mediatek/mt6768-realme-rmx3191.dtb"
echo "WARNING: this DTS is an initial skeleton, not boot-tested; do not flash."
