#!/bin/sh
# Prepares the Nexus 5 packages inside a pmaports clone.
#   prepare-aports.sh <pmaports-dir> <repo-dir>
# - linux-postmarketos-qcom-msm8974: audio patches appended, config-additions
#   applied, pkgrel raised.
# - cheip-device-lg-hammerhead: copied from pkg/.
# Nothing here contains vendor files.
set -eu
PMA="$1"; REPO="$2"; DEV="$REPO/devices/lg-hammerhead"
K=$(find "$PMA/device" -maxdepth 2 -type d -name linux-postmarketos-qcom-msm8974 | head -n 1)
[ -n "$K" ] || { echo "prepare-aports: linux-postmarketos-qcom-msm8974 not found in $PMA/device" >&2; exit 1; }
A="$K/APKBUILD"
CFG="$K/config-postmarketos-qcom-msm8974.armv7"

cp "$DEV"/kernel/*.patch "$K/"

while IFS= read -r line; do
	case "$line" in ""|\#*) continue ;; esac
	key=${line%%=*}
	sed -i "/^# $key is not set$/d; /^$key=/d" "$CFG"
	echo "$line" >> "$CFG"
done < "$DEV/kernel/config-additions"

PATCHES=$(cd "$DEV/kernel" && ls *.patch | sed 's/^/\t/')
python3 - "$A" "$PATCHES" <<'PY'
import re, sys
a, patches = sys.argv[1], sys.argv[2]
t = open(a).read()
t = re.sub(r'^pkgrel=(\d+)', lambda m: 'pkgrel=%d' % (int(m.group(1)) + 100), t, count=1, flags=re.M)
m = re.search(r'source="([^"]*)"', t, re.S)
if m:
    body = m.group(1)
    add = ''.join('\n' + p for p in patches.splitlines() if p and p not in body)
    if add:
        t = t[:m.start()] + 'source="' + body + add + '"' + t[m.end():]
t = re.sub(r'sha512sums="[^"]*"', 'sha512sums=""', t, flags=re.S)
open(a, "w").write(t)
PY

rm -rf "$PMA/cheip/cheip-device-lg-hammerhead"
mkdir -p "$PMA/cheip/cheip-device-lg-hammerhead"
cp "$DEV"/pkg/* "$PMA/cheip/cheip-device-lg-hammerhead/"
echo "prepared: $K"
grep -n -A6 '^source=' "$A"
