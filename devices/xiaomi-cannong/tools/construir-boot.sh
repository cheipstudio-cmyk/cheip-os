#!/usr/bin/env bash
# Empaqueta un boot.img Android v2 a partir del kernel mainline de cannong.
# Uso:
#   KERNEL_OUT=<dir O= del build> DTB=<ruta mt6853-cannong.dtb> INITRAMFS=<cpio.gz> \
#     bash devices/xiaomi-cannong/tools/construir-boot.sh artefactos/boot-mainline.img
#
# Direcciones de carga: LEIDAS de la boot stock de cannong
# (cannong-dump/miui/rom/.../images/boot.img, cabecera v2, header_size 1660):
#   base          0x40000000
#   kernel_offset 0x00080000  (kernel_addr 0x40080000)
#   ramdisk_offset 0x07c80000 (ramdisk_addr 0x47c80000)
#   tags_offset  0x0bc80000   (tags_addr 0x4bc80000)
#   dtb_offset   0x0bc80000   (dtb_addr  0x4bc80000)
# Coinciden con las de PECM30, pero estan comprobadas en la boot de cannong.
# Se pueden cambiar por entorno si una ROM futura las cambia.
set -euo pipefail
OUT="${1:-}"
if [ -z "$OUT" ]; then
  echo "uso: KERNEL_OUT=... DTB=... INITRAMFS=... bash tools/construir-boot.sh <salida.img>"
  exit 2
fi
: "${KERNEL_OUT:?falta KERNEL_OUT (directorio O= del build del kernel)}"
: "${DTB:?falta DTB (mt6853-cannong.dtb)}"
: "${INITRAMFS:?falta INITRAMFS (initramfs .cpio.gz)}"
KERNEL_IMG="${KERNEL_IMG:-$KERNEL_OUT/arch/arm64/boot/Image.gz}"
[ -f "$KERNEL_IMG" ] || { echo "ERROR: no existe $KERNEL_IMG"; exit 1; }
[ -f "$DTB" ] || { echo "ERROR: no existe $DTB"; exit 1; }
[ -f "$INITRAMFS" ] || { echo "ERROR: no existe $INITRAMFS"; exit 1; }
for t in mkbootimg fdtput dtc; do
  command -v "$t" >/dev/null 2>&1 || { echo "ERROR: falta $t"; exit 1; }
done

BASE_ADDR="${BASE_ADDR:-0x40000000}"
if [ -z "${KERNEL_OFFSET:-}" ]; then
  # La boot stock usa 0x80000 (kernel 4.14), pero un Image moderno lleva
  # text_offset 0 en su cabecera y colocado en 0x80000 da aviso de alineacion
  # (ver build-pecm30-boot.sh): se lee de la cabecera del Image sin comprimir.
  IMG_RAW="${KERNEL_IMG%.gz}"
  if [ -f "$IMG_RAW" ] && [ "$(dd if="$IMG_RAW" bs=1 skip=56 count=4 2>/dev/null)" = "ARMd" ]; then
    KERNEL_OFFSET="$(od -An -tx8 -j8 -N8 "$IMG_RAW" | tr -d ' \n')"
    KERNEL_OFFSET="0x${KERNEL_OFFSET#0x}"
    KERNEL_OFFSET="$(printf '0x%x' "$((KERNEL_OFFSET))")"
  else
    KERNEL_OFFSET="0x00000000"
  fi
fi
RAMDISK_OFFSET="${RAMDISK_OFFSET:-0x07c80000}"
TAGS_OFFSET="${TAGS_OFFSET:-0x0bc80000}"
DTB_OFFSET="${DTB_OFFSET:-0x0bc80000}"
PAGESIZE="${PAGESIZE:-2048}"
# La boot stock de cannong guarda el campo dtb como tabla DT de Android
# (magic 0xd7b7ab1e, cabecera big-endian de 0x20 B + 1 entrada de 0x20 B + FDT
# en 0x40), no como FDT crudo. LK la parsea como tabla (dtb_idx/dtbo_idx).
# DTB_TABLE=1 (por defecto) envuelve el FDT; DTB_TABLE=0 deja el FDT crudo (v1/v2).
DTB_TABLE="${DTB_TABLE:-1}"
CMDLINE="${CMDLINE:-earlycon console=ttyS0,921600n1 console=tty0 rdinit=/init ignore_loglevel log_buf_len=8M clk_ignore_unused bootopt=64S3,32N2,64N2 ramoops.mem_address=0x4d010000 ramoops.mem_size=0xe0000 ramoops.console_size=0x40000 ramoops.pmsg_size=0x10000}"

# LK no rellena /chosen con el initrd: se inyecta en una copia del DTB, como en
# mt6853-mainline/pecm30-linux-rootfs/scripts/build-pecm30-boot.sh.
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
DTB_PKG="$WORK/mt6853-cannong-boot.dtb"
cp "$DTB" "$DTB_PKG"
RAMDISK_START="$(printf '0x%x' $(( BASE_ADDR + RAMDISK_OFFSET )))"
RAMDISK_SIZE="$(wc -c < "$INITRAMFS" | tr -d ' ')"
RAMDISK_END="$(printf '0x%x' $(( RAMDISK_START + RAMDISK_SIZE )))"
  fdtput -t x "$DTB_PKG" /chosen linux,initrd-start 0x0 "$RAMDISK_START"
  fdtput -t x "$DTB_PKG" /chosen linux,initrd-end 0x0 "$RAMDISK_END"
  dtc -q -I dtb -O dtb -p 0x20000 -o "$DTB_PKG.padded" "$DTB_PKG"
  mv -f "$DTB_PKG.padded" "$DTB_PKG"
  echo "DTB: initrd $RAMDISK_START..$RAMDISK_END inyectado en /chosen"

DTB_BOOT="$DTB_PKG"
if [ "$DTB_TABLE" = 1 ]; then
  command -v python3 >/dev/null 2>&1 || { echo "ERROR: falta python3 para envolver el DTB en tabla DT"; exit 1; }
  python3 - "$DTB_PKG" "$WORK/dtb-table" <<'PY'
import struct, sys
src, dst = sys.argv[1], sys.argv[2]
fdt = bytearray(open(src, 'rb').read())
if fdt[:4] != b'\xd0\x0d\xfe\xed':
    sys.exit('ERROR: %s no es un FDT (magic %s)' % (src, fdt[:4].hex()))
# El dtbo stock de cannong (particion 'dtbo') se aplica con libufdt sobre
# este FDT. libufdt exige /__symbols__ en el DTB principal y que cada
# etiqueta de __fixups__ del dtbo exista ahi; si no, aborta el overlay y LK
# no copia el FDT fusionado a dtb_addr (v5: assert fdt_bootargs con el
# dtb_addr apuntando aun a la cabecera dt_table). El DTB mainline no trae
# __symbols__ ni los nodos Android que el dtbo espera. Se anaden 62 nodos
# stub 'disabled' (sin compatible, el kernel no los sondea) y un nodo
# /__symbols__ que mapea cada etiqueta del dtbo a su stub: el overlay se
# aplica integro bajo /cannong-stub y no toca el arbol real.
ETIQUETAS_DTBO = (
    'PM8008_L1P', 'PM8008_L2P', 'PM8008_L3P', 'PM8008_L4P', 'PM8008_L5P',
    'PM8008_L6P', 'PM8008_L7P', 'accdet', 'auxadc', 'camera_af_hw_node',
    'chosen', 'consys', 'dispsys_config', 'dsi0', 'dsi_te', 'fan53870_l1',
    'fan53870_l2', 'fan53870_l3', 'fan53870_l4', 'fan53870_l5',
    'fan53870_l6', 'fan53870_l7', 'goodix_fp', 'gpio', 'gpio_usage_mapping',
    'i2c0', 'i2c1', 'i2c2', 'i2c3', 'i2c4', 'i2c5', 'i2c6', 'i2c7', 'i2c8',
    'i2c9', 'irtx_pwm', 'kd_camera_hw1', 'keypad', 'md1_sim1_hot_plug_eint',
    'md_auxadc', 'mrdump_ext_rst', 'mt6360_ldo', 'mt6360_pmic', 'mt6360_pmu',
    'mt6360_typec', 'mt_pmic_vcamio_ldo_reg', 'mt_pmic_vtp_ldo_reg', 'mtkfb',
    'odm', 'pio', 'pmic_clock_buffer_ctrl', 'reserved_memory', 'spi1',
    'spi4', 'spi5', 'subpmic_pmu_eint', 'tcpc_pd', 'thermal_message', 'touch',
    'ts_focal', 'ts_novatek', 'xiaomi_touch',
)

def fdt_parse(d):
    (magic, total, off_struct, off_strings, off_rsv, ver, last_ver, cpuid,
     sz_strings, sz_struct) = struct.unpack_from('>10I', d, 0)
    strings = bytes(d[off_strings:off_strings + sz_strings])
    def s_at(o):
        e = strings.find(b'\0', o)
        if e < 0:
            raise SystemExit('ERROR: nombre de propiedad FDT fuera de strings')
        return strings[o:e].decode('utf-8')
    pos = off_struct
    stack = []
    root = None
    while True:
        tok = struct.unpack_from('>I', d, pos)[0]
        pos += 4
        if tok == 1:
            e = d.index(b'\0', pos)
            node = {'name': d[pos:e].decode('utf-8'), 'props': [], 'children': []}
            pos = (e + 1 + 3) & ~3
            if stack:
                stack[-1]['children'].append(node)
            else:
                root = node
            stack.append(node)
        elif tok == 2:
            stack.pop()
        elif tok == 3:
            ln, no = struct.unpack_from('>II', d, pos)
            pos += 8
            val = bytes(d[pos:pos + ln])
            pos = (pos + ln + 3) & ~3
            stack[-1]['props'].append((s_at(no), val))
        elif tok == 4:
            pass
        elif tok == 9:
            break
        else:
            raise SystemExit('ERROR: token FDT inesperado %d en %#x' % (tok, pos))
    return root

def inyectar_simbolos_dtbo(fdt):
    root = fdt_parse(fdt)
    mx = 0
    def walk(n):
        nonlocal mx
        for name, val in n['props']:
            if name in ('phandle', 'linux,phandle') and len(val) == 4:
                v = struct.unpack('>I', val)[0]
                if v != 0xffffffff and v > mx:
                    mx = v
        for ch in n['children']:
            walk(ch)
    walk(root)
    sym = {'name': '__symbols__', 'props': [], 'children': []}
    stub = {'name': 'cannong-stub', 'props': [('status', b'disabled\0')],
            'children': []}
    for i, etiqueta in enumerate(ETIQUETAS_DTBO):
        mx += 1
        nombre = 'stub-%d' % i
        stub['children'].append({'name': nombre,
            'props': [('phandle', struct.pack('>I', mx))], 'children': []})
        sym['props'].append((etiqueta,
            ('/cannong-stub/' + nombre + '\0').encode('utf-8')))
    keep = [c for c in root['children']
            if c['name'] not in ('__symbols__', 'cannong-stub')]
    keep.append(sym)
    keep.append(stub)
    root['children'] = keep
    # Reconstruye struct+strings; conserva cabecera/rsvmap y totalsize (con el
    # relleno de dtc -p) para que el hueco de libfdt siga existiendo.
    (magic, total, off_struct, off_strings, off_rsv, ver, last_ver, cpuid,
     sz_strings, sz_struct) = struct.unpack_from('>10I', fdt, 0)
    strings = bytearray()
    smap = {}
    def str_off(name):
        if name not in smap:
            smap[name] = len(strings)
            strings.extend(name.encode('utf-8') + b'\0')
        return smap[name]
    out = bytearray()
    def pad4():
        while len(out) % 4:
            out.append(0)
    def emit(node):
        out.extend(b'\x00\x00\x00\x01')
        out.extend(node['name'].encode('utf-8') + b'\0')
        pad4()
        for name, val in node['props']:
            out.extend(b'\x00\x00\x00\x03')
            out.extend(struct.pack('>II', len(val), str_off(name)))
            out.extend(val)
            pad4()
        for ch in node['children']:
            emit(ch)
        out.extend(b'\x00\x00\x00\x02')
    emit(root)
    out.extend(b'\x00\x00\x00\x09')
    nuevo = off_struct + len(out) + len(strings)
    if nuevo > total:
        sys.exit('ERROR: FDT con stubs (%d B) no cabe en totalsize %d B' % (nuevo, total))
    buf = bytearray(fdt[:off_struct]) + out + strings + b'\x00' * (total - nuevo)
    struct.pack_into('>I', buf, 4, total)
    struct.pack_into('>I', buf, 8, off_struct)
    struct.pack_into('>I', buf, 12, off_struct + len(out))
    struct.pack_into('>I', buf, 16, off_rsv)
    struct.pack_into('>I', buf, 20, ver)
    struct.pack_into('>I', buf, 24, last_ver)
    struct.pack_into('>I', buf, 28, cpuid)
    struct.pack_into('>I', buf, 32, len(strings))
    struct.pack_into('>I', buf, 36, len(out))
    print('DTB: %d stubs + __symbols__ para el dtbo (phandle max %#x)' % (len(ETIQUETAS_DTBO), mx))
    return buf

fdt = inyectar_simbolos_dtbo(fdt)
# libfdt (LK) solo puede crecer la estructura si hay hueco entre el bloque
# struct y el de strings. dtc -p agrega el relleno al final, no ahi, y LK
# falla al anadir /firmware ('can't add firmware node in device tree' en v4).
# Se reubica el bloque de strings al final para dejar el hueco delante.
(hdr_magic, hdr_total, off_struct, off_strings, off_rsv, ver, last_ver,
 boot_cpu, sz_strings, sz_struct) = struct.unpack_from('>10I', fdt, 0)
if hdr_magic != 0xd00dfeed or hdr_total != len(fdt):
    sys.exit('ERROR: cabecera FDT inesperada (magic=%#x total=%d len=%d)' % (hdr_magic, hdr_total, len(fdt)))
if off_strings < off_struct + sz_struct or off_strings + sz_strings > hdr_total:
    sys.exit('ERROR: bloques FDT incoherentes (struct=%#x+%#x strings=%#x+%#x total=%#x)' % (off_struct, sz_struct, off_strings, sz_strings, hdr_total))
free_now = off_strings - (off_struct + sz_struct)
if free_now < 0x1000:
    strings = bytes(fdt[off_strings:off_strings + sz_strings])
    gap = (hdr_total - (off_struct + sz_struct + sz_strings)) & ~3
    if gap < 0x1000:
        sys.exit('ERROR: FDT sin hueco para libfdt (solo %d B); sube el relleno de dtc' % gap)
    new_off_strings = off_struct + sz_struct + gap
    tail = hdr_total - (new_off_strings + sz_strings)
    fdt = bytearray(fdt[:off_struct + sz_struct])
    fdt += b'\x00' * gap
    fdt += strings
    fdt += b'\x00' * tail
    struct.pack_into('>I', fdt, 12, new_off_strings)
    free_now = gap
print('DTB: hueco libfdt (struct->strings) %d B' % free_now)
pad = (-len(fdt)) % 4
if pad:
    fdt += b'\x00' * pad
    struct.pack_into('>I', fdt, 4, len(fdt))
# Cabecera dt_table identica a la stock: total, hdr 0x20, entry 0x20, 1 entrada,
# entries_off 0x20, page_size 0x800, version 0; entrada: dt_size, dt_offset 0x40.
total = 0x40 + len(fdt)
hdr = struct.pack('>8I', 0xd7b7ab1e, total, 0x20, 0x20, 1, 0x20, 0x800, 0)
ent = struct.pack('>8I', len(fdt), 0x40, 0, 0, 0, 0, 0, 0)
open(dst, 'wb').write(hdr + ent + bytes(fdt))
print('DTB: tabla DT (d7b7ab1e) total %d B, FDT %d B en 0x40' % (total, len(fdt)))
PY
  DTB_BOOT="$WORK/dtb-table"
fi

mkdir -p "$(dirname "$OUT")"
mkbootimg --header_version 2 --pagesize "$PAGESIZE" \
  --base "$BASE_ADDR" --kernel_offset "$KERNEL_OFFSET" \
  --ramdisk_offset "$RAMDISK_OFFSET" --tags_offset "$TAGS_OFFSET" \
  --dtb "$DTB_BOOT" --dtb_offset "$DTB_OFFSET" \
  --kernel "$KERNEL_IMG" --ramdisk "$INITRAMFS" --cmdline "$CMDLINE" \
  --output "$OUT"

# AVB: el LK de cannong no carga la particion 'boot' si la imagen no lleva al
# final el footer AVB ('AVBf', 64 B, big-endian) y el blob vbmeta ('AVB0').
# Sin ellos el resultado de la verificacion AVB no es aceptable y el loader
# salta la carga sin mensaje (hdr_loaded=0 -> panic en boot_info.c:616).
# Con AVB_STOCK_BOOT=<boot.img stock, con footer AVBf> se copia su blob vbmeta,
# se coloca tras la imagen (pagina de ceros en medio, como en la stock), se
# rellena con ceros hasta AVB_PART_SIZE (64 MiB) y se escribe el footer.
AVB_STOCK_BOOT="${AVB_STOCK_BOOT:-}"
AVB_PART_SIZE="${AVB_PART_SIZE:-67108864}"
if [ -n "$AVB_STOCK_BOOT" ]; then
  [ -f "$AVB_STOCK_BOOT" ] || { echo "ERROR: no existe AVB_STOCK_BOOT=$AVB_STOCK_BOOT"; exit 1; }
  python3 - "$OUT" "$AVB_STOCK_BOOT" "$PAGESIZE" "$AVB_PART_SIZE" <<'PY'
import struct, sys
out, donor, pagesize, part = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
img = bytearray(open(out, 'rb').read())
d = open(donor, 'rb').read()
if len(d) != part:
    sys.exit('ERROR: donante %s mide %d B, se esperaba %d' % (donor, len(d), part))
f = d[-64:]
if f[:4] != b'AVBf':
    sys.exit('ERROR: el donante no acaba en footer AVBf')
vmaj, vmin = struct.unpack_from('>II', f, 4)
d_orig, d_voff, d_vsz = struct.unpack_from('>QQQ', f, 12)
if vmaj != 1 or d_vsz <= 0 or d_voff + d_vsz > part - 64:
    sys.exit('ERROR: footer AVB del donante incoherente (v%d.%d off=0x%x sz=0x%x)' % (vmaj, vmin, d_voff, d_vsz))
blob = d[d_voff:d_voff + d_vsz]
if blob[:4] != b'AVB0':
    sys.exit('ERROR: el blob del donante no empieza por AVB0')
if len(img) % pagesize:
    img += b'\x00' * (pagesize - len(img) % pagesize)
orig = len(img)
voff = orig + pagesize
if voff + len(blob) > part - 64:
    sys.exit('ERROR: imagen (%d B) + vbmeta (0x%x B) no caben en %d B' % (orig, len(blob), part))
img = bytes(img) + b'\x00' * (voff - orig) + blob
img += b'\x00' * (part - 64 - len(img))
footer = struct.pack('>4sIIQQQ28s', b'AVBf', 1, 0, orig, voff, len(blob), b'\x00' * 28)
assert len(footer) == 64
open(out, 'wb').write(img + footer)
print('AVB: original %d B, vbmeta 0x%x..0x%x (%d B), footer en 0x%x, total %d B' % (orig, voff, voff + len(blob), len(blob), part - 64, part))
PY
else
  echo "AVISO: sin AVB_STOCK_BOOT no se anade footer AVB; el LK de cannong no cargara esta boot (v1/v2/v3 fallaron por eso)."
fi
echo "generado: $OUT ($(wc -c < "$OUT" | tr -d ' ') bytes)"
if command -v unpack_bootimg >/dev/null 2>&1; then
  echo "--- cabecera (unpack_bootimg) ---"
  unpack_bootimg --boot_img "$OUT" 2>&1 | head -25 || true
fi
echo "Esperado: kernel 0x40000000 (o 0x40080000 si KERNEL_OFFSET=0x80000), ramdisk 0x47c80000, tags/dtb 0x4bc80000, header v2, page 2048."
