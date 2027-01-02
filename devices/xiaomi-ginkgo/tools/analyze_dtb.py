#!/usr/bin/env python3
import struct

dtb_path = r'd:\cheip-os\device-tree.dtb'

with open(dtb_path, 'rb') as f:
    data = f.read()

print(f"DTB size: {len(data)} bytes ({len(data)/1024:.1f} KB)")

# Search for FDT magic
fdt_magic = 0xd000000d
count = 0
for i in range(0, len(data) - 4):
    val = struct.unpack('>I', data[i:i+4])[0]
    if val == fdt_magic:
        count += 1
        if count <= 3:
            dtb_size = struct.unpack('>I', data[i+4:i+8])[0]
            print(f"FDT magic at offset {i:#x}: DTB size = {dtb_size}")

# Check for nodes
nodes = ['/chosen', '/aliases', '/soc', '/model', '/compatible']
for node in nodes:
    if f'{node}/' in data.decode('utf-8', errors='replace'):
        print(f"Contains {node} node")

# Search for audio keywords
data_str = data.decode('utf-8', errors='replace')
for kw in ['wcd', 'sound', 'codec', 'snd', 'adi', 'mic', 'headphone', 'speaker']:
    if kw in data_str:
        print(f"Contains '{kw}'")

# Print chosen path
if '/chosen' in data_str:
    idx = data_str.index('/chosen')
    # Print surrounding text
    start = max(0, idx - 50)
    end = min(len(data_str), idx + 100)
    print(f"Chosen area: {data_str[start:end]}")

# Print model and compatible
for prop in ['model', 'compatible']:
    if f'{prop} =' in data_str:
        idx = data_str.index(f'{prop} =')
        print(f"{prop}: {data_str[idx:idx+80]}")