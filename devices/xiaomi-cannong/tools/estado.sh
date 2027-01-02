#!/usr/bin/env bash
# Estado del telefono: Android (ADB, Magisk, root) y fastboot. Solo lectura.
# Uso: bash tools/estado.sh
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
BASE="$(cd "$REPO/.." && pwd)"
find_tool() {
  local n="$1" c
  for c in "$BASE/tools/platform-tools/$n.exe" "$BASE/tools/platform-tools/$n" "$(command -v "$n" 2>/dev/null || true)"; do
    if [ -n "$c" ] && [ -x "$c" ]; then echo "$c"; return 0; fi
  done
  return 1
}
ADB="${ADB:-$(find_tool adb || true)}"
FB="${FB:-$(find_tool fastboot || true)}"
[ -n "$ADB" ] || { echo "ERROR: no encuentro adb. Define ADB=/ruta/adb"; exit 1; }
echo "adb: $ADB"

SERIAL="$("$ADB" devices 2>/dev/null | tr -d '\r' | awk 'NR>1 && $2=="device" {print $1; exit}')"
if [ -n "$SERIAL" ]; then
  echo "Android: $SERIAL"
  echo "  modelo:       $("$ADB" -s "$SERIAL" shell getprop ro.product.model | tr -d '\r')"
  echo "  device:       $("$ADB" -s "$SERIAL" shell getprop ro.product.device | tr -d '\r')"
  echo "  build:        $("$ADB" -s "$SERIAL" shell getprop ro.build.display.id | tr -d '\r')"
  echo "  android:      $("$ADB" -s "$SERIAL" shell getprop ro.build.version.release | tr -d '\r')"
  echo "  flash.locked: $("$ADB" -s "$SERIAL" shell getprop ro.boot.flash.locked | tr -d '\r')"
  echo "  magisk:       $("$ADB" -s "$SERIAL" shell "su -c magisk -v" 2>/dev/null | tr -d '\r')"
  echo "  root:         $("$ADB" -s "$SERIAL" shell "su -c id" 2>/dev/null | tr -d '\r')"
else
  echo "Android: no (ningun dispositivo en modo adb)"
fi

if [ -n "$FB" ]; then
  echo "fastboot: $FB"
  echo "  dispositivos: $("$FB" devices 2>/dev/null | tr -d '\r' | tr '\n' ';')"
else
  echo "fastboot: no encontrado"
fi
