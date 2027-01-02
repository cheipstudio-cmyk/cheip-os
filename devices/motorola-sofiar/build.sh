#!/bin/sh
# Local lab build only. The standard pmbootstrap pipeline cannot supply these inputs.
set -eu
if [ "$#" -ne 5 ]; then
    echo "Usage: $0 header Image.gz dtb donor-ramdisk-dir output.img" >&2
    exit 2
fi
exec python3 "$(dirname "$0")/lab/pack-boot.py" "$@"
