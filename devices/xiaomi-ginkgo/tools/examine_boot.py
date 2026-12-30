#!/usr/bin/env python3
import struct
import os

boot_path = r'd:\cheip-os\boot-extract.img'

with open(boot_path, 'rb') as f:
    data = f.read(512)  # Read first 512 bytes

# Android boot image header (64 bytes)
header = data[:64]
# Parse the header fields
magic = header[0:4]
print(f'Magic (4 bytes): {magic.hex()}')

# Try little-endian
le_magic = struct.unpack('<I', magic)[0]
be_magic = struct.unpack('>I', magic)[0]
print(f'Magic LE: {le_magic:#x}')
print(f'Magic BE: {be_magic:#x}')

# Full header fields per Android format
entry_point = struct.unpack('>I', header[4:8])[0]
kernel_size = struct.unpack('>I', header[8:12])[0]
ramdisk_size = struct.unpack('>I', header[12:16])[0]
tags_offset = struct.unpack('>I', header[16:20])[0]
kernel_addr = struct.unpack('>I', header[20:24])[0]
ramdisk_addr = struct.unpack('>I', header[24:28])[0]
dtb_addr = struct.unpack('>I', header[28:32])[0]
print(f'Entry point: {entry_point:#x}')
print(f'Kernel size: {kernel_size:#x} ({kernel_size} bytes)')
print(f'Ramdisk size: {ramdisk_size:#x} ({ramdisk_size} bytes)')
print(f'Tags offset: {tags_offset:#x}')
print(f'Kernel addr: {kernel_addr:#x}')
print(f'Ramdisk addr: {ramdisk_addr:#x}')
print(f'DTB addr: {dtb_addr:#x}')

# The rest of the header (32-64 bytes)
page_size = struct.unpack('>I', header[32:36])[0]
print(f'Page size: {page_size:#x}')
print(f'Reserved: {header[36:64].hex()}')

# Now search for FDT magic anywhere in the image
fdt_magic = 0xd000000d
print(f'\\nSearching for FDT magic (0xd000000d big-endian)...')
found = False
# Search in entire file
for i in range(len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == fdt_magic:
        print(f'  Found FDT magic at offset {i} (0x{i:x})')
        found = True
        break

if not found:
    print('  Not found in first 512 bytes')
    # Try little-endian
    print('Searching for FDT magic (little-endian 0xd000000d)...')
    for i in range(len(data) - 4):
        val = struct.unpack('<I', data[i:i+4])[0]
        if val == fdt_magic:
            print(f'  Found FDT magic at offset {i} (0x{i:x})')
            found = True
            break
    
    if not found:
        print('  Not found in first 512 bytes either')

# Also print what's at various offsets
print(f'\\n--- Key offsets in boot image ---')
print(f'Offset 0x00-0x07 (magic): {data[0:8].hex()} = {data[0:8]}')
print(f'Offset 0x10-0x13 (console): {data[0x10:0x14]}')
print(f'Offset 0x14-0x18: {data[0x14:0x18]}')
print(f'Offset 0x18-0x1c: {data[0x18:0x1c]}')
print(f'Offset 0x1c-0x20: {data[0x1c:0x20]}')