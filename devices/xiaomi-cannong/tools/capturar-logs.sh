#!/usr/bin/env bash
# Captura logs del Android de fabrica: logcat, getprop, cmdline, dmesg y pstore.
# Solo lectura. Crea capturas/AAAAMMDD-HHMMSS/ (ignorado por git).
# Uso: bash tools/capturar-logs.sh [directorio-destino]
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
[ -n "$ADB" ] || { echo "ERROR: no encuentro adb. Define ADB=/ruta/adb"; exit 1; }
SERIAL="${SERIAL:-$("$ADB" devices 2>/dev/null | tr -d '\r' | awk 'NR>1 && $2=="device" {print $1; exit}')}"
[ -n "$SERIAL" ] || { echo "ERROR: no hay telefono en modo Android (adb)."; exit 1; }
DEST="${1:-$REPO/capturas/$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$DEST"
echo "destino: $DEST"
"$ADB" -s "$SERIAL" logcat -d -v threadtime > "$DEST/logcat.txt" 2>/dev/null || echo "  aviso: fallo logcat"
"$ADB" -s "$SERIAL" shell getprop > "$DEST/getprop.txt" 2>/dev/null
"$ADB" -s "$SERIAL" shell "su -c 'cat /proc/cmdline'" > "$DEST/cmdline.txt" 2>/dev/null
"$ADB" -s "$SERIAL" shell "su -c 'dmesg'" > "$DEST/dmesg.txt" 2>/dev/null
"$ADB" -s "$SERIAL" shell "su -c 'cat /proc/last_kmsg'" > "$DEST/last_kmsg.txt" 2>/dev/null
"$HERE/leer-pstore.sh" "$DEST" > "$DEST/pstore.log" 2>&1 || true
echo "listo: $(ls "$DEST" | tr '\n' ' ')"
