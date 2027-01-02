#!/usr/bin/env bash
# BORRADOR (no probado aun con un flasheo real).
# Prueba una imagen en la particion boot de cannong: copia la boot actual, reinicia
# a fastboot, comprueba que es cannong, flashea boot, reinicia y espera a ADB.
# ESCRIBE en el telefono: exige --si y un telefono en Android con adb (para la copia).
# Uso: bash tools/probar-boot.sh <imagen.img> --si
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
IMG="${1:-}"
CONFIRM="${2:-}"
if [ -z "$IMG" ] || [ ! -f "$IMG" ]; then
  echo "uso: bash tools/probar-boot.sh <imagen.img> --si"
  exit 2
fi
if [ "$CONFIRM" != "--si" ]; then
  echo "Se va a ESCRIBIR la particion boot de cannong con: $IMG"
  echo "Si estas seguro, repite el comando terminando en --si."
  exit 2
fi
ADB="${ADB:-$(find_tool adb || true)}"
FB="${FB:-$(find_tool fastboot || true)}"
[ -n "$ADB" ] && [ -n "$FB" ] || { echo "ERROR: faltan adb y/o fastboot"; exit 1; }
# Cabecera de boot image Android: los 8 primeros bytes son el magic ANDROID!
if [ "$(head -c 8 "$IMG" | tr -d '\0')" != "ANDROID!" ]; then
  echo "ERROR: $IMG no parece una boot image de Android (magic ANDROID!)"
  exit 1
fi
SERIAL="${SERIAL:-$("$ADB" devices 2>/dev/null | tr -d '\r' | awk 'NR>1 && $2=="device" {print $1; exit}')}"
if [ -z "$SERIAL" ]; then
  echo "ERROR: no hay telefono en Android con adb (hace falta para la copia de vuelta atras)."
  exit 1
fi
mkdir -p "$REPO/respaldos"
BACKUP="$REPO/respaldos/boot-$(date +%Y%m%d-%H%M%S).img"
echo "1) copiando la boot actual a $BACKUP ..."
"$ADB" -s "$SERIAL" exec-out "su -c 'dd if=/dev/block/by-name/boot bs=4096 2>/dev/null'" > "$BACKUP" 2>/dev/null
if [ ! -s "$BACKUP" ]; then
  echo "ERROR: no se pudo leer la boot actual; no se flashea nada."
  rm -f "$BACKUP"
  exit 1
fi
echo "   copia: $(wc -c < "$BACKUP" | tr -d ' ') bytes (deberia rondar los 64 MB)"
echo "2) reiniciando a fastboot y esperando (hasta 120 s)..."
"$ADB" -s "$SERIAL" reboot bootloader >/dev/null 2>&1 || true
OK=0
for i in $(seq 1 24); do
  if "$FB" devices 2>/dev/null | tr -d '\r' | grep -q fastboot; then OK=1; break; fi
  sleep 5
done
if [ "$OK" != 1 ]; then
  echo "ERROR: el telefono no aparece en fastboot. Enciendelo con Vol Abajo + Encendido y repite."
  exit 1
fi
PROD="$("$FB" getvar product 2>&1 | tr -d '\r' | head -1)"
case "$PROD" in
  *cannong*) echo "   fastboot: $PROD" ;;
  *) echo "ERROR: el dispositivo en fastboot no es cannong ($PROD)"; exit 1 ;;
esac
echo "3) flasheando boot ..."
"$FB" flash boot "$IMG" 2>&1 | tr -d '\r' | tail -3
"$FB" reboot 2>&1 | tr -d '\r' | tail -1
echo "4) esperando a que vuelva ADB (hasta 150 s)..."
OK=0
for i in $(seq 1 30); do
  if "$ADB" devices 2>/dev/null | tr -d '\r' | awk 'NR>1 && $2=="device" {found=1} END {exit !found}'; then OK=1; break; fi
  sleep 5
done
if [ "$OK" = 1 ]; then
  echo "Android ha vuelto: la imagen NO arranco (o no dio servicio). Nota 1 o 2."
  echo "Captura logs y pstore: bash tools/capturar-logs.sh"
  exit 3
fi
echo "ADB no volvio en 150 s."
echo "Si la pantalla no muestra consola: sujeta Vol Abajo + Encendido hasta fastboot y restaura con:"
echo "  \"$FB\" flash boot \"$BACKUP\" && \"$FB\" reboot"
exit 4
