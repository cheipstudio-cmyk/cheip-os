# Hardware del Xiaomi Redmi Note 9T (cannong)

Datos leidos del telefono el 2026-12-30 con ADB + root (Magisk). La evidencia
cruda esta en `cannong-dump/android-stock/` y `cannong-dump/miui/rom/vendor-extract/`
(fuera del repo). Esto es un resumen; si algo no cuadra, manda la evidencia.

## Identidad

| Dato | Valor | Evidencia |
|---|---|---|
| Modelo | `M2007J22G`, codename `cannong` | `00-identidad.txt`, `ESTADO.md` |
| Android / build | 12 / `V14.0.4.0.SJEMIXM` (MIUI 14 Global) | `00-identidad.txt` |
| Kernel stock | 4.14.186 | `00-identidad.txt`, `config-stock.txt` |
| SoC | MT6853T; DT: `model = "MT6853T"`, `compatible = "mediatek,MT6853"` | `device-tree/model`, `device-tree/compatible` |
| Plataforma / hardware | `ro.board.platform=mt6853` | `00-identidad.txt` |
| Bootloader | desbloqueado: `unlocked: yes`, `ro.boot.flash.locked=0`, `verifiedbootstate=orange`, anti-rollback `anti: 1` | `ESTADO.md` |
| Magisk | 31.1 (`31.1:MAGISK:R`) en `boot`, root ADB concedido por `rootfix` | `ESTADO.md` |
| Particiones | A-only con `super` dinamico (boot, dtbo, lk, lk2, tee1/2, sspm_1/2, gz1/2, scp1/2, mcupm_1/2, dpm_1/2, pi_img, logo, spmfw, preloader, expdb, metadata, misc...) | `cannong-dump/miui/rom/flash_all.sh` |
| Tamano de `boot` | 64 MB (las imagenes Magisk de `cannong-dump/magisk/` ocupan 65536 KB) | `magisk_*.img` |

## Arranque y logs (lo que comparte con PECM30, OPPO A72 MT6853)

`chosen/bootargs` de cannong (en `device-tree/chosen/bootargs`):

- `console=tty0 console=ttyS0,921600n1` (el puerto serie fisico no esta cableado en el telefono).
- **ramoops/pstore**: `ramoops.mem_address=0x4d010000 ramoops.mem_size=0xe0000
  ramoops.console_size=0x40000 ramoops.pmsg_size=0x10000`. Son **las mismas
  direcciones** que usa mt6853-mainline para PECM30 (`docs/pecm30-first-boot.md`).
- `LCM_name=dsi_vdo_j22_43_03_0c_lcm_drv` (panel J22, modo video).
- `androidboot.boot_devices=bootdevice,soc/11230000.mmc,11230000.mmc,soc/11270000.ufshci,11270000.ufshci`.
- `buildvariant=user`, `androidboot.vbmeta.device_state=unlocked`.

Consecuencia practica: el plan de logs sin UART de PECM30 (ramoops identico +
`simple-framebuffer` + consola por USB ACM/ECM) es trasladable a cannong
sin cambiar direcciones.

## Pantalla y tactil

| Dato | Valor | Evidencia |
|---|---|---|
| Resolucion / refresco | 1080 x 2340, 60 Hz (un solo modo) | `01-panel.txt` |
| Panel | `LCM_name=dsi_vdo_j22_43_03_0c_lcm_drv`; DSI `14013000.dsi` (`mediatek,mt6853-dsi`) | `device-tree/chosen/bootargs`, `device-tree/dsi@14013000` |
| Firmware de panel candidato en vendor | `FT8719_J22_TestINI.ini`, `FT8720M_J22_TestINI.ini` (FocalTech, "J22") | `vendor-extract/firmware/` |
| Tactil | `focaltech,fts` en SPI4 `11018000.spi4`, `/dev/input/event2`; nodos `touch`, `ts_focal`, `ts_novatek`, `xiaomi_touch` | `02-tactil.txt`, `device-tree/ts_focal`, `ESTADO.md` |
| Teclas | `mtk-kpd`, `/dev/input/event1` | `ESTADO.md` |

**Pendiente de confirmar**: si el panel es FT8720M (o NT36672C/otro) y su
inicializacion (secuencia DCS, backlight). Sale de comparar el driver vendor
(`vendor-extract/etc`, modulos) y el kernel GPL de cannon/cannong.

## Energia, audio, conectividad

| Bloque | Valor | Evidencia |
|---|---|---|
| PMIC | MT6359 (`mt6359_snd`, `mt6359_gauge`), `mt6359-accdet` | `device-tree/mt6359_gauge`, `03-audio.txt` |
| Carga / USB | MT6360 sub-PMIC (`mt6360_pmu_chg`, `flashlights_mt6360`), `rt-pd-manager`, `pd_adapter` | `dmesg-full.txt`, `device-tree/` |
| Audio | `mediatek,mt6853-mt6359-sound`; amplificadores aw8622/aw87359/aw87519 en firmware vendor | `device-tree/sound`, `vendor-extract/firmware` |
| Wi-Fi | MediaTek MT6631 (`soc2_0`), modulos vendor `wlan_drv_gen4m.ko`, `wmt_drv.ko`, `wmt_chrdev_wifi.ko`, `connfem.ko` | `logcat-full.txt`, `vendor-extract/modules-stock/` |
| Bluetooth | `bt_drv_connac1x.ko`; FM `fmradio_drv_mt6631_6635.ko`; GPS `gps_drv.ko` | `07-kernel.txt` |
| Sensores | bmi220 (accel + giro), akm09918 (magnetometro), luz/proximidad MTK | `05-camaras-sensores.txt` |
| Camaras | 5 dispositivos en Camera Provider HAL v2.6 | `05-camaras-sensores.txt` |
| Almacenamiento | UFS (`ufshcd bootdevice`, `11270000.ufshci`) | `dmesg-full.txt`, `bootargs` |

## Firmware y modulos stock extraidos

En `cannong-dump/miui/rom/vendor-extract/` hay `etc/` (550 MB), `firmware/` (117
archivos) y `modules-stock/` (11 MB). Se sacaron de `super.img` con
`cannong-extract.py` (ver `ESTADO.md` seccion 6). **Nada de esto se sube al repo.**

## Fuente GPL del kernel stock

`xiaomi-mt6853-devs/android_kernel_xiaomi_cannon` (lineage-20) y
`AOSP-on-Cannon/kernel_xiaomi_cannon`: kernel 4.14 de Xiaomi para cannon/cannong
(defconfig + DTS stock). Se consulta, no se commitea.

## Lo que aun no sabemos (lista de comprobacion)

- Driver exacto del panel J22 y sus secuencias on/off.
- Consumo/charger: si el driver mainline de MT6360 (en mt6853-mainline) encaja tal cual.
- Disposicion de antenas/Wi-Fi NVRAM (particion `nvdata`/`nvram`, `WIFI` en vendor?).
- Modem: disposicion de particiones `md1img`/`md2img`/`nvdata`/`nvcfg`.
- `fastboot boot` en el LK de cannong (en PECM30 no existe; no usarlo sin comprobar).
