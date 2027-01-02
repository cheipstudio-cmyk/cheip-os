#!/bin/sh
# shellcheck shell=busybox
# Run offline fsck on the ext4 root filesystem before the initramfs mounts it.
# Sudden power loss (e.g. an old battery cutting out) leaves the journal and
# orphan list dirty; e2fsck -p applies the safe automatic repairs instead of
# letting the root mount fail. This runs from /hooks-extra, after the nested
# partitions have been mapped and before mount_root_partition.
. ./init_functions.sh
find_root_partition partition
[ -n "$partition" ] || exit 0
type="$(get_partition_type "$partition")"
case "$type" in
	ext*)
		echo "fsck: checking $partition ($type) before mount"
		e2fsck -p "$partition"
		rc=$?
		if [ "$rc" -ge 4 ]; then
			echo "fsck: e2fsck -p returned $rc, attempting automatic repair"
			e2fsck -fy "$partition"
		fi
		;;
esac
exit 0
