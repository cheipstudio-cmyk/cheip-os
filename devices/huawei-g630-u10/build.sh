#!/bin/sh
# Best-effort, NON-BOOTABLE port candidate for Huawei Ascend G630-U10.
# This script never writes binary artifacts; it only reports blockers.
set -eu

DEVICE_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$DEVICE_DIR/../.." && pwd)"
MODE="${1:-${MODE:-preflight}}"
CHEIP_OUT="${CHEIP_OUT:-$REPO_ROOT/boot-msm8610-g630-u10}"

case "$MODE" in
  artifact)
    printf '%s\n' "error: MODE=artifact: no bootable artifact can be produced for huawei-g630-u10 (MSM8610 has no mainline kernel, DRM/KMS, boot chain or verified unlock). Nothing was written to $CHEIP_OUT." >&2
    exit 1
    ;;
  preflight) ;;
  *)
    printf 'error: unknown mode %s (use preflight or artifact)\n' "$MODE" >&2
    exit 2
    ;;
esac

cat <<EOF
huawei-g630-u10: preflight (non-bootable port candidate, status=port)
  device:  $DEVICE_DIR
  repo:    $REPO_ROOT
  output:  $CHEIP_OUT (unused; no binary artifacts are written)
  blockers:
    1. MSM8610: no device tree in torvalds/linux arch/arm/boot/dts/qcom
    2. No postmarketOS pmaports device package (intended: qcom-msm8610-g630-u10)
    3. No lk2nd support for msm8610
    4. No verified bootloader unlock path (Huawei ended unlock codes 2018-07-25)
    5. Cheip OS requires mainline DRM/KMS + Mesa; this SoC has neither
  result: no kernel, no boot chain, no image, no install path. Nothing verified on hardware.
EOF
exit 0
