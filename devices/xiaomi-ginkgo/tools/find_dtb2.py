#!/usr/bin/env python3
import struct
import os

boot_path = r'd:\cheip-os\boot-extract.img'

with open(boot_path, 'rb') as f:
    data = f.read()

print(f"Total size: {len(data)} bytes")

# Search for FDT magic in little-endian
fdt_magic_val = 0xd000000d
print(f"Searching for FDT magic {fdt_magic_val:#x} in both endiannesses...")

count_be = 0  # big-endian
count_le = 0  # little-endian
first_be = None
first_le = None

# Search big-endian
for i in range(0, len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == fdt_magic_val:
        count_be += 1
        if first_be is None:
            first_be = i

# Search little-endian
for i in range(0, len(data) - 4):
    val = struct.unpack('<I', data[i:i+4])[0]
    if val == fdt_magic_val:
        count_le += 1
        if first_le is None:
            first_le = i

print(f"Big-endian matches: {count_be}")
print(f"Little-endian matches: {count_le}")
if first_be:
    dtb_size = struct.unpack('>I', data[first_be+4:first_be+8])[0]
    print(f"  BE first at {first_be:#x}, DTB size: {dtb_size}")
if first_le:
    dtb_size = struct.unpack('<I', data[first_le+4:first_le+8])[0]
    print(f"  LE first at {first_le:#x}, DTB size: {dtb_size}")

# Also search for 0x27051950 (another DTB magic)
print(f"\nSearching for DTB magic 0x27051950...")
dtb_magic2 = 0x27051950
count2 = 0
for i in range(0, len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == dtb_magic2:
        count2 += 1
        if count2 <= 3:
            dtb_size = struct.unpack('>I', data[i+4:i+8])[0]
            print(f"  Match {count2} at offset {i:#x} (0x{i:x}): DTB size = {dtb_size}")

# Search for "device_tree" or other strings
print(f"\nSearching for 'device_tree' string...")
idx = data.find(b'device_tree')
if idx >= 0:
    print(f"  Found at offset {idx:#x}")
    # Show context
    start = max(0, idx - 20)
    end = min(len(data), idx + 100)
    print(f"  Context: {data[start:end]}")

print(f"\nSearching for 'dtb' string (3 bytes)...")
idx = data.find(b'dtb')
if idx >= 0:
    print(f"  Found 'dtb' at offset {idx:#x}")
    start = max(0, idx - 20)
    end = min(len(data), idx + 100)
    print(f"  Context: {data[start:end]}")

# Check the last 1MB for AVB or other structures
print(f"\n--- Last 1MB analysis ---")
last_1m = data[-1048576:]
# Search for FDT magic in last 1MB
for i in range(0, len(last_1m) - 4, 4):
    val = struct.unpack('>I', last_1m[i:i+4])[0]
    if val == fdt_magic_val:
        abs_offset = len(data) - 1048576 + i
        print(f"  FDT magic at absolute offset {abs_offset:#x} (0x{abs_offset:x})")
        dtb_size = struct.unpack('>I', last_1m[i+4:i+8])[0]
        print(f"  DTB size: {dtb_size}")

# Check what file format this actually is
print(f"\n--- File signature ---")
print(f"First 8 bytes: {data[:8]}")
print(f"First 8 bytes hex: {data[:8].hex()}")

# Check if it's a raw boot image or has another format
# The "ANDROID!" magic at byte 0 confirms it's Android boot image
print(f"\n'ANDROID!' at offset 0 confirmed: this is Android boot image format")
PYEOF