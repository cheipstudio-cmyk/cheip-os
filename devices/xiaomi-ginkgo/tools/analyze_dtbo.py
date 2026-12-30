#!/usr/bin/env python3
import struct
import os

dtbo_path = r'd:\cheip-os\dtbo.img'

with open(dtbo_path, 'rb') as f:
    data = f.read()

print(f"DTBO image size: {len(data)} bytes ({len(data)/1024/1024:.1f} MB)")

# Check the magic
magic = data[:4]
print(f"Magic: {magic}")

# Try to find FDT magic
fdt_magic = 0xd000000d
count = 0
for i in range(0, len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == fdt_magic:
        count += 1
        if count <= 3:
            dtb_size = struct.unpack('>I', data[i+4:i+8])[0]
            print(f"FDT magic at offset {i:#x}: DTB size = {dtb_size}")

# If no FDT magic, check the DTBO header
if len(data) >= 64:
    print(f"\n=== DTBO Header (first 64 bytes) ===")
    header_magic = data[:4]
    print(f"Header magic: {header_magic}")
    
    # DTBO header fields (based on Android common header)
    # Offset 0: magic (4 bytes) - should be "ANDROID!" or specific DTBO magic
    # Offset 4: total_size (4 bytes)
    # Offset 8: header_size (4 bytes) 
    # Offset 12: dtb_size (4 bytes)
    # Offset 16: ramdisk_size (4 bytes)
    # Offset 20: kernel_size (4 bytes)
    # Offset 24: cmdline_size (4 bytes)
    # Offset 28: state (4 bytes)
    # Offset 32: page_size (4 bytes)
    # Offset 36-63: reserved
    
    total_size = struct.unpack('>I', data[4:8])[0] if len(data) >= 8 else 0
    header_size = struct.unpack('>I', data[8:12])[0] if len(data) >= 12 else 0
    dtb_size_field = struct.unpack('>I', data[12:16])[0] if len(data) >= 16 else 0
    ramdisk_size = struct.unpack('>I', data[16:20])[0] if len(data) >= 20 else 0
    kernel_size = struct.unpack('>I', data[20:24])[0] if len(data) >= 24 else 0
    cmdline_size = struct.unpack('>I', data[24:28])[0] if len(data) >= 28 else 0
    state = struct.unpack('>I', data[28:32])[0] if len(data) >= 32 else 0
    page_size = struct.unpack('>I', data[32:36])[0] if len(data) >= 36 else 0
    
    print(f"Total size: {total_size:#x}")
    print(f"Header size: {header_size:#x}")
    print(f"DTB size field: {dtb_size_field:#x}")
    print(f"Ramdisk size: {ramdisk_size:#x}")
    print(f"Kernel size: {kernel_size:#x}")
    print(f"Cmdline size: {cmdline_size:#x}")
    print(f"State: {state:#x}")
    print(f"Page size: {page_size:#x}")
    
    # Print command line
    if cmdline_size > 0 and 60 + cmdline_size <= len(data):
        cmdline = data[60:60+cmdline_size]
        cmdline_text = ''
        for b in cmdline:
            if 32 <= b < 127:
                cmdline_text += chr(b)
            else:
                cmdline_text += '.'
        print(f"Command line: {cmdline_text}")
    
    # Show what's at the end of the file (could be the actual DTB)
    print(f"\n=== Last 256 bytes of DTBO ===")
    last_256 = data[-256:]
    for i in range(0, len(last_256), 16):
        hex_part = ' '.join(f'{b:02x}' for b in last_256[i:i+16])
        ascii_part = ''.join(chr(b) if 32 <= b < 127 else '.' for b in last_256[i:i+16])
        abs_off = len(data) - 256 + i
        print(f"  {abs_off:08x}: {hex_part} {ascii_part}")
    
    # Search for FDT magic in entire file
    print(f"\n=== Searching for FDT magic in entire DTBO ===")
    for i in range(0, len(data) - 8, 4):
        val = struct.unpack('>I', data[i:i+4])[0]
        if val == fdt_magic:
            dtb_size = struct.unpack('>I', data[i+4:i+8])[0]
            print(f"FDT magic at offset {i:#x} (0x{i:x}): DTB size = {dtb_size}")
            if count == 0:
                count = 1  # just for display
    
    if count == 0:
        print("No FDT magic found in DTBO")
        # Check for the other DTB magic
        print("\n=== Searching for 0x27051950 DTB magic ===")
        dtb_magic2 = 0x27051950
        count2 = 0
        for i in range(0, len(data) - 4):
            val = struct.unpack('>I', data[i:i+4])[0]
            if val == dtb_magic2:
                count2 += 1
                if count2 <= 3:
                    dtb_size = struct.unpack('>I', data[i+4:i+8])[0]
                    print(f"  DTB magic at offset {i:#x}: DTB size = {dtb_size}")