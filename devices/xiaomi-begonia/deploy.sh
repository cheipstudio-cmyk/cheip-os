#!/bin/sh
# Deploy Cheip OS (aarch64) to Xiaomi Redmi Note 8 Pro (xiaomi-begonia) running postmarketOS (systemd).
# Safety: ONLY writes Cheip OS files to the Linux rootfs.
# NEVER overwrites system directory ownership (uses explicit file list + --owner=0 --group=0).
# NEVER touches /boot, bootloader, or other device partitions.
# NEVER disables Plasma Mobile / greetd automatically.
#
# Credits & License (GPL-3.0-or-later):
# - Upstream Cheip OS by Cheip Studio: https://github.com/cheipstudio-cmyk/cheip-os
# - Adapted from devices/xiaomi-beryllium/deploy.sh by sabbirbbs
set -e

HOST="${1:-user@172.16.42.1}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DIST="$ROOT/dist-begonia"

if [ ! -x "$DIST/cheip-shell" ]; then
	echo "Missing $DIST/cheip-shell. Download official cheip-shell-aarch64 or run ./devices/xiaomi-begonia/build.sh first." >&2
	exit 1
fi

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

mkdir -p \
	"$STAGE/usr/bin" \
	"$STAGE/usr/libexec/cheip" \
	"$STAGE/usr/share/xdg-desktop-portal/portals" \
	"$STAGE/usr/share/dbus-1/services" \
	"$STAGE/usr/share/cheip/shots" \
	"$STAGE/usr/share/cheip/www" \
	"$STAGE/usr/lib/udev/rules.d" \
	"$STAGE/usr/lib/systemd/system" \
	"$STAGE/etc/systemd/user" \
	"$STAGE/etc/polkit-1/rules.d" \
	"$STAGE/etc/sudoers.d" \
	"$STAGE/etc/doas.d"

install -m755 "$DIST/cheip-shell" "$STAGE/usr/bin/cheip-shell"
install -m755 "$ROOT/system/cheip-web/cheip-web" "$STAGE/usr/bin/cheip-web"
if [ -x "$DIST/cheip-gpuflip" ]; then
	install -m755 "$DIST/cheip-gpuflip" "$STAGE/usr/libexec/cheip/cheip-gpuflip"
fi
install -m755 "$ROOT/devices/xiaomi-begonia/files/cheip-session-begonia" "$STAGE/usr/libexec/cheip/cheip-session"
install -m755 "$ROOT/devices/xiaomi-begonia/files/cheip-pre-begonia" "$STAGE/usr/libexec/cheip/cheip-pre-begonia"
install -m755 "$ROOT/devices/xiaomi-begonia/files/cheip-helper-begonia" "$STAGE/usr/libexec/cheip/cheip-helper"
install -m755 "$ROOT/system/cheip-helper" "$STAGE/usr/libexec/cheip/cheip-helper-core"
install -m755 "$ROOT/devices/xiaomi-begonia/files/cheip-ir" "$STAGE/usr/libexec/cheip/cheip-ir"
install -m644 "$ROOT/devices/xiaomi-begonia/files/ir-codes.json" "$STAGE/usr/share/cheip/ir-codes.json"
install -m755 "$ROOT/devices/xiaomi-begonia/files/cheip-usb-begonia" "$STAGE/usr/libexec/cheip/cheip-usb"

install -m755 "$ROOT/system/portal/cheip-portal" "$STAGE/usr/libexec/cheip/cheip-portal"
install -m644 "$ROOT/system/portal/cheip.portal" "$STAGE/usr/share/xdg-desktop-portal/portals/cheip.portal"
install -m644 "$ROOT/system/portal/cheip-portals.conf" "$STAGE/usr/share/xdg-desktop-portal/cheip-portals.conf"
install -m644 "$ROOT/system/portal/org.freedesktop.impl.portal.desktop.cheip.service" "$STAGE/usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.cheip.service"

for f in "$ROOT"/system/shots/*.jpg; do
	[ -e "$f" ] && install -m644 "$f" "$STAGE/usr/share/cheip/shots/$(basename "$f")"
done
install -m644 "$ROOT/system/www/index.html" "$STAGE/usr/share/cheip/www/index.html"

install -m644 "$ROOT/devices/xiaomi-begonia/files/90-cheip-begonia.rules" "$STAGE/usr/lib/udev/rules.d/90-cheip-begonia.rules"
install -m644 "$ROOT/devices/xiaomi-begonia/files/cheip-shell.service" "$STAGE/usr/lib/systemd/system/cheip-shell.service"
install -m644 "$ROOT/devices/xiaomi-begonia/files/waydroid-container.service" "$STAGE/usr/lib/systemd/system/waydroid-container.service"
install -m644 "$ROOT/devices/xiaomi-begonia/files/xdg-desktop-portal.service" "$STAGE/etc/systemd/user/xdg-desktop-portal.service"
install -m644 "$ROOT/devices/xiaomi-begonia/files/xdg-desktop-portal-gtk.service" "$STAGE/etc/systemd/user/xdg-desktop-portal-gtk.service"
install -m644 "$ROOT/devices/xiaomi-begonia/files/50-cheip-sensors.rules" "$STAGE/etc/polkit-1/rules.d/50-cheip-sensors.rules"
install -m644 "$ROOT/devices/xiaomi-begonia/files/50-cheip-network.rules" "$STAGE/etc/polkit-1/rules.d/50-cheip-network.rules"
mkdir -p "$STAGE/etc/nftables.d"
install -m644 "$ROOT/devices/xiaomi-begonia/files/52_waydroid.nft" "$STAGE/etc/nftables.d/52_waydroid.nft"
install -m440 "$ROOT/devices/xiaomi-begonia/files/cheip-sudoers" "$STAGE/etc/sudoers.d/cheip"
install -m644 "$ROOT/devices/xiaomi-begonia/files/cheip.doas.conf" "$STAGE/etc/doas.d/cheip.conf"

echo "Deploying staged Cheip OS files to $HOST (Linux rootfs only; Plasma Mobile / greetd left enabled)..."
(cd "$STAGE" && find . -type f -print0 | tar --null -T - --owner=0 --group=0 -cf -) \
	| ssh "$HOST" 'sudo mkdir -p /usr/libexec/cheip /usr/share/cheip/shots /usr/share/cheip/www /usr/share/xdg-desktop-portal/portals /usr/share/dbus-1/services /usr/lib/udev/rules.d /usr/lib/systemd/system /etc/systemd/user /etc/polkit-1/rules.d /etc/sudoers.d /etc/doas.d && sudo rm -rf /etc/systemd/user/xdg-desktop-portal.service.d && sudo tar -C / -xpf - && sudo chmod 0440 /etc/sudoers.d/cheip && sudo chmod 0644 /etc/doas.d/cheip.conf && sudo udevadm control --reload-rules && sudo systemctl daemon-reload && echo "DEPLOY_OK"'

echo "Note: /boot, bootloader, and greetd/Plasma Mobile were NOT modified."
echo "When ready to test manually on $HOST:"
echo "  sudo loginctl enable-linger user"
echo "  sudo systemctl stop greetd.service && sudo systemctl start cheip-shell.service"
