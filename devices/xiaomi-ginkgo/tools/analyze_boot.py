#!/usr/bin/env python3
import struct
import os

boot_path = r'd:\cheip-os\boot-extract.img'

with open(boot_path, 'rb') as f:
    data = f.read()

# Look at the "fdt" found at offset 16429105
offset = 16429105
print(f"=== Area around offset {offset} (0x{offset:x}) ===")

# Show 256 bytes around this offset
start = offset - 32
end = offset + 256
if start < 0:
    start = 0
if end > len(data):
    end = len(data)

chunk = data[start:end]
for i in range(0, len(chunk), 16):
    hex_part = ' '.join(f'{b:02x}' for b in chunk[i:i+16])
    ascii_part = ''.join(chr(b) if 32 <= b < 127 else '.' for b in chunk[i:i+16])
    abs_offset = start + i
    print(f'  {abs_offset:08x}: {hex_part:<48} {ascii_part}')

# Also check what's at that offset in terms of structure
print(f"\n--- Looking for DTB structure around offset {offset} ---")
# The DTB typically starts with magic 0xd0000000 or 0x27051950
# Check if the area starts with a DTB magic
for magic_val, desc in [(0xd000000d, "FDT magic BE"), (0x27051950, "DTB magic BE")]:
    # Check if 4 bytes at offset match
    if offset + 4 <= len(data):
        val = struct.unpack('>I', data[offset:offset+4])[0]
        print(f'  Magic at {offset}: {val:#x} ({desc})')
        if val == 0xd000000d or val == 0x27051950:
            print(f'  -> This is a valid DTB/FDT magic!')

# Check the header info again - the kernel command line starts at offset 64
print(f"\n--- Kernel command line (from offset 64) ---")
cmdline_start = 64
cmdline = data[cmdline_start:cmdline_start+512]
# Print as text, replacing non-printable
cmdline_text = ''
for b in cmdline[:256]:
    if 32 <= b < 127:
        cmdline_text += chr(b)
    else:
        cmdline_text += '.'
print(f'  Command line text: {cmdline_text}')

# The kernel starts after the command line, at some offset
# Based on the earlier header analysis:
# kernel_size was 0xb390db00 which was too large
# Let's figure out where the kernel actually ends

# Let's look for the end of the kernel - typically marked by
# the start of the ramdisk or the beginning of known data

# Check the ramdisk address from header
# Earlier: ramdisk_size = 0x800000 (8MB), ramdisk_addr = 0x0
# But these header values seemed odd

# Let's look at what's at offset 64 + some kernel size
# The typical SM6125 layout:
# - Header: 0x00-0x3F (64 bytes)
# - Kernel: starts at 0x40, physical address 0x8000
# - Command line: right after header
# - Ramdisk: after kernel
# - DTB: after ramdisk, or at the end

# Let's check what's at various offsets after the header
print(f"\n--- Checking structure at various offsets ---")
# After header (64) + a typical kernel size (maybe 5-10MB for SM6125)
for test_offset in [64 + 5*1024*1024, 64 + 10*1024*1024, 64 + 15*1024*1024]:
    if test_offset + 32 < len(data):
        chunk = data[test_offset:test_offset+32]
        # Check if it looks like a DTB
        if chunk[:4] == b'\x54\x41\x52\x44' or chunk[:4] == b'\xd0\x00\x00\x0d':
            print(f'  Offset {test_offset} (0x{test_offset:x}): Looks like DTB!')
        # Check for "ANDROID" marker
        if chunk[:8] == b'ANDROID!':
            print(f'  Offset {test_offset} (0x{test_offset:x}): ANDROID! marker')
        # Print first 16 bytes hex
        print(f'  Offset {test_offset} (0x{test_offset:x}): first 16 bytes: {chunk.hex()}')

# Check if the DTB might be embedded within the kernel image itself
# or at a specific offset based on the device tree address

# Let's also check the AVB area - the DTB might be embedded in the AVB superblock
print(f"\n--- AVB area ---")
avb_start = len(data) - 512  # Last 512 bytes showed AVB
avb_data = data[avb_start:]
print(f'  AVB start offset: {avb_start}')
for i in range(0, min(256, len(avb_data)), 16):
    hex_part = ' '.join(f'{b:02x}' for b in avb_data[i:i+16])
    ascii_part = ''.join(chr(b) if 32 <= b < 127 else '.' for b in avb_data[i:i+16])
    print(f'  {avb_start+i:08x}: {hex_part} {ascii_part}')