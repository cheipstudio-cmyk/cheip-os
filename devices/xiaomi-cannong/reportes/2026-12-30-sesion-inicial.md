# Sesion inicial (2026-12-30)

Nota: todo lo marcado "probado" se ejecuto contra el telefono real por USB.
Lo demas es preparacion y va dicho como tal.

## Punto de partida

- Telefono: Xiaomi Redmi Note 9T, `cannong`, modelo `M2007J22G`, MT6853T,
  MIUI 14 Global `V14.0.4.0.SJEMIXM` (Android 12, kernel 4.14.186).
- Bootloader desbloqueado (`ro.boot.flash.locked=0`, verified boot orange,
  anti-rollback 1), A-only con `super` dinamico, particion `boot` de 64 MB.
- Android stock restaurable, Magisk 31.1 con root por ADB, volcado stock y
  vendor extraido en `cannong-dump/` (fuera del repo).
- Serial USB/con ADB: `fqjvfuyhcabug6jr`.

## Que se hizo

### 1. Investigacion de fuentes (docs/INVESTIGACION.md)

- Cannong no esta en mainline, ni en pmaports, ni tiene port publico de Cheip OS.
- Base elegida: `mt6853-mainline/linux`, rama `pecm30-v7.3` (Linux 7.3.x con
  `mt6853.dtsi` + `mt6853-pecm30.dts`), con `pecm30-linux-rootfs` como receta
  (mkbootimg v2, initramfs, pstore) y `initramfs` / `modemmanager-mt6853`.
- Primos MT6833 (`a22x-mainline`, `linux-mt6833`, `linux_evergo_mt6833`),
  kernel GPL stock de Xiaomi (`xiaomi-mt6853-devs/android_kernel_xiaomi_cannon`)
  para consulta, y trabajos previos propios (`realme-rmp2103-port`,
  `nura-xiaomi-begonia`, `samsung-galaxy-tab-s3-port`).
- `morluto/rea` y `topoteretes/cognee` documentados como auxiliares opcionales.

### 2. Documentos del port

- `README.md`, `docs/HARDWARE-cannong.md`, `docs/BUCLE.md`, `docs/INVESTIGACION.md`,
  `docs/PLAN.md` (hitos H0 a H5).
- `docs/PROMPT-DOCUMENTACION.md`: plantilla de documentacion rellenada para
  cannong (`xiaomi-cannong`, `vicentolabs`, `xiaomi-cannong-port`).
- Esqueleto `devices/xiaomi-cannong/`: `README.md`, `device.json`, `kernel/README.md`.
  `works` va vacio a proposito: nada en mainline se ha probado en el telefono.

### 3. Herramientas (tools/)

| Script | Estado | Que hace |
|---|---|---|
| `tools/estado.sh` | probado en el telefono | Muestra Android (ADB), modelo, device, build, android, flash.locked, Magisk y root; y fastboot |
| `tools/leer-pstore.sh` | probado en el telefono | Lista `/sys/fs/pstore` y guarda cada fichero con `exec-out` |
| `tools/capturar-logs.sh` | probado en el telefono | Captura logcat, getprop, cmdline, dmesg, last_kmsg y pstore en `capturas/` (ignorado por git) |
| `tools/construir-boot.sh` | borrador, solo `bash -n` | Empaqueta `boot.img` Android v2 con mkbootimg; direcciones de PECM30 a confirmar con `unpack_bootimg` sobre la boot stock de cannong |
| `tools/probar-boot.sh` | borrador, solo `bash -n` | Copia la boot actual, reinicia a fastboot, comprueba que es cannong, flashea `boot`, reinicia y espera ADB. Exige `--si` |

Resultado de la prueba del 2026-12-30 con los tres scripts de lectura:
`device` `cannong`, `flash.locked` `0`, magisk `31.1:MAGISK:R`, root
`uid=0(root) context=u:r:magisk:s0`; pstore: `console-ramoops` (156991 bytes) y
`pmsg-ramoops-0` (672 bytes). El contenido de `console-ramoops` era del arranque
anterior (aviso ya conocido: tras un arranque de prueba hay que volver a Android
y leer pstore antes de que se pise).

### 4. Verificaciones

- `bash -n` OK en los cinco scripts de `tools/`.
- `python3 tools/device_check.py devices/xiaomi-cannong` (copia oficial de
  cheipstudio-cmyk/cheip-os, `main`): **ok**, exit 0. Esquema contrastado con
  `devices/realme-rmp2103/device.json` y `docs/OFFICIAL-PORTS.md`.
- No se ha compilado kernel ni DTS, no se ha generado `boot.img` real y **no se
  ha flasheado nada**. `construir-boot.sh` y `probar-boot.sh` no se han ejecutado.

### 5. Git y merge

- Repo: https://github.com/vicentolabs/xiaomi-redmi-note-9T-port (creado privado el
  2026-12-30, renombrado a minusculas y pasado a publico ese mismo dia a peticion
  del usuario).
- Commit base en `main` (licencia GPL-3.0, README, HARDWARE, BUCLE, tools de lectura).
- Rama `merge/fuentes-mainline` con investigacion, plan, plantilla de documentacion, esqueleto de
  dispositivo, herramientas de build y este reporte; PR mergeada con merge commit.

## Que falta (siguiente intento)

1. Fijar commit de `mt6853-mainline/linux` rama `pecm30-v7.3`, config de
   cannong, DTS `mt6853-cannong.dts`, initramfs y `boot.img` reproducibles
   (sin flashear).
2. Leer las direcciones de carga de la boot stock de cannong con `unpack_bootimg`
   y ajustar `tools/construir-boot.sh` si no coinciden con PECM30.
3. Con el visto bueno del capitan: primer arranque mainline con
   `bash tools/probar-boot.sh artefactos/boot-mainline.img --si` y lectura de
   pstore tras volver a Android (nota 0-3 segun `docs/BUCLE.md`).
4. Crear la rama `xiaomi-cannong-port` en `vicentolabs/cheip-os` cuando se empiece
   a tocar cheip-os; PR publica solo con `devices/xiaomi-cannong/`.
