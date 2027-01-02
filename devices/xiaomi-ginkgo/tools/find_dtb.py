#!/usr/bin/env python3
import struct
import os

boot_path = r'd:\cheip-os\boot-extract.img'

with open(boot_path, 'rb') as f:
    data = f.read()

print(f"Total size: {len(data)} bytes")

# Search for FDT magic everywhere
fdt_magic = 0xd000000d
print(f"Searching for FDT magic 0xd000000d (big-endian)...")

count = 0
first_offset = None
for i in range(0, len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == fdt_magic:
        count += 1
        if first_offset is None:
            first_offset = i
        if count <= 3:
            dtb_size = struct.unpack('>I', data[i+4:i+8])[0]
            print(f"  Match {count} at offset {i:#x} (0x{i:x}): DTB size = {dtb_size}")

print(f"\nTotal matches: {count}")
if first_offset:
    print(f"First match at: {first_offset:#x} (0x{first_offset:x})")
    
    # Show context around first match
    start = max(0, first_offset - 16)
    end = min(len(data), first_offset + 256)
    chunk = data[start:end]
    print(f"\nContext around first match:")
    for i in range(0, len(chunk), 16):
        hex_part = ' '.join(f'{b:02x}' for b in chunk[i:i+16])
        ascii_part = ''.join(chr(b) if 32 <= b < 127 else '.' for b in chunk[i:i+16])
        abs_off = start + i
        print(f"  {abs_off:08x}: {hex_part} {ascii_part}")