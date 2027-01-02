# El bucle de trabajo en cannong

Mecanismo acordado: **Android de fabrica con depuracion USB y Magisk (root) para
leer logs y estado; fastboot (LK desbloqueado) para escribir la particion `boot`
con cada imagen de prueba; y de vuelta a Android para leer lo que dejo el intento
anterior.** Un cambio por reinicio.

## 0. Lo ya probado (2026-12-30)

Todo desde la carpeta del proyecto `D:\Documentos\CheipOS\Xiaomi Redmi Note 9T`
(scripts en `cannong-dump/scripts/`, adb/fastboot en `tools/platform-tools/`):

- Restaurar Android de fabrica: `bash cannong-dump/scripts/01-restore-android.sh`
  (`flash_all.sh` de la ROM oficial; 5 min; `flash_exit=0`).
- Restaurar Magisk/root: `bash cannong-dump/scripts/02-restore-magisk.sh`
  (graba `cannong-dump/magisk/magisk_rootfix_boot.img` en `boot`; root ADB uid 2000 ya permitido).
- Capturar logs: `bash cannong-dump/scripts/03-read-logs.sh`; en directo:
  `04-follow-logs.sh`; estado: `99-verify.sh`.
- `fastboot flash boot` funciona en cannong (la ROM oficial borra y graba `boot` por fastboot).
- Si tras un `fastboot reboot recovery` se queda en recovery: `fastboot erase misc` y `fastboot reboot`.
- El LK de MT6853 (PECM30) **no implementa `fastboot boot`**: no usar `fastboot boot`;
  las pruebas van grabando `boot` (con vuelta atras lista).

## 1. Vuelta atras (preparada ANTES de escribir)

Imagenes de vuelta atras que ya tenemos:

| Imagen | Que es | Donde |
|---|---|---|
| `magisk_rootfix_boot.img` | Android de fabrica + Magisk 31.1 + root ADB | `cannong-dump/magisk/` |
| `magisk_patched_boot.img` | Android de fabrica + Magisk 31.1 (sin rootfix) | `cannong-dump/magisk/` |
| ROM oficial | todo el firmware (flash_all.sh) | `cannong-dump/miui/rom/cannong_global_images_V14.0.4.0.SJEMIXM...` |
| `boot` actual leida del telefono | copia literal antes de cada prueba | `respaldos/boot-AAAAMMDD-HHMMSS.img` (lo crea `tools/probar-boot.sh`) |

Con el telefono en fastboot, volver a Android + root es:
`cd tools/platform-tools && ./fastboot.exe flash boot ../../cannong-dump/magisk/magisk_rootfix_boot.img`
(luego `fastboot reboot`; si sale recovery: `fastboot erase misc` y `fastboot reboot`).

## 2. Construir la imagen de prueba (WSL Ubuntu 24.04)

Base: `mt6853-mainline/linux`, rama `pecm30-v7.3` (Linux 7.3 con `mt6853.dtsi`
y `mt6853-pecm30.dts`; la receta de empaquetado esta en
`mt6853-mainline/pecm30-linux-rootfs`, `docs/pecm30-first-boot.md` y `scripts/build-pecm30-boot.sh`).

1. Kernel: `Image` (sin comprimir, como PECM30) + `mt6853-cannong.dtb` (DTS
   propio sobre `mt6853.dtsi`; ver `devices/xiaomi-cannong/kernel/README.md`).
2. Initramfs BusyBox con consola y USB gadget (ACM + ECM, shell en el puerto 23).
3. Direcciones de carga **ya verificadas en la `boot` stock de cannong** (header
   leido el 2026-12-30 del `boot.img` oficial MIUI 14 `V14.0.4.0.SJEMIXM`,
   sha256 `2139d8bd...`): header v2, pagesize 2048, base `0x40000000`,
   kernel `0x40080000` (offset `0x00080000`), ramdisk `0x47c80000`, tags y dtb
   `0x4bc80000`. Coinciden con PECM30. El `kernel_offset` del kernel mainline
   sale del `text_offset` del header ARM64 `Image` (moderno: 0), como en PECM30.
4. `tools/construir-boot.sh` hace el empaquetado cuando le das `KERNEL_OUT`,
   `DTB` e `INITRAMFS`: inyecta `linux,initrd-start/end` en `/chosen` del DTB, lo
   rellena con 128 KB (`dtc -q -p 0x20000`) y llama a `mkbootimg`. La `cmdline`
   por defecto es la de PECM30 (`earlycon console=ttyS0,921600n1 console=tty0
   rdinit=/init ignore_loglevel log_buf_len=8M clk_ignore_unused bootopt=64S3,32N2,64N2`);
   los parametros de `ramoops` no se repiten en la cmdline: van en el nodo del DT.
   **Probado en el PC el 2026-12-30** con el `Image` (descomprimido), el DTB y un
   initramfs de prueba: genera un `boot.img` de 42.805.248 bytes con header v2,
   pagesize 2048, kernel `0x40080000`, ramdisk `0x47c80000`, tags/dtb
   `0x4bc80000` e `initrd` en `/chosen` (`0x47c80000..0x47c80087`). Ojo: el DTB
   de la `boot` stock lleva 64 bytes de cabecera MediaTek antes del FDT; el DTB
   mainline compilado con `dtc` no los lleva. En WSL: `mkbootimg` y
   `unpack_bootimg` de AOSP `android11-release` instalados en `/usr/local/bin`
   (el paquete `mkbootimg` de apt esta roto: le falta el modulo `gki`), mas
   `fdtput`/`dtc` (`device-tree-compiler`) y `aarch64-linux-gnu-gcc`.

## 3. Probar en el telefono (con permiso del usuario antes de cada flasheo)

`bash tools/probar-boot.sh artefactos/boot-mainline.img --si`

Hace: copia de la `boot` actual -> reinicia a fastboot -> comprueba `product:
cannong` -> `fastboot flash boot` -> `fastboot reboot` -> espera hasta 150 s a
que aparezca ADB. Si Android vuelve, la prueba ha fallado (nota 1 o 2); si no
vuelve, hay que sujetar **Volumen Abajo + Encendido** para entrar en fastboot y
restaurar (el script imprime el comando exacto).

## 4. Leer lo que paso (tres vias, en orden)

1. **Pantalla**: consola del kernel con `simple-framebuffer` sobre la region
   que dejo LK (la direccion del framebuffer de LK hay que sacarla del DT stock;
   en PECM30 era `0x7a210000`). Tux + ultimas lineas = llego a userspace.
2. **USB**: si el gadget ACM/ECM levanta, `/dev/ttyGS0` en el PC y shell TCP en
   `192.168.42.1:23` (o ping IPv6 link-local).
3. **pstore (ramoops)**: es la via fiable en cannong. Tras reiniciar en el boot de
   Android con root:
   `bash tools/leer-pstore.sh` (copia `/sys/fs/pstore/console-ramoops*` y
   `pmsg-ramoops*` a `capturas/AAAAMMDD-HHMMSS/`).
   - Sin texto mainline y pstore igual que antes: el kernel ni empezo (cabecera, DTB, direccion).
   - Texto mainline cortado: llego hasta esa ultima linea; a mirar el siguiente subsistema.
   - `initramfs reached` / `pstore mounted`: kernel + DTB + memoria + initramfs bien.

## 5. Bucle

leer -> **un cambio** -> build -> (permiso) flash -> reboot -> leer -> ...

- **Una nota por intento** (0 = LK no lee la imagen; 1 = LK la lee pero el kernel
  no arranca; 2 = arranca el kernel; 3 = servicio: adb/red/consola).
- **Trinquete**: si la nota sube, el cambio se queda; si no, se revierte.
- **Todo se apunta** en `experimentos.md` (se crea en la primera prueba real), tambien lo que falla.
- **Nunca se borra un volcado**: cada lectura a un directorio nuevo.
- **Antes de escribir en el telefono se avisa** y el usuario decide.
- **No se toca `shell/`** de cheip-os: las diferencias van en `devices/xiaomi-cannong/`.
- **No se suben blobs del vendedor** al repo.
