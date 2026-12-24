#!/bin/sh
# Builds the OnePlus Nord 2 5G (oneplus-denniz) kernel and postmarketOS
# device package with pmbootstrap.
#
# Usage: build.sh [pmaports-dir]
# Run from the cheip-os checkout after pmbootstrap init (device oneplus-denniz).
# The release workflow passes the pmaports directory as the first argument.
#
# Optional: DENNIZ_FIRMWARE_DIR points at the untracked directory with the
# stock connsys firmware blobs (BT_FW.cfg, WIFI_RAM_CODE_soc3_0_1a_1.bin,
# soc3_0_*.bin, conninfra.cfg, wifi_20831.cfg, txpowerctrl_20831.cfg). When
# set, a local firmware-oneplus-denniz package is added; those vendor blobs
# are never committed to the repository.
set -eu
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PMB=${PMB:-pmbootstrap}
APORTS=${1:-$($PMB config aports)}
TESTING="$APORTS/device/testing"

mkdir -p "$TESTING"
rm -rf "$TESTING/device-oneplus-denniz" "$TESTING/linux-postmarketos-mediatek-mt6893"
cp -r "$HERE/device-oneplus-denniz" "$TESTING/"
mkdir -p "$TESTING/linux-postmarketos-mediatek-mt6893"
cp "$HERE/kernel/APKBUILD" "$HERE"/kernel/config-* \
	"$HERE"/kernel/[0-9][0-9][0-9][0-9]-*.patch \
	"$TESTING/linux-postmarketos-mediatek-mt6893/"

if [ -n "${DENNIZ_FIRMWARE_DIR:-}" ]; then
	[ -d "$DENNIZ_FIRMWARE_DIR" ] || {
		echo "build.sh: DENNIZ_FIRMWARE_DIR not a directory: $DENNIZ_FIRMWARE_DIR" >&2
		exit 1
	}
	F="$TESTING/firmware-oneplus-denniz"
	rm -rf "$F"
	mkdir -p "$F"
	cp "$DENNIZ_FIRMWARE_DIR"/* "$F"/
	cat > "$F/APKBUILD" <<'PKG'
# Local-only package: MT6893 connsys firmware extracted from the phone's stock
# vendor partition. Not part of the cheip-os repository.
pkgname=firmware-oneplus-denniz
pkgver=1
pkgrel=0
pkgdesc="MT6893 connsys firmware for OnePlus Nord 2 5G (local stock extraction)"
url="https://github.com/cheipstudio-cmyk/cheip-os"
arch="aarch64"
license="proprietary"
options="!check !strip !archcheck"
source="
	BT_FW.cfg
	WIFI_RAM_CODE_soc3_0_1a_1.bin
	conninfra.cfg
	soc3_0_patch_wmmcu_1a_1_hdr.bin
	soc3_0_ram_bt_1a_1_hdr.bin
	soc3_0_ram_mcu_1a_1_hdr.bin
	soc3_0_ram_wifi_1a_1_hdr.bin
	soc3_0_ram_wmmcu_1a_1_hdr.bin
	txpowerctrl_20831.cfg
	wifi_20831.cfg
"

package() {
	mkdir -p "$pkgdir"/usr/lib/firmware/postmarketos
	for f in BT_FW.cfg WIFI_RAM_CODE_soc3_0_1a_1.bin \
		soc3_0_patch_wmmcu_1a_1_hdr.bin soc3_0_ram_bt_1a_1_hdr.bin \
		soc3_0_ram_mcu_1a_1_hdr.bin soc3_0_ram_wifi_1a_1_hdr.bin \
		soc3_0_ram_wmmcu_1a_1_hdr.bin wifi_20831.cfg; do
		install -Dm644 "$srcdir/$f" "$pkgdir"/usr/lib/firmware/postmarketos/"$f"
	done
	install -Dm644 "$srcdir/txpowerctrl_20831.cfg" \
		"$pkgdir"/usr/lib/firmware/postmarketos/txpowerctrl.cfg
	install -Dm644 "$srcdir/txpowerctrl_20831.cfg" \
		"$pkgdir"/usr/lib/firmware/postmarketos/txpowerctrl_20831.cfg
	install -Dm644 "$srcdir/wifi_20831.cfg" \
		"$pkgdir"/usr/lib/firmware/postmarketos/wifi.cfg
	install -Dm644 "$srcdir/conninfra.cfg" "$pkgdir"/usr/lib/firmware/conninfra.cfg
	install -Dm644 "$srcdir/conninfra.cfg" \
		"$pkgdir"/usr/lib/firmware/postmarketos/conninfra.cfg
}

sha512sums="SKIP"
PKG
	$PMB checksum firmware-oneplus-denniz
fi

$PMB checksum linux-postmarketos-mediatek-mt6893 device-oneplus-denniz
$PMB build --arch aarch64 linux-postmarketos-mediatek-mt6893 device-oneplus-denniz \
	${DENNIZ_FIRMWARE_DIR:+firmware-oneplus-denniz}
