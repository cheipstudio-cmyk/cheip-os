#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# The touch keys as from the factory again, now and at the next start
[ "$(id -u)" = 0 ] || { echo "run as root"; exit 1; }
D=/usr/local/lib/lumia-keys; I=/etc/init.d/lumia-keys
[ -e $D/lumia-keys ] && python3 $D/lumia-keys 105 105 115
[ -e $I ] && rc-service lumia-keys stop >/dev/null 2>&1	# or a later start would count it as running
rc-update del lumia-keys default >/dev/null 2>&1
grep -qs '^# lumia-keys:' $I && rm -f $I
rm -f $D/lumia-keys $D/levels $D/undo.sh; rmdir $D 2>/dev/null; sync
echo "REMOVED"
