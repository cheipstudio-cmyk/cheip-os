# Plan del port (cannong)

Objetivo: Cheip OS arrancando en el Xiaomi Redmi Note 9T (cannong, MT6853T).
Metodo: el bucle de [BUCLE.md](BUCLE.md). Nota por intento (0-3). Un cambio por reinicio.

## Hitos

### H0. Linea base Android (HECHO el 2026-12-30)

- ROM oficial restaurable, Magisk + root ADB, captura de logs, volcado stock y vendor extraido.
- Criterio: `bash tools/estado.sh` muestra device `cannong`, `flash.locked 0`, magisk `31.1:MAGISK:R` y root `uid=0`.

### H1. Kernel mainline de MT6853 compilado para cannong (SIN flashear)

- Fuente: `mt6853-mainline/linux`, rama `pecm30-v7.3`, fijada a un commit exacto (anotar commit y sha512 del tarball).
- Config: `config-xiaomi-cannong.aarch64` = la de PECM30 + lo que falte del defconfig stock de cannong.
- DTS: `mt6853-cannong.dts` sobre `mt6853.dtsi` (ver `devices/xiaomi-cannong/kernel/README.md`).
- Initramfs BusyBox con consola y USB gadget ACM/ECM (base: `mt6853-mainline/initramfs`).
- Salida: `boot.img` Android v2 (mkbootimg con las direcciones leidas de la `boot` stock de cannong).
- Criterio: `Image.gz`, `mt6853-cannong.dtb` y `boot.img` generados; `dtc` sin errores; `unpack_bootimg` muestra las direcciones esperadas.

### H2. Primer arranque mainline (en el telefono, con permiso del usuario)

- `bash tools/probar-boot.sh artefactos/boot-mainline.img --si`: copia la `boot` actual, flashea, reinicia y espera ADB.
- Notas: 0 = LK no lee la imagen | 1 = LK la lee, el kernel no arranca | 2 = arranca el kernel | 3 = servicio (adb/red/consola).
- Hito: nota >= 2 con `initramfs reached` / `pstore mounted` en pstore (o consola en pantalla).

### H3. Perifericos, en el orden de PORTING.md

1. Pantalla (panel J22: secuencias y backlight); `simple-framebuffer` primero, driver DRM despues.
2. Tactil (FTS en SPI4) y teclas.
3. USB (red y almacenamiento).
4. Bateria y carga (MT6360).
5. Wi-Fi (MT6631) y Bluetooth (connac1x).
6. GPU (Panfrost, Mali-G57 MC2).
7. Sensores, modem, audio, camara, deep sleep.

Criterio de cada bloque: lo que se ve en el telefono y en los logs. Lo no probado va a `missing`.

### H4. Cheip OS en cannong

- `sh scripts/pmaports-cheip.sh` en la copia de cheip-os; rootfs y `cheip-shell` ejecutandose.
- `device.json` con `works`/`missing` reales; `python3 tools/device_check.py devices/xiaomi-cannong` en verde.

### H5. Compartir

- PR a cheipstudio-cmyk/cheip-os que toque solo `devices/xiaomi-cannong/` (y `site/devices.json` si toca), con foto y `log.txt`.

## Riesgos y cuidados

- Antes de cada flasheo: vuelta atras lista (`boot` de Android en `respaldos/`) y aviso al usuario.
- Nunca rebloquear el bootloader (anti-rollback 1).
- No subir blobs del vendedor (el repo es publico: nada de blobs, ROMs ni imagenes).
- No tocar preloader, lk, tee ni otras particiones criticas: las pruebas van solo en `boot`.
