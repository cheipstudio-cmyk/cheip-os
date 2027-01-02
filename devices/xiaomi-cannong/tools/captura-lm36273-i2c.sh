#!/bin/sh
# Captura registros del LM36273 por I2C (bus 7, 0x11) y prueba visual de
# brillo 0/2047 en v14. Pegar este script en la shell del telefono (pecm30 #)
# por COM13 o ejecutarlo desde ahi. No requiere imagen nueva: usa el i2cget
# de BusyBox del initramfs. Tarda unos 25 s.
# Uso en el telefono:  sh /ruta/captura-lm36273-i2c.sh
# (En el initramfs no hay directorio del repo: se pega por serie.)
BUS=7
CHIP=0x11
BL=/sys/class/backlight/lm36273
REGS="01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 11 12 13"

if ! command -v i2cget >/dev/null 2>&1; then
	echo "SIN_I2CGET: falta i2cget en esta shell"
	exit 1
fi

dump_regs() {
	label=$1
	echo "===REGISTROS_$label==="
	for r in $REGS; do
		v=$(i2cget -f -y $BUS $CHIP 0x$r b 2>&1)
		echo "reg_$r=$v"
	done
	echo "brillo=$(cat $BL/brightness 2>&1) actual=$(cat $BL/actual_brightness 2>&1) max=$(cat $BL/max_brightness 2>&1) type=$(cat $BL/type 2>&1)"
	echo "fb0_blank=$(cat /sys/class/graphics/fb0/blank 2>&1)"
	echo "===FIN_REGISTROS_$label==="
}

echo "@@INICIO_LM36273@@"
echo "uname=$(uname -a)"
echo "i2cget=$(command -v i2cget 2>&1)"
echo "cliente_i2c=$(ls -d /sys/bus/i2c/devices/7-0011 2>&1)"
echo "===DMESG_LM36273==="
dmesg | grep -iE "lm36273|backlight|j22|dsi" | tail -30
echo "===FIN_DMESG==="

# Dejar el framebuffer en blanco para que la unica variable visible sea el brillo.
echo "===FB0_BLANCO==="
dd if=/dev/zero bs=4352 count=2340 2>/dev/null | tr '\000' '\377' | dd of=/dev/fb0 bs=4352 count=2340 2>/dev/null
echo "fb_blanco_rc=$?"
echo "fb_cabecera=$(dd if=/dev/fb0 bs=16 count=1 2>/dev/null | od -An -tx1 2>&1)"

echo "@@BRILLO_2047@@"
echo 2047 > $BL/brightness 2>&1
sleep 2
dump_regs 2047
sleep 5

echo "@@BRILLO_0@@"
echo 0 > $BL/brightness 2>&1
sleep 2
dump_regs 0
sleep 5

echo "@@BRILLO_2047_FINAL@@"
echo 2047 > $BL/brightness 2>&1
sleep 2
dump_regs 2047_FINAL
sleep 5

echo "@@FIN_LM36273@@"
