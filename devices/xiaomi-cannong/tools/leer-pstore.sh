#!/usr/bin/env bash
# Lee /sys/fs/pstore del Android de fabrica (con root) y lo guarda en un directorio.
# Es la via para leer lo que dejo el ultimo arranque de prueba (ramoops).
# Uso: bash tools/leer-pstore.sh [directorio-destino]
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
[ -n "$SERIAL" ] || { echo "ERROR: no hay telefono en modo Android (adb). Si estas en fastboot, arranca Android primero."; exit 1; }

if [ -n "${1:-}" ]; then DEST="$1"; else DEST="$REPO/capturas/$(date +%Y%m%d-%H%M%S)-pstore"; fi
mkdir -p "$DEST"
echo "destino: $DEST"

# 1. Listar lo que hay en /sys/fs/pstore (solo lectura, con root).
"$ADB" -s "$SERIAL" shell "su -c 'ls -la /sys/fs/pstore'" 2>&1 | tr -d '\r' > "$DEST/listado.txt"
echo "--- /sys/fs/pstore ---"
cat "$DEST/listado.txt"

# 2. Copiar cada fichero que exista. exec-out no pasa por la PTY: bytes tal cual.
guardados=0
nombres="$("$ADB" -s "$SERIAL" shell "su -c 'ls /sys/fs/pstore'" 2>/dev/null | tr -d '\r')"
for f in $nombres; do
  case "$f" in
    *[!A-Za-z0-9._-]*) echo "  salto nombre raro: $f"; continue ;;
  esac
  "$ADB" -s "$SERIAL" exec-out "su -c 'cat /sys/fs/pstore/$f'" > "$DEST/$f.txt" 2>/dev/null
  if [ -s "$DEST/$f.txt" ]; then
    echo "  guardado $f.txt ($(wc -c < "$DEST/$f.txt" | tr -d ' ') bytes)"
    guardados=$((guardados+1))
  else
    rm -f "$DEST/$f.txt"
  fi
done
if [ "$guardados" -eq 0 ]; then
  echo "AVISO: no se guardo ningun fichero de pstore (puede estar vacio tras un arranque limpio de Android)."
fi
