#!/usr/bin/env python3
import struct
import os

boot_path = r'd:\cheip-os\boot-extract.img'

with open(boot_path, 'rb') as f:
    data = f.read()

print(f'Total boot image size: {len(data)} bytes ({len(data)/1024/1024:.1f} MB)')

# Search for FDT magic throughout the entire image
fdt_magic_be = 0xd000000d

print(f'\\nSearching for FDT magic (big-endian 0xd000000d)...')
fdt_offsets = []
for i in range(len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == fdt_magic_be:
        fdt_offsets.append(i)

if not fdt_offsets:
    print('  Not found in entire image')
    print('Searching for FDT magic (little-endian)...')
    for i in range(len(data) - 4):
        val = struct.unpack('<I', data[i:i+4])[0]
        if val == 0xd000000d:
            fdt_offsets.append(i)

if not fdt_offsets:
    print('  Not found in entire image either')
else:
    print(f'\\nTotal FDT magic found: {len(fdt_offsets)}')
    # Show the first few offsets
    for off in fdt_offsets[:5]:
        # Read the DTB total size
        dtb_total_size = struct.unpack('>I', data[off+4:off+8])[0]
        print(f'  Offset {off} (0x{off:x}): DTB total size = {dtb_total_size} bytes')
        # Print a snippet of the DTB
        dtb_snippet = data[off:off+64]
        print(f'  DTB snippet (first 64 bytes hex): {dtb_snippet.hex()}')
        # Try to interpret as DTC header
        dtb_magic = struct.unpack('>I', dtb_snippet[0:4])[0]
        print(f'  DTB magic: {dtb_magic:#x}')

# Also look at the kernel command line area
print(f'\\n--- Kernel command line area ---')
# Find "console=" or "androidboot" strings
for search_str in [b'console=', b'androidboot']:
    idx = data.find(search_str)
    if idx >= 0:
        decoded = search_str.decode(errors="replace")
        print(f'  Found "{decoded}" at offset {idx}')
        # Print surrounding context
        start = max(0, idx - 20)
        end = min(len(data), idx + 100)
        context = data[start:end]
        try:
            print(f'  Context: {context}')
        except:
            print(f'  Context (hex): {context.hex()}')

# Check if there's a dtb section at the end of the image
print(f'\\n--- Last 256 bytes of boot image ---')
last_256 = data[-256:]
for i in range(0, len(last_256), 16):
    hex_part = ' '.join(f'{b:02x}' for b in last_256[i:i+16])
    ascii_part = ''.join(chr(b) if 32 <= b < 127 else '.' for b in last_256[i:i+16])
    print(f'  {len(data)-256+i:08x}: {hex_part} {ascii_part}')

# Check various strings
for search_str in [b'device_tree', b'fdt', b'dtb', b'sound']:
    idx = data.find(search_str)
    if idx >= 0:
        decoded = search_str.decode(errors="replace")
        print(f'  Found "{decoded}" at offset {idx}')