# Lista de comprobaciones para capturar v14 por serie

Estado: **preparada, no ejecutada**. El telefono no se ha tocado.

Script para el telefono: `tools/captura-v14-serial.sh` (se ejecuta en la shell
`pecm30 #` del initramfs, no en el host). Consola: gadget serie USB, COM13,
921600 8N1.

## Antes de empezar

1. Comprobar la imagen en el host:
   `sha256sum artefactos/boot-v14.img` debe dar
   `f419577bd09d7696aafd13ccf4eb74930f1681da4323a88034f6bd46d4502f7d`.
2. Hacer respaldo de la `boot` actual si no se ha hecho ya.
3. Flashear `boot-v14.img` en `boot` y reiniciar (solo el capitan).
4. Esperar el prompt `pecm30 # ` en COM13.

## Ejecutar la captura

Pegar el script en la shell del telefono y ejecutarlo:

```sh
cat > /tmp/captura-v14.sh <<'EOF'
...contenido de tools/captura-v14-serial.sh...
EOF
sh /tmp/captura-v14.sh
```

Guardar toda la salida desde `@@BEGV14CAP@@` hasta `@@ENDV14CAP@@` en
`capturas/v14-serial/01-captura.txt`.

Guardar tambien el log completo del kernel en
`capturas/v14-serial/dmesg.txt` (con el metodo serie usado en v11-v13).

## Comprobaciones

| Comprobacion | Esperado en v14 | Que significa si falla |
|---|---|---|
| `uname -a` | kernel `#7 SMP PREEMPT Thu Dec 31 17:30:25 CET 2026` | No arranco v14; revisar la imagen flasheada |
| `DSI_HSA_WC` (`0x14013050`) | `0x0000002C` (mismo que v13) | No cambio la ruta de temporizacion |
| `DSI_HBP_WC` (`0x14013054`) | `0x00000038` (v13: `0x00000014`) | El parche 0005 no esta activo |
| `DSI_HFP_WC` (`0x14013058`) | `0x0000014C` (v13: `0x00000077`) | El parche 0005 no esta activo |
| `DSI_HSTX_CKL_WC` (`0x14013064`) | distinto de `0x00000CA8` (v13: `0x00000CA8`) | Mainline sigue escribiendo `HSTX_CKL_WC` en MT6853 |
| `DSI_TXRX_CTRL`, `MODE_CTRL`, `PSCTRL`, `SIZE_CON` | `0x0001003C`, `0x1`, `0x00030CA8`, `0x09240438` | Cambio inesperado en el arranque DSI |
| `fb0/name` y tamano | `mediatekdrmfb`, `1080,2340`, stride `4352`, bpp `32` | `fb0` no es el framebuffer de `mediatek-drm` |
| `fb0/blank` | pasa de `4` a `0` | `fb0` no acepta unblank |
| `fb0_primeros_16` | bytes `ff ff ...` (blanco) y `fb_blanco_rc=0` | La escritura a `/dev/fb0` no llego a memoria |
| `drm/enabled`, `drm/status` | `enabled`, `connected` | Conector DSI no activo |
| `backlight/max` | `2047` | Backlight LM36273 no registrado |
| `brillo_0`/`actual_0`, `brillo_2047`/`actual_2047` | lee `0` y luego `2047` tras escribirlos | El sysfs de brillo no aplica el valor |
| `panel-bias-positive/negative` | `enabled` en ambos | Polarizacion del panel apagada |
| dmesg | `J22 prepare`, `J22 init sequence done, err=0`, `DCS power mode 0x9c`; sin timeout/error DSI | Fallo de inicializacion del panel o del DSI |

## Observacion visual (anotar a mano)

Durante el script aparecen dos marcas en serie; mirar la pantalla en cada una
durante los 4 s de espera y anotar:

| Marca | Que mirar | Resultado del capitan |
|---|---|---|
| `@@MIRA_BRILLO_0@@` | pantalla con brillo 0 y framebuffer blanco | color/estado: |
| `@@MIRA_BRILLO_2047@@` | pantalla con brillo 2047 y framebuffer blanco | color/estado: |

Interpretacion:

- Si a 2047 aparece blanco o texto/imagen, la temporizacion VDO corrigio el
  flujo de video; pasar al tactil FTS en SPI4.
- Si a 0 se apaga y a 2047 sigue gris sin imagen, el backlight responde y el
  problema visible es el flujo DSI/imagen.
- Si a 0 y a 2047 sigue gris igual, el cambio de brillo no llega al LED driver
  o el gris no viene del backlight; separar LM36273 del flujo DSI.

## Despues

- Restaurar la `boot` stock/Magisk si no se sigue con otra prueba.
- Anotar en `experimentos.md` (fila v14) la salida, la observacion visual y las
  sha256 de `capturas/v14-serial/01-captura.txt` y `dmesg.txt`.
- No hacer commit ni push sin pedirselo al capitan.
