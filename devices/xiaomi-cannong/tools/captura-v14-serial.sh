#!/bin/sh
# Captura de v14 en la shell del initramfs (prompt "pecm30 #") por el puerto
# serie USB (COM13, 921600 8N1).  No es un script del host.
#
# Uso en el telefono:
#   cat > /tmp/captura-v14.sh <<'EOF'
#   ...pegar este archivo...
#   EOF
#   sh /tmp/captura-v14.sh
#
# Escribe y lee sysfs de fb0/backlight y lee registros DSI con devmem.
# Unico cambio de estado: desbloquea fb0 y mueve el brillo 0 <-> 2047 para
# observar la pantalla.  No flashea, no reinicia y no monta nada.

SEP() { printf '\n===== %s =====\n' "$1"; }
RD() { printf '%s=%s\n' "$2" "$(devmem "$1" 32 2>&1)"; }

printf '@@BEG%s@@\n' V14CAP

SEP IDENTIDAD
printf 'uname: %s\n' "$(uname -a 2>&1)"
printf '/proc/fb: %s\n' "$(cat /proc/fb 2>&1 | tr '\n' ';')"

SEP BASIC
printf 'fb0/name=%s\n' "$(cat /sys/class/graphics/fb0/name 2>&1)"
printf 'fb0/virtual_size=%s\n' "$(cat /sys/class/graphics/fb0/virtual_size 2>&1)"
printf 'fb0/stride=%s\n' "$(cat /sys/class/graphics/fb0/stride 2>&1)"
printf 'fb0/bpp=%s\n' "$(cat /sys/class/graphics/fb0/bits_per_pixel 2>&1)"
printf 'fb0/blank_antes=%s\n' "$(cat /sys/class/graphics/fb0/blank 2>&1)"
printf 'backlight/type=%s\n' "$(cat /sys/class/backlight/lm36273/type 2>&1)"
printf 'backlight/max=%s\n' "$(cat /sys/class/backlight/lm36273/max_brightness 2>&1)"
printf 'backlight/brillo_antes=%s\n' "$(cat /sys/class/backlight/lm36273/brightness 2>&1)"
printf 'backlight/actual_antes=%s\n' "$(cat /sys/class/backlight/lm36273/actual_brightness 2>&1)"
printf 'drm/enabled=%s\n' "$(cat /sys/class/drm/card1-DSI-1/enabled 2>&1)"
printf 'drm/status=%s\n' "$(cat /sys/class/drm/card1-DSI-1/status 2>&1)"
for d in /sys/class/regulator/regulator.*; do
  n=$(cat "$d/name" 2>/dev/null)
  case "$n" in
    panel-bias-*) printf '%s=%s\n' "$n" "$(cat "$d/state" 2>&1)" ;;
  esac
done

SEP DSI_REGS
printf 'esperado_v14: HSA=0x2C HBP=0x38 HFP=0x14C HSTX!=0xCA8 (v13: HSA=0x2C HBP=0x14 HFP=0x77 HSTX=0xCA8)\n'
RD 0x14013000 DSI_START
RD 0x14013008 DSI_INTEN
RD 0x1401300c DSI_INTSTA
RD 0x14013010 DSI_CON_CTRL
RD 0x14013014 DSI_MODE_CTRL
RD 0x14013018 DSI_TXRX_CTRL
RD 0x1401301c DSI_PSCTRL
RD 0x14013020 VSA
RD 0x14013024 VBP
RD 0x14013028 VFP
RD 0x1401302c VACT
RD 0x14013038 SIZE_CON
RD 0x14013050 HSA_WC
RD 0x14013054 HBP_WC
RD 0x14013058 HFP_WC
RD 0x14013064 HSTX_CKL_WC

SEP FB0_BLANCO
printf 'blank_antes de escribir=%s\n' "$(cat /sys/class/graphics/fb0/blank 2>&1)"
echo 0 > /sys/class/graphics/fb0/blank
printf 'blank_despues=%s\n' "$(cat /sys/class/graphics/fb0/blank 2>&1)"
echo 2047 > /sys/class/backlight/lm36273/brightness
printf 'brillo_2047=%s\n' "$(cat /sys/class/backlight/lm36273/brightness 2>&1)"
dd if=/dev/zero bs=4352 count=2340 2>/dev/null | tr '\000' '\377' > /dev/fb0
printf 'fb_blanco_rc=%s\n' "$?"
printf 'fb0_primeros_16=%s\n' "$(dd if=/dev/fb0 bs=16 count=1 2>/dev/null | od -An -tx1 | tr '\n' ' ')"

SEP BRILLO_OBSERVAR
printf '@@MIRA_BRILLO_0: mira la pantalla ahora (4 s)@@\n'
echo 0 > /sys/class/backlight/lm36273/brightness
printf 'brillo_0=%s actual_0=%s\n' "$(cat /sys/class/backlight/lm36273/brightness 2>&1)" "$(cat /sys/class/backlight/lm36273/actual_brightness 2>&1)"
sleep 4
printf '@@MIRA_BRILLO_2047: mira la pantalla ahora (4 s)@@\n'
echo 2047 > /sys/class/backlight/lm36273/brightness
printf 'brillo_2047=%s actual_2047=%s\n' "$(cat /sys/class/backlight/lm36273/brightness 2>&1)" "$(cat /sys/class/backlight/lm36273/actual_brightness 2>&1)"
sleep 4

SEP DMESG_FILTRO
dmesg | grep -iE 'J22|LM36273|dsi|mipi|timeout|error|fail' | tail -30

printf '\n@@END%s@@\n' V14CAP
