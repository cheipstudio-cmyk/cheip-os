# Lista de comprobacion: LM36273 por I2C y brillo 0/2047 (v14)

Objetivo: separar el backlight LM36273 del flujo de imagen DSI en v14. No hace
falta imagenes nuevas: v14 ya lleva `i2cget`, `i2cset` e `i2cdump` de BusyBox.
El telefono no se ha tocado para preparar esto; la captura se hace cuando el
capitan lo pida.

## Antes de empezar

- Telefono arrancado con v14 (kernel `#7 SMP PREEMPT ...`), shell `pecm30 #`
  por COM13 a 921600 8N1.
- Pantalla a la vista del capitan: se vera gris, y se anotara si cambia al pasar
  el brillo de 2047 a 0 y otra vez a 2047.
- El script deja `fb0` en blanco y termina con brillo 2047.

## Como ejecutar

1. Pegar el contenido de `tools/captura-lm36273-i2c.sh` en la shell
   `pecm30 #` por COM13 (igual que con `tools/captura-v14-serial.sh`).
2. Guardar toda la salida en `capturas/v15-lm36273/01-captura.txt` y el dmesg
   completo en `capturas/v15-lm36273/dmesg.txt`.
3. Anotar debajo lo que ve el capitan en cada marca:
   - `@@BRILLO_2047@@` (7 s)
   - `@@BRILLO_0@@` (7 s)
   - `@@BRILLO_2047_FINAL@@` (7 s)

El script usa `i2cget -f -y 7 0x11 0xREG b`. Hace falta `-f` (force) porque el
driver `lm36273` ya tiene ocupada la direccion `0x11`; sin `-f`, `i2cget` da
`can't set address to 0x11: Device or resource busy`. Si `i2cget` falla, anotar
el error tal cual y comprobar `ls -d /sys/bus/i2c/devices/7-0011`.

## Valores esperados (driver mainline `lm36273-backlight.c` y GPL `leds-lm36273.c`)

| Reg | Nombre | En 2047 | En 0 | Nota |
|---|---|---|---|---|
| `0x01` | REV | sin valor fijo | sin valor fijo | solo anotar lo que devuelve el chip |
| `0x02` | BC1 | `0x60` | `0x60` | PWM desactivado |
| `0x03` | BC2 | `0xcd` | `0xcd` | `0x85` en probe; pasa a `0xcd` al encender; el driver no lo devuelve a `0x85` al apagar |
| `0x04` | BB_LSB | `0x01` | `0x00` | 2047 -> tabla GPL 1945 = `0x799`; LSB = bits 2..0 = 1 |
| `0x05` | BB_MSB | `0xf3` | `0x00` | 1945 >> 3 = 243 = `0xf3` |
| `0x06` | BAFLT | sin valor fijo | sin valor fijo | umbral de fallo |
| `0x07` | BAFHT | sin valor fijo | sin valor fijo | umbral de fallo |
| `0x08` | BL_ENABLE | `0x17` | `0x00` | corriente y current sinks |
| `0x09` | BIAS_CONF1 | `0x9e` | `0x9e` | VPOS y VNEG activos |
| `0x0a` | BIAS_CONF2 | sin valor fijo | sin valor fijo | anotar |
| `0x0b` | BIAS_CONF3 | sin valor fijo | sin valor fijo | anotar |
| `0x0c` | BIAS_BOOST | `0x24` | `0x24` | LCM_OUT |
| `0x0d` | VPOS | `0x1e` | `0x1e` | +5.5 V |
| `0x0e` | VNEG | `0x1e` | `0x1e` | -5.5 V |
| `0x0f`..`0x13` | FLAGS/OPTION/PTD | anotar | anotar | no se escriben en el driver |

El driver mainline solo reescribe `BB_LSB`, `BB_MSB`, `BL_ENABLE` y `BC2` al
cambiar el brillo. `0x09` se escribe a `0x9e` al habilitar el bias.

## Observacion visual (rellenar)

| Marca | ¿Que se ve? (gris uniforme / negro / blanco / imagen / otro) |
|---|---|
| `@@BRILLO_2047@@` | |
| `@@BRILLO_0@@` | |
| `@@BRILLO_2047_FINAL@@` | |

## Como interpretar

1. En 2047 se lee `BB_LSB=0x01`, `BB_MSB=0xf3`, `BL_ENABLE=0x17` y en 0 se lee
   `BB_LSB=0x00`, `BB_MSB=0x00`, `BL_ENABLE=0x00`, pero la pantalla no cambia:
   las escrituras llegan al chip y el gris visible no depende de esos registros
   (o el chip no esta aplicando la corriente). Siguiente paso: revisar el flujo
   de imagen DSI/plano y comparar la secuencia de encendido con Android.
2. En 0 los registros siguen en `0x01`/`0xf3`/`0x17`: el cambio de brillo por
   sysfs no llega al I2C. Revisar el callback del driver y el orden de encendido.
3. El gris se apaga en 0 y vuelve en 2047, pero sigue sin imagen: el backlight
   funciona; el fallo esta en la imagen (DSI/OVL/plano/panel).
4. Aparece blanco o imagen: el backlight era la causa; pasar a tactil FTS.

## Despues

- Guardar captura y dmesg en `capturas/v15-lm36273/` (local, ignorado por git).
- Anotar resultado en `experimentos.md` (fila v15).
