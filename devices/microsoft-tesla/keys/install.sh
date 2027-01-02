#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Lumia 830: a lighter touch is enough for the three keys under the screen.
# install.sh [LEFT MID RIGHT]: 40 to 130, lower = lighter; 80 80 80 without numbers.
# Undo: /usr/local/lib/lumia-keys/undo.sh
D=/usr/local/lib/lumia-keys; I=/etc/init.d/lumia-keys; P=$(dirname "$(readlink -f "$0")")
stop() { echo "STOPPED, nothing changed: $*"; exit 1; }
[ "$(id -u)" = 0 ] || stop "run as root"
tr '\0' '\n' < /proc/device-tree/compatible 2>/dev/null | grep -qx 'microsoft,tesla' || stop "this is not a Lumia 830"
[ $# = 0 ] && set -- 80 80 80; [ $# = 3 ] || stop "three levels, or none"
for l in "$@"; do case $l in *[!0-9]*|'') stop "levels are numbers" ;; esac; [ "$l" -ge 40 ] && [ "$l" -le 130 ] || stop "levels from 40 to 130"; done
for c in python3 rc-update rc-service; do command -v $c >/dev/null || stop "missing: $c"; done
[ -e $I ] && ! grep -q '^# lumia-keys:' $I && stop "$I belongs to something else"
# the chip must look as expected before anything is installed; this only reads
python3 "$P/lumia-keys" || stop "no touch keys that I know"
mkdir -p $D && cp "$P/lumia-keys" "$P/undo.sh" $D/ && echo "$*" > $D/levels && chmod 755 $D/lumia-keys $D/undo.sh && cp "$P/lumia-keys.initd" $I && chmod 755 $I &&
	rc-update add lumia-keys default >/dev/null 2>&1 && python3 $D/lumia-keys "$@" && sync && { echo INSTALLED; exit 0; }
sh "$P/undo.sh"; echo "FAILED, taken out again"; exit 1
