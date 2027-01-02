# Investigacion: fuentes y trabajo previo aprovechable (2026-12-30)

Resumen: **cannong (MT6853T) no esta en mainline, ni en pmaports, ni tiene un
port publico de Cheip OS.** Pero existe una base mainline de MT6853 muy
avanzada (mt6853-mainline, OPPO A72 / PECM30) y ports hermanos de MT6833 y
MT6768 que sirven de plantilla. El port es viable empezando por el kernel de
mt6853-mainline y añadiendo la placa cannong.

## 1. Base mainline de MT6853 (lo mas importante)

| Fuente | Que es | Que nos aporta |
|---|---|---|
| https://github.com/mt6853-mainline/linux | Kernel mainline (ramas `pecm30-v7.3`, `rmx2111-v7.3`, `master`). Tiene `arch/arm64/boot/dts/mediatek/mt6853.dtsi` y `mt6853-pecm30.dts` | El DTSI del SoC ya escrito y una placa de referencia completa del mismo SoC (OPPO A72, MT6853 / Dimensity 720). Punto de partida del kernel de cannong |
| https://github.com/mt6853-mainline/pecm30-linux-rootfs | Bring-up completo de PECM30 (Arch Linux ARM + Plasma Mobile), `HARDWARE_STATUS.md`, docs por subsistema, scripts de build y empaquetado | Recetas: `scripts/build-pecm30-boot.sh` (mkbootimg v2), initramfs, USB gadget, pstore/SimpleDRM; estado real de cada bloque en MT6853 (pantalla, GPU Panfrost, audio, Wi-Fi, BT, modem/IMS, camaras, carga, deep sleep) |
| https://github.com/mt6853-mainline/initramfs | Initramfs BusyBox (+ BlueZ) de rescate | Base del initramfs de diagnostico para cannong (consola + ACM/ECM) |
| https://github.com/mt6853-mainline/modemmanager-mt6853 | Integracion de ModemManager para MT6853 | Para la fase de modem |
| `pecm30-linux-rootfs/docs/firmware/PECM30/lk/fastboot-boot-support.md` | Analisis del LK de MT6853 | **El LK de MT6853 no registra `fastboot boot`**: se arranca grabando `boot`. Confirmar en cannong antes de intentarlo |
| `pecm30-linux-rootfs/docs/pecm30-first-boot.md` | Primer arranque mainline sin UART | Cadena BROM -> preloader/ATF/LK -> Android boot v2 -> Image.gz -> SimpleDRM/BusyBox. pstore en `0x4d010000/0xe0000` (console `0x40000`, pmsg `0x10000`), **identico al bootargs de cannong** |

## 2. Primos MT6833 (mismo linaje, otro movil)

| Fuente | Que es | Que aporta |
|---|---|---|
| https://github.com/Dodaskot/a22x-mainline | Mainline Linux 7.2 para Samsung Galaxy A22 5G (MT6833 / Dimensity 700): llamadas, SMS, datos y dos SIM funcionando (espejo de gitlab.com/pessdres/a22x-mainline) | Prueba de que un MT6833/6853 de telefono real llega a telefonia completa; patrones de parches |
| https://github.com/MT6833-Mainline/linux-mt6833 | Arbol de kernel para MT6833 y Xiaomi Poco M3 Pro 5G (`camellia`) | Patrones de port a un Xiaomi con el chip hermano |
| https://github.com/Evergo-Mainline/linux_evergo_mt6833 | Kernel para MT6833 y Redmi Note 11 5G (`evergo`) | Otro Xiaomi MT6833 |

## 3. Fuente GPL de Xiaomi para cannong (solo consulta, no se commitea)

- https://github.com/xiaomi-mt6853-devs/android_kernel_xiaomi_cannon (rama `lineage-20`): kernel 4.14 de Xiaomi para Redmi Note 9 5G / 9T (cannon/cannong), con DTS y defconfig stock.
- https://github.com/AOSP-on-Cannon/kernel_xiaomi_cannon: espejo "Upstreamed Linux Kernel Source".
- https://github.com/xiaomi-mt6853-devs/android_device_xiaomi_cannon: device tree Android de cannon/cannong.

Uso: sacar de aqui lo que el volcado no da (drivers de panel, tactil, charger, DTS de placa, defconfig).

## 4. Cheip OS (documentacion oficial)

- `docs/PORT-WITH-CLAUDE.md`: guia para no programadores, paso a paso.
- `docs/PORTING.md`: la parte tecnica; orden de bring-up (pantalla, tactil, USB, bateria, Wi-Fi, GPU, sensores, BT, modem, audio, camara, deep sleep); que juntar del Android stock.
- `docs/ARCHITECTURE.md`, `docs/OTA.md`, `tools/device_check.py`.

## 5. Nuestro trabajo previo (vicentolabs)

| Repo | Que es | Que reutilizamos |
|---|---|---|
| https://github.com/vicentolabs/realme-rmp2103-port | Port de Cheip OS al realme Pad RMP2103 (MT6768): plantilla de trabajo | `device.json` / `install.json` (esquema), `build.sh` (kernel fijado a commit + sha512), `kernel/` con parches numerados y `config-*.aarch64`, `experimentos.md` + `program.md` (bucle medible), `tools/probar-arranque.sh`, `reportes/` |
| https://github.com/vicentolabs/nura-xiaomi-begonia | postmarketOS/Nura en Xiaomi Redmi Note 8 Pro (MT6785) | `docs/HARDWARE.md`, `docs/PATCHES.md`, `sources/begonia-audio/ucm2/MediaTek/...` (audio UCM en un MTK), Wi-Fi/BT/FM, metodo de trabajo en WSL y `experimentos.md` |
| https://github.com/vicentolabs/samsung-galaxy-tab-s3-port | Port de Cheip OS al Galaxy Tab S3 | Estructura de `devices/<codename>` y `pkg/` |
| https://github.com/vicentolabs/cheip-os | Fork propio de cheip-os | Base para las ramas del port y la PR |
| carpeta local `cannong-dump/` | Volcado stock, Magisk/rootfix, scripts 01-04/99, ROM oficial y vendor extraido | Linea base Android (lo probado el 2026-12-30) |

## 6. Otras dos fuentes pedidas

| Fuente | Que es | Como encaja aqui |
|---|---|---|
| https://github.com/morluto/rea | REA ("Reverse Engineer Anything"): skill/CLI para que un agente inspeccione binarios, firmware y apps con evidencia | Para entender blobs del vendedor en cannong (lk.img, drivers, formato de imagenes, secuencias del panel) cuando el codigo GPL no baste. No es dependencia del port |
| https://github.com/topoteretes/cognee | "AI memory for agents" (memoria y grafos de conocimiento para agentes) | Opcional: memoria del proyecto (experimentos, decisiones, mapa de hardware) si el capitan decide usarla. No forma parte de Cheip OS ni del telefono |

## 7. Que implica (expectativa realista)

- No se escribe el soporte de MT6853 desde cero: se parte de `mt6853.dtsi` y
  de `mt6853-pecm30.dts` (mt6853-mainline, rama `pecm30-v7.3`).
- Trabajo propio de cannong: DTS de placa (panel J22, tactil FTS en SPI4, UFS,
  PMIC/MT6360, USB, teclas, reserved-memory, ramoops, framebuffer de LK), config
  del kernel, initramfs y adaptar o portar drivers donde cannong difiera de PECM30.
- Primer hito usable: kernel mainline + DTB que arranque y deje rastro en pstore
  (o consola). Despues, en el orden de `PORTING.md`.
