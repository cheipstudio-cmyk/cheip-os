# Kernel de xiaomi-cannong

Estado: **el kernel mainline arranca en el telefono hasta la shell del initramfs; drivers mainline del panel J22 y del backlight LM36273 enlazan, el panel responde DCS (`0x9c`) y `mediatek-drm` crea `fb0` (`mediatekdrmfb`) (boot v13, 2026-12-31); v14 iguala la temporizacion VDO no-DSC de MT6853 al GPL; v17 probo el modo relay del DSC0 y salio gris uniforme (su parche 0006 quedo sustituido); v18 (flasheado, kernel `#9`) salta DSC0 y enlaza DITHER0 directamente con DSI0 para paneles sin DSC, y la pantalla fisica muestra la terminal/consola con fondo blanco; v19 y v20 (kernel `#10`) anaden el driver tactil FocalTech FT8720M por SPI (parche 0007); v25-v28 anaden la subida de firmware a RAM por el ROM bootloader (PRAM/DRAM con ECC); v29 (kernel `#11`) sube el firmware real `focaltech_ft8720m.fw` (180.224 B, fuera del repo), pasa los dos ECC (`e656`, `e785`), arranca la aplicacion (`chip id 87`) y el tactil responde en la pantalla fisica sobre el teclado en pantalla; v30 mantiene lo mismo (tactil confirmado en la pantalla fisica) con los diagnosticos en `dev_dbg`; v32 usa el mismo kernel v30 en Cheip OS y el tactil funciona dentro de la interfaz (confirmado en la pantalla fisica)**. El rootfs de Cheip OS (H4) arranca desde `userdata` interno con `graphical.target`, `cheip-shell.service` activo y SSH en `user@172.16.42.1`. Antes de v8 solo se habia probado hasta LK (boot v1-v7); en v9 el framebuffer de LK se mapea con `memremap`, en v10 se confirma que el corte de polarizacion no era la unica causa, en v11-v13 se portan los drivers del panel J22 y del LM36273 y se prueba el modo video DSI.

## Base fijada

- Fuente: `mt6853-mainline/linux`, rama `pecm30-v7.3`.
- Commit: `43bc14ae190f2fc181113e4f1fd594b937bb24f9`.
- Tarball de GitHub `https://github.com/mt6853-mainline/linux/archive/<commit>.tar.gz`
  (273590236 bytes), sha512:
  `52fd3688577634c16d9f58a698852a0e91f737ee7649519f4a15e3fd642a93cd1377ba5d17aa1a34889ee775a6655c89e56684949e213dafbaa2127670bb90ce`.
- Config de PECM30: `arch/arm64/configs/pecm30_defconfig` del mismo commit
  (no hay `pecm30-v7.3.config` en el repo rootfs; el defconfig del arbol es la
  base real).
- Config de cannong: `config-xiaomi-cannong.aarch64` (`.config` final tras
  `olddefconfig`) y `defconfig-xiaomi-cannong.base` (fragmento de defconfig).
  Cambios sobre PECM30:
  - `CONFIG_TOUCHSCREEN_EDT_FT5X06=y` (tactil FocalTech por SPI; antes `=m`).
  - `CONFIG_TOUCHSCREEN_FOCALTECH_FT8720M=y` (driver tactil FT8720M, parche 0007, v19-v30).
  - `CONFIG_DRM_PANEL_BOE_NT36672C` deshabilitado (panel BOE de PECM30; el
    panel de cannong es J22).
  - `CONFIG_DRM_PANEL_J22_43_03_0C_VDO=y` y `CONFIG_BACKLIGHT_LM36273=y`
    (drivers portados en v11-v13).
  - `CONFIG_DRM_SIMPLEDRM=y` y `CONFIG_INPUT_MATRIXKMAP=y`.
  - Ya venian de PECM30: `SPI_MT65XX=y`, `KEYBOARD_MT6779=y`,
    `KEYBOARD_MTK_PMIC=y`, `MFD_MT6360=y`, `CHARGER_MT6360=y`,
    `REGULATOR_MT6360=y`, `TYPEC_MT6360=y`, `DRM_PANFROST=y`,
    `SERIAL_8250_MT6577=y`, `MTK_PMIC_WRAP=y`, `PSTORE_RAM=y`, etc.

## DTS

- `0001-arm64-dts-mediatek-add-xiaomi-cannong.patch`: añade
  `arch/arm64/boot/dts/mediatek/mt6853-cannong.dts` y su linea en el Makefile.
- `mt6853-cannong.dts` esta tambien en esta carpeta como fuente legible.
- Datos de placa sacados de `cannong-dump/android-stock/device-tree/`:
  memoria 4 GB en `0x40000000`; reserved-memory: LK inyecta el mismo los
  mblock del volcado (`mblock-1..32` en runtime: ATF, TEE, gz, SPM, SSPM,
  MCUPM, PICACHU, pstore `0x4d010000/0xe0000` console `0x40000` pmsg
  `0x10000`, minirdump, framebuffer `0x7be80000/0x1d80000`, MD, DRDI, DPM,
  DRAMC RK0/RK1...), asi que la DTS no los declara (ver Estado v8); UFS
  `11270000.ufshci`; USB OTG; PMIC MT6359 +
  MT6360 en i2c5; panel `j22_43_03_0c,vdo` en `dsi@14013000` (reset GPIO86,
  bias GPIO137/138); tactil `focaltech,ft8719` en SPI4 (IRQ GPIO14, reset
  GPIO15); SPI4 pins confirmed against the GPL kernel: GPIO12 (MISO),
  GPIO13 (MOSI), GPIO97 (CLK), GPIO98 (CS); `simple-framebuffer` 1080x2340
  en `0x7be80000`; `&keypad` activo (8x9, single keys per group; hw0 ->
  KEY_VOLUMEUP, hw1 -> KEY_VOLUMEDOWN; power on PMIC).
- `&cam1` se deja deshabilitado y sin `port`: el dtsi apunta a labels de
  sensores que solo existen en `mt6853-pecm30.dts`.
- Compilado con `dtc`/kbuild sin errores ni warnings: `mt6853-cannong.dtb`
  vigente en v11-v18 (42578 bytes, sha256
  `924e6f5a70d91b373375b0d39e73f7ccfaa22684ed95b02aa960cf5c221cd53c`); en v10
  era de 42346 bytes (`dc81090f...`). En v19 el DTS anade timings del CS,
  `vdd-supply = <&mt6360_ldo2>`, LDO2 `VTP` 2.8 V always-on y el comentario del
  tactil FT8720M: DTB 42749 bytes, sha256
  `bd635ccd7978dbb6be81a4f5cf745aa805891473cd7a8988a49a0d9ed0df47fb`; el DTS
  no cambia en v20-v30.
- Estado v8 (2026-12-31): el kernel mainline arranca en el telefono
  (`7.3.0-g8011896ca913-dirty`, consola `pecm30 # ` en COM13) hasta la shell
  del initramfs. La DTS deja en `/reserved-memory` solo
  `wifi-reserve-memory@be000000` (`shared-dma-pool`, 6 MB),
  `consys-reserve-memory@bf000000` (4 MB) y el marcador vacio
  `zone-movable-cma-memory`; conserva el stub raiz
  `scp { compatible = "mediatek,scp"; status = "disabled"; };`. Los nodos
  que LK gestiona (atf, tee, gz, spm, sspm, mcupm, picachu, ramoops/pstore,
  framebuffer, md, drdi...) no se declaran: LK los inyecta como
  `mblock-<n>-<name>` tras `reserved_memory_conflict_check`; declararlos hacia
  que el chequeo abortara (v7) o desplazaba el reparto de LK. `pstore` va por
  bootargs `ramoops.mem_address=0x4d010000 ramoops.mem_size=0xe0000
  ramoops.record_size=0x1000 ramoops.console_size=0x40000
  ramoops.ftrace_size=0x1000 ramoops.pmsg_size=0x10000` en `/chosen` (el
  `mblock-18-pstore` de LK usa `mediatek,pstore`, que mainline no enlaza).
  En v8 `dmesg` confirma `ramoops: using module parameters`, `pstore: Registered
  ramoops` y los 32 `mblock-*` de LK en el FDT de runtime; Wi-Fi aun no carga
  firmware (`mediatek/mt6853/soc2_0_ram_mcu_3c_1_hdr.bin`, -2). Ver
  `experimentos.md`.
- Estado v9 (2026-12-31): DTS sin cambios respecto a v8 (mismo DTB, mismo
  sha256). El cambio de v9 es solo el parche 0002 en `simpledrm.c`. En el log,
  `panel-bias-negative`/`panel-bias-positive: disabling` a los 31,7 s apagan
  la polarizacion del panel porque los reguladores fijos no tienen consumidor
  (el panel `j22_43_03_0c,vdo` no tiene driver mainline y `mediatek-drm` no
  enlaza). Para la pantalla fisica, v10 anade `regulator-always-on` a
  `panel_pos`/`panel_neg`.
- Estado v10 (2026-12-31): unico cambio en la DTS, `regulator-always-on;` en
  `panel_pos` (GPIO137, VSP) y `panel_neg` (GPIO138, VSN); 22
  `regulator-always-on` en total; DTB 42346 bytes sha256
  `dc81090f6d505d3da1b2514b2c365f5aaff47d6df17b4acde3b6ebd1546f9af9` y parche
  0001 regenerado (859 lineas, sha256
  `5fcd44e61c8808840394bd769903a8379d541a33bbddf90458eb6aee13e1116c`). En el
  telefono `panel-bias-positive`/`panel-bias-negative` siguen `state=enabled` a
  los 46 s y a los 4 min de uptime y no hay lineas `panel-bias` en `dmesg`;
  `simpledrm`, `fb0` y `fbcon` igual que en v9. La pantalla fisica sigue negra
  del todo y `/sys/class/backlight` esta vacio: `mediatek-drm` solo anuncia
  component matches (incluido `/soc/dsi@14013000`) y no enlaza el panel
  `j22_43_03_0c,vdo`;   hace falta el driver del panel J22 y el backlight
  FT8720M.
- Estado v11 (2026-12-31): primer port del panel J22 y del LM36273 con la
  DTS/config actuales (DTB `924e6f5a...`). `lm36273-backlight 7-0011` enlaza
  (`LM36273 bias up, backlight at 2047/2047`), `mediatek-drm` enlaza
  `14013000.dsi` y crea `fb0: mediatekdrmfb` 1080x2340; el conector
  `card1-DSI-1` queda `connected`/`enabled` con modo 1080x2340. Esa revision
  del driver J22 no tenia trazas propias; no consta resultado fisico.
- Estado v12 (2026-12-31): el driver J22 imprime `J22 prepare`, `J22 init
  sequence done, err=0` y `J22 DCS power mode 0x9c`; `DSI_TXRX_CTRL` queda en
  `0x0001007C` (bit 6 `DIS_EOT` activado). `fb0`/DRM activos (`plane[37]` con
  fb de fbcon 1080x2340 pitch 4352, CRTC `active=1`), pero el IRQ 210 de
  `14013000.dsi` no sube en 2 s; los rellenos de `/dev/fb0` y el brillo se
  aceptan. No consta resultado fisico.
- Estado v13 (2026-12-31): unico cambio en el kernel frente a v12:
  `DSI_TXRX_CTRL` pasa a `0x0001003C` (se quita `DIS_EOT`; EOT activado, como
  `MIPI_DSI_MODE_EOT_PACKET` del GPL). Mismo arranque, panel responde, `fb0` y
  DRM activos; el capitan reporta **gris uniforme, sin texto ni imagen, y sin
  cambio al pasar el brillo de 0 a 2047**. Capturas en
  `capturas/v11-serial/`, `v12-serial/` y `v13-serial/`; detalle en
  `experimentos.md`.
- Estado v14 (2026-12-31, flasheado en v14-v18): parche
  `0005-drm-mediatek-mtk-dsi-mt6853-use-vendor-vdo-timing.patch`
  (sha256 `7b158cf230dd8d6182fa8ad3d49edbd492ae13920de5802854d7512add545e97`).
  Para MT6853 sin DSC usa la temporizacion VDO del GPL: HSA/HBP/HFP alineados
  a 4 bytes sin restar los ciclos D-PHY (`HSA=0x2C`, `HBP=0x38`, `HFP=0x14C`)
  y no reescribe `DSI_HSTX_CKL_WC`. PECM30 usa DSC y no pasa por esa ruta.
  `Image-v14.gz` sha256
  `b88b8a3b1441e5cbb4092cee57496ab0e95bcf23673993cc06094fef0ebdad31`;
  `boot-v14.img` sha256
  `f419577bd09d7696aafd13ccf4eb74930f1681da4323a88034f6bd46d4502f7d`;
  el capitan ve gris uniforme sin imagen. La temporizacion sigue en v18
  (`HSA=0x2C`, `HBP=0x38`, `HFP=0x14C`, `HSTX_CKL_WC=0x00010000`).
- Estado v15 (2026-12-31): v14 (kernel `#7`) flasheada otra vez con herramientas
  I2C en el initramfs. `i2cget` lee el LM36273 (i2c7@0x11): `REV=0x05`,
  `BC1=0x60`, `BC2=0xcd`, `BL_ENABLE=0x17`, `BIAS_CONF1=0x9e`,
  `BIAS_CONF2=0x11`, `VPOS/VNEG=0x1e`, `OPTION1=0x26`, `OPTION2=0x75`; con
  brillo 2047 da `BB_LSB/MSB=0x01/0xf3`, con brillo 0 da `0x00/0x00` y
  `BC2=0xcd`. La pantalla sigue gris uniforme con brillo 2047, 0 y 2047 otra
  vez (`capturas/v15-lm36273/`).
- Estado v16 (2026-12-31): prueba de `0x0c=0x26` (`i2cset -f -y 7 0x11 0x0c
  0x26 b`) sobre v14 con brillo 2047 y 0, `fb0` en blanco y `blank=0`. El
  registro se lee de vuelta como `0x26` y la pantalla sigue gris uniforme.
  Los logs de Android dan los mismos valores del LM36273 salvo `0x0c=0x26` y
  `BB_LSB/MSB=0x07/0xf0` en 2047 (`capturas/v16-mainline-0c26/`).
- Estado v17 (2026-12-31): parche
  `0006-drm-mediatek-mtk-dsc-use-relay-mode-when-mt6853-panel-has-no-dsc.patch`
  (sha256 `150255c78040c812f8243f01f35282e580366f20c64cc2fc8c54006d3770ad4a`).
  Para `mt6853_dsc` sin `dsc` (panel J22), `mtk_dsc_config()` escribe solo
  `DSC_RELAY` (bit 5) y `mtk_dsc_start()` no escribe `DSC_EN`; la rama de
  PECM30 con DSC no cambia. `Image-v17.gz` sha256
  `cbe85ce345528634364ebdbc952705ba2a51c73fd0ec09431e1635c78cc6718a` (kernel
  `#8 SMP PREEMPT Thu Dec 31 19:49:23 CET 2026`), `boot-v17.img` sha256
  `10dd479dffa284a478e9d1cec06149a0dfbfe42925b696842816f213034948a5`.
  Flasheado: `DSC_CON=0x00000030`, `DSC_SHADOW=0x40`,
  `DSI_INTSTA=0x80005790`, `dmesg` muestra `commit wait timed out` en DSI-1 y
  `sync_state() pending due to 14012000.dsc`; el capitan sigue viendo gris
  uniforme sin imagen (`capturas/v17-dsc-relay/`). El parche 0006 de v17
  quedo sustituido en v18 por la ruta directa DITHER0->DSI0.
- Estado v18 (2027-01-01): parche nuevo
  `0006-drm-mediatek-mt6853-route-non-dsc-panels-directly-dither-to-dsi.patch`
  (145 lineas, sha256
  `f9ffe31233abbd1812c2d5b6152d29dff2ec7cabc7e83d579b7244a59833715f`).
  Para panel sin DSC en MT6853, `mtk_crtc_bypass_dsc()` en `mtk_crtc.c`
  salta DSC0 en `hw_init`/`hw_fini` y enlaza DITHER0 directamente con
  DSI0; `mt6853-mmsys.h` anade las rutas directas (DITHER0 -> bypass SPR0
  -> DSI0: `0xf20=BIT(0)`, `0xf2c=0`, `0xf10=BIT(0)`, `0xf30=1`). PECM30
  (con DSC) y MT8195 no cambian. `Image-v18.gz` sha256
  `2010b41ddc0920121ede9410a29f49637dd1066355f36e7b01cf9e0f72bab3f7`
  (18.427.322 B; kernel `#9 SMP PREEMPT Fri Jan 1 12:33:06 CET 2027`),
  `boot-v18.img` sha256
  `2290338792a8118e37f1c83cd6bdd5486cc59e1c19538033d7c4a64685fd3dbf`.
  Flasheado: ruta directa activa (`f10=1 f20=1 f2c=0 f30=1`),
  `DSC_CON=0x10` (solo BYPASS, sin EN ni RELAY), `DSI_INTSTA=0x80000790`
  sin `BUFFER_UNDERRUN` ni `INP_UNFINISH`, `FRAME_DONE` vuelve a activarse
  tras borrarlo, sin `commit wait timed out`; el capitan confirma que la
  pantalla fisica muestra la terminal/consola con fondo blanco
  (`capturas/v18-serial/`).
- Estado v19 (2027-01-02): parche nuevo
  `0007-input-focaltech-add-ft8720m-spi-driver.patch`: driver FocalTech
  FT8720M/FT8719 por SPI (v2, multi-touch B), lee `focaltech_ft8720m.fw`, sube
  pram (63996 B) y dram (4904 B), y arranca la tarea de firmware. Aplicado en
  el arbol de build junto a 0001-0006; `build.sh` aplica 0001-0007. `Image-v19.gz`
  sha256 `63c4de38a55ce504b703d852c59db34eb4c0a06e983452b3e56f30b9870f2caf`
  (kernel `#10 SMP PREEMPT Sat Jan 2 00:39:21 CET 2027`), `boot-v19.img`
  sha256 `807282222631a51b24694adb3db3915041d0185eff2e4018b528a082437df02f`.
  Flasheado: el driver enlaza y crea `fts_ts` en `/dev/input/event3`; el ROM
  bootloader contesta (`0x87 0x20`), pero sin firmware el chip id es `0xef` y
  no hay eventos (`capturas/v19-tactil/`).
- Estado v20 (2027-01-02): mismo kernel `#10` y `Image-v19.gz`; initramfs
  `cannong-initramfs-v20.cpio.gz` sha256
  `39a73f17508762aadcb46ed96d634405fc2684ec0edd6003f84c8203315e6a7c`
  (3.596.299 B) con `lib/firmware/focaltech_ft8720m.fw` (180.224 B, copia de
  `focaltech_ts_fw_xinli3th.bin`, fuera del repo); `boot-v20.img` sha256
  `f721f1e94e4559c6f3ed1ff8ce117621547ce41b446ac122f1bad372b6f910b6`
  (67.108.864 B). Flasheado: el firmware se carga (`fw loaded: 180224 bytes`,
  pram 63996, dram 4904, ECC OK, `firmware started, chip id 87`, `fw task
  done`) y llegan eventos por `/dev/input/event3` (`EV_ABS` 0x2f slot, 0x35 X,
  0x36 Y, 0x39 tracking id, 0x30 touch major; `EV_KEY` 0x14a BTN_TOUCH).
  Capturas en `capturas/v20-tactil/`; detalle en `reportes/2027-01-02-tactil.md`.
- Estado v21 (2027-01-02): revision del driver con trazas de estado SPI. La
  escritura a `0x55` devuelve estado `03` y todas las lecturas `0b`, boot id
  `00 00`; el probe falla con `-ENODEV: FocalTech FT8720M not found` y
  `spi4.0` queda sin driver. `boot-v21-touch.img` sha256
  `4833fd2b49947bdc861568c4f2c3b7468c7f7e790a079ba78f5954283845d852`.
  Captura en `capturas/v21-serial/`.
- Estado v22 (2027-01-02): mas trazas de transferencia (velocidad, tx, rx);
  mismas lecturas en blanco y mismo `-ENODEV`. `boot-v22-touch.img` sha256
  `80aefca0d73ae2c5a5824c89fb6ce1b54a97ca98dce8d9205ac1a3304cd42117`.
  Captura en `capturas/v22-serial/`.
- Estado v23 (2027-01-02): el driver identifica el chip por el ROM bootloader
  (`boot id 87 20`), pero los registros de aplicacion siguen en `0xef` y el
  probe espera hasta `-ETIMEDOUT: touch firmware did not start` (probe -110).
  `boot-v23-touch.img` sha256
  `cf32d4d1791129d5799ac9f508ba443d92d773bacaa7f4e6c2f2629ebd1349bf`.
  Captura en `capturas/v23-serial/`.
- Estado v24 (2027-01-02): el probe ya no exige que el firmware arranque; el
  driver enlaza y crea `fts_ts` en `/dev/input/event3` con `firmware 0xef`,
  sin eventos. `boot-v24-touch.img` sha256
  `10c6caf23daeb0ec0a0369657f733b5948388a371849045efa9fe0b67e73cdbe`.
  Captura en `capturas/v24-serial/`.
- Estado v25 (2027-01-02): el driver incorpora la subida de firmware a RAM por
  el ROM bootloader (PRAM/DRAM con ECC) leyendo `focaltech_ft8720m.fw`, y la
  config lleva `CONFIG_EXTRA_FIRMWARE="focaltech_ft8720m.fw"` con un archivo de
  muestra. La captura solo muestra la shell de depuracion de postmarketOS con
  pstore vacio. `boot-v25-touch.img` sha256
  `ebfe6a424cd181db29522326edd62ddb2aa3e3cf96172d2b6553ab2973e226f4`.
  Captura en `capturas/v25-pstore/`.
- Estado v26 / v26b (2027-01-02): la tarea de firmware a los 15 s no encuentra
  el archivo (`Direct firmware load for focaltech_ft8720m.fw failed with error
  -2`). `boot-v26-touch.img` sha256
  `feb38e33b89e9b33f8cd683cdda918b4a3969655214319e5fc825624fd671637`;
  `boot-v26b-touch.img` sha256
  `6fc372c552a9c9e51a91e28c17fa3b9db85a6730d2c3e6b8b6b4e5449196de83`.
  Captura en `capturas/v26b-serial/`.
- Estado v27 (2027-01-02): muestra de firmware (131.072 B) anadida al
  initramfs: se sube (`fw loaded: 131072 bytes`, pram 123464, dram 16022),
  pero el ECC no cuadra (`ecc mismatch at 000000 len 123464: host ffa9 tp
  16ea`) y la subida falla con -5. `boot-v27-touch.img` sha256
  `24ead548a4c4fb904f47a6ffd976c7a2943a012cffa701abec5acd092f0e8a77`.
  Captura en `capturas/v27-serial/`.
- Estado v28 (2027-01-02): sondas de ECC en bloques mas pequenos de la
  muestra dan `DIFF` en casi todas (la ultima que cuadra es `00f124 len 61732
  host 0941 tp 0941 ok`); la subida falla con -5. `boot-v28-touch.img` sha256
  `a9441b918f546123ad9c85a2c4eecbd63678a916f9ecce52ce9574e3ef3d1863`.
  Captura en `capturas/v28-serial/`.
- Estado v29 (2027-01-02): firmware real `focaltech_ft8720m.fw` (180.224 B,
  copia de `focaltech_ts_fw_xinli3th.bin`, fuera del repo): `fw loaded: 180224
  bytes`, pram 63996, dram 4904, `ecc ok at 000000 len 63996: e656`, `ecc ok
  at 000000 len 4904: e785`, `firmware started, chip id 87`, `fw task done`;
  al tocar el teclado en pantalla el tactil responde en la
  pantalla fisica. `boot-v29-touch.img` sha256
  `c9aafe72a13b0f31f04ca105cbd08883defc3de3ae04442401c05cbe720047df`.
  Capturas en `capturas/v29-serial/` y `capturas/v29-touch/`.
- Estado v30 (2027-01-02): mismo comportamiento que v29; solo los diagnosticos
  del driver pasan a `dev_dbg`, el probe ya no lee el chip ni el firmware y se
  corrige el texto de Kconfig. El firmware se inyecta en el initramfs con
  `FIRMWARE_DIR` (`usr/lib/firmware/focaltech_ft8720m.fw`, nunca como `lib`).
  `Image-v30.gz` sha256
  `c16a88bb8951082c5841f573a00694fd28ce1e42d7c536940e30d24fe3759f8c`;
  `boot-v30-touch.img` sha256
  `3657168584bf949c714d1daac83fc89c34da7fe37e13ced4274f4244b84faed6`.
  Flasheado con fastboot (kernel `#11`): `FocalTech FT8720M touchscreen
  ready`, `firmware started, chip id 87` a los 16,1 s, `fts_ts` en
  `/dev/input/event3` e IRQ 28 `fts_ts`; tactil confirmado en la pantalla fisica. Captura en `capturas/v30-serial/`.
- Estado v31 y v32 (2027-01-02): mismo kernel v30 (`Image.gz` sha256
  `c16a88bb8951082c5841f573a00694fd28ce1e42d7c536940e30d24fe3759f8c`) y
  mismo DTB (sha256 `bd635ccd7978dbb6be81a4f5cf745aa805891473cd7a8988a49a0d9ed0df47fb`)
  en Cheip OS (H4). `boot-cheip-v31.img` sha256
  `2b566b713d2b1893a8a732dde372b685f08e3f000035800dbfb27c8b2034856e`
  (initramfs pmOS con `pmos.debug-shell`): el driver pide
  `focaltech_ft8720m.fw` a los 15,8 s, antes de montar el rootfs, porque el
  initramfs de pmOS fija `firmware_class.path=/lib/firmware/postmarketos` y la
  espera de `pmos.debug-shell` retrasa el montaje; falla con -2.
  `boot-cheip-v32.img` sha256
  `7d282fa999db47f02a299c842edd74fe7839e7684f88a8d3022f1e42288c3b2d`: mismo
  kernel y DTB; el initramfs (sha256
  `d5f2a477758ead65fa7deaf793700d2569ef048ddd52438acdd223fea6a5d40d`, 10.894.477 B)
  lleva `focaltech_ft8720m.fw` en `/lib/firmware/postmarketos/` y el rootfs
  tambien lo tiene en `/usr/lib/firmware/postmarketos/`. Dentro de Cheip OS:
  `FocalTech FT8720M touchscreen ready`, `firmware started, chip id 87` a los
  16,1 s, `fts_ts` en `/dev/input/event3`, IRQ 28 `fts_ts`; tactil confirmado
  dentro de Cheip OS en la pantalla fisica. Capturas en
  `capturas/v31-cheip-serial/` y `capturas/v32-cheip-serial/`.

## Serie de parches (se numeran cuando existen: `0001-...patch`)

1. `0001-arm64-dts-mediatek-add-xiaomi-cannong.patch` - DTS de placa (hecho y
   regenerado en v10, 859 lineas, sha256
   `5fcd44e61c8808840394bd769903a8379d541a33bbddf90458eb6aee13e1116c`;
   compilado y probado hasta la shell del initramfs; DTS sin cambios en v9 y
   `regulator-always-on` en v10).
2. `0002-drm-simpledrm-map-System-RAM-framebuffer-via-memremap.patch` - mapea
   el framebuffer de LK con `devm_memremap(..., MEMREMAP_WB)` cuando cae en
   `System RAM` (`map non-reusable`, sin `no-map`) en vez de `devm_ioremap_wc`
   (hecho y probado en v9, 49 lineas, sha256
   `d28825366843722c17fc0dc9c0194747bbea8a91617b8132d9da8be39023f78e`; hace
   falta en el arbol antes de compilar el kernel de v9 en adelante, o el
   warning de `ioremap` y el probe -12 vuelven).
3. Panel J22 y backlight: `0003-drm-panel-add-j22-43-03-0c-vdo-panel-driver.patch`
   (driver J22 con reset GPIO86, init DCS y modo 1080x2340, portado de
   `panel_j22_43_03_0c_vdo.c` del GPL) y
   `0004-backlight-add-lm36273-lcd-bias-and-backlight-driver.patch` (LM36273
   en i2c7@0x11, bias VPOS/VNEG y backlight 0..2047, portado de
   `leds-lm36273.c`/`.h` del GPL). Probados en v11-v13: enlazan y el panel
   responde DCS; el panel fisico sigue gris uniforme.
4. `0005-drm-mediatek-mtk-dsi-mt6853-use-vendor-vdo-timing.patch` - temporizacion
   VDO no-DSC de MT6853 como el GPL (v14, flasheado).
5. `0006-drm-mediatek-mt6853-route-non-dsc-panels-directly-dither-to-dsi.patch` -
   ruta directa DITHER0 -> DSI0 (bypass de SPR0) para paneles sin DSC en
   MT6853: `mtk_crtc_bypass_dsc()` en `mtk_crtc.c` y rutas directas en
   `mt6853-mmsys.h` (`0xf20=BIT(0)`, `0xf2c=0`, `0xf10=BIT(0)`, `0xf30=1`).
   Probado en v18 (flasheado, kernel `#9`), la pantalla fisica muestra la
   terminal/consola con fondo blanco (145 lineas, sha256
   `f9ffe31233abbd1812c2d5b6152d29dff2ec7cabc7e83d579b7244a59833715f`);
   sustituye al 0006 relay de v17 (ya no esta en la serie). PECM30 (con
   DSC) y MT8195 no cambian.
6. `0007-input-focaltech-add-ft8720m-spi-driver.patch` - driver FocalTech
   FT8720M/FT8719 por SPI (multi-touch B, firmware `focaltech_ft8720m.fw`,
   pram 63996 B y dram 4904 B, subida de firmware a RAM por el ROM bootloader
   con ECC; 766 lineas, sha256
   `2c948d7ad6cace808f960fdb699c6362438f25d076b2e330fd34b51316821f66`, sha512
   `852159334dfe3ace741ba545622f890e2c35d0039a22fea84405fa9f487e133467edba72744b8c4df90c9598a64c640c7884cba11e2d8ff33144559112538a6b`).
   Probado en v19-v24 (identifica el chip, sube el firmware y crea `fts_ts`
   en `/dev/input/event3`), v25-v28 (subida de firmware a RAM con ECC), v29-v30
   (firmware real, chip id 0x87, el tactil funciona en la pantalla fisica) y
   v31-v32 (mismo kernel dentro de Cheip OS; en v32 el tactil funciona en la
   interfaz).
   `edt-ft5x06` no cubre este modelo.
7. Wi-Fi MT6631 / BT connac1x, audio MT6359, Panfrost, sensores (ver
   `docs/DRIVERS-cannong.md`).

## Como reproducir (WSL Ubuntu 24.04)

- Todo el proceso (tarball fijado, sha512, patch, config, Image.gz, DTB,
  initramfs y `boot-mainline.img`) esta en `devices/xiaomi-cannong/build.sh`.
  La copia del kernel usada en esta sesion esta en `~/cannong-build/linux`.
- A mano (esquema):

    make -C linux O=~/cannong-build/out-cannong ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- cannong_defconfig
    make -C linux O=~/cannong-build/out-cannong ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- olddefconfig
    make -C linux O=~/cannong-build/out-cannong ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- -j8 Image.gz mediatek/mt6853-cannong.dtb

## Pistas del volcado stock (fuente: `cannong-dump/android-stock/`)

- `device-tree/chosen/bootargs`: `LCM_name=dsi_vdo_j22_43_03_0c_lcm_drv`,
  `console=tty0 console=ttyS0,921600n1`, `ramoops.mem_address=0x4d010000
  ramoops.mem_size=0xe0000 ramoops.console_size=0x40000 ramoops.pmsg_size=0x10000`,
  `androidboot.boot_devices=...11270000.ufshci`.
- `device-tree/ts_focal`: `focaltech,fts`, IRQ GPIO14, reset GPIO15.
- `device-tree/dsi@14013000/panel3@0`: `j22_43_03_0c,vdo`, reset GPIO86, bias
  GPIO137/138.
- `device-tree/sound`: `mediatek,mt6853-mt6359-sound`.
- Kernel GPL para contrastar: `xiaomi-mt6853-devs/android_kernel_xiaomi_cannon` (lineage-20).
