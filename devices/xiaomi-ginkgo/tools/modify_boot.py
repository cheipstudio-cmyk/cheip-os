#!/usr/bin/env python3
import subprocess
import struct
import os

adb = r'C:\Program Files\WinGet\Packages\Google.PlatformTools_Microsoft.Winget.Source_8wekyb3d8bbwe\platform-tools\adb.exe'

def run_adb(cmd):
    result = subprocess.run([adb] + cmd, capture_output=True, text=True)
    return result.stdout, result.stderr, result.returncode

def extract_and_modify():
    """Extract boot image, modify DTB, create new boot image."""
    
    print("=== Boot Image DTB Modifier ===\n")
    
    # Step 1: Pull boot.img from device
    print("[1] Pulling boot.img from device...")
    stdout, stderr, rc = run_adb(['shell', 'cat /dev/block/by-name/boot > /sdcard/fo-backup/boot-extract.img'])
    print(f"   cat boot: rc={rc}")
    
    stdout, stderr, rc = run_adb(['pull', '/sdcard/fo-backup/boot-extract.img', r'd:\cheip-os\boot-extract.img'])
    print(f"   pull: rc={rc}")
    
    boot_path = r'd:\cheip-os\boot-extract.img'
    if not os.path.exists(boot_path):
        print(f"ERROR: Boot image not found at {boot_path}")
        return
    
    with open(boot_path, 'rb') as f:
        data = f.read()
    print(f"   Boot image size: {len(data)} bytes ({len(data)/1024/1024:.1f} MB)")
    
    # Step 2: Parse Android boot image header
    print("\n=== Parsing boot image header ===")
    header = data[:64]
    magic = header[0:4]
    print(f"   Magic: {magic} (= ANDROID!)")
    
    entry_point = struct.unpack('>I', header[4:8])[0]
    kernel_size = struct.unpack('>I', header[8:12])[0]
    ramdisk_size = struct.unpack('>I', header[12:16])[0]
    tags_offset = struct.unpack('>I', header[16:20])[0]
    kernel_addr = struct.unpack('>I', header[20:24])[0]
    ramdisk_addr = struct.unpack('>I', header[24:28])[0]
    dtb_addr = struct.unpack('>I', header[28:32])[0]
    page_size = struct.unpack('>I', header[32:36])[0]
    
    print(f"   Entry point: {entry_point:#x}")
    print(f"   Kernel size: {kernel_size:#x} ({kernel_size} bytes)")
    print(f"   Ramdisk size: {ramdisk_size:#x} ({ramdisk_size} bytes)")
    print(f"   DTB address: {dtb_addr:#x}")
    print(f"   Page size: {page_size:#x}")
    
    # Command line
    cmdline_start = 64
    cmdline = data[cmdline_start:cmdline_start+512]
    cmdline_text = ''
    for b in cmdline[:256]:
        if 32 <= b < 127:
            cmdline_text += chr(b)
        else:
            cmdline_text += '.'
    print(f"   Command line: {cmdline_text}")
    
    # Kernel data
    kernel_data = data[64:64+kernel_size]
    print(f"   Kernel data: {len(kernel_data)} bytes (from offset 0x40)")
    
    # Find DTB - look for FDT magic after kernel
    print("\n=== Finding DTB in boot image ===")
    after_kernel = data[64+kernel_size:64+kernel_size+256]
    fdt_magic = 0xd000000d
    fdt_offset = None
    
    for i in range(0, len(after_kernel) - 4, 4):
        val = struct.unpack('>I', after_kernel[i:i+4])[0]
        if val == fdt_magic:
            fdt_offset = 64 + kernel_size + i
            break
    
    if fdt_offset is None:
        # Search entire file
        for i in range(0, len(data) - 8, 4):
            val = struct.unpack('>I', data[i:i+4])[0]
            if val == fdt_magic:
                fdt_offset = i
                break
    
    if fdt_offset is None:
        print("   ERROR: Could not find FDT magic in boot image")
        print("   Looking for any 4-byte pattern that might be DTB...")
        # Show what's after kernel
        print(f"   First 32 bytes after kernel: {data[64+kernel_size:64+kernel_size+32].hex()}")
        return
    
    print(f"   FDT magic found at file offset: {fdt_offset:#x} (0x{fdt_offset:x})")
    dtb_total_size = struct.unpack('>I', data[fdt_offset+4:fdt_offset+8])[0]
    print(f"   DTB total size: {dtb_total_size} bytes")
    
    dtb_data = data[fdt_offset:fdt_offset+dtb_total_size]
    print(f"   DTB extracted: {len(dtb_data)} bytes")
    
    # Step 3: Modify DTB using pyfdt
    print("\n=== Modifying DTB with audio nodes ===")
    
    try:
        import pyfdt
        
        # Parse the DTB
        fdt = pyfdt.Fdt(dtb_data)
        dts = pyfdt.flatten(fdt)
        dts_text = dts.decode('utf-8') if isinstance(dts, bytes) else dts
        
        # Check if audio nodes already exist
        if 'wcd937x_codec' in dts_text:
            print("   Audio nodes already present in DTB")
        else:
            print("   Adding audio nodes to DTB...")
            
            new_node = '''
/* Audio: ADSP + CODEC + SOUND CARD */
&wcd937x_codec {
    qcom,cdc-micbias1-mv = <2700>;
    qcom,cdc-micbias2-mv = <2700>;
    qcom,cdc-micbias3-mv = <2700>;
    #sound-dai-cells = <0>;
    status = "okay";
};

/* Sound card */
&sm6150_snd {
    qcom,audio-routing =
        "AMIC2", "MIC BIAS2",
        "MIC BIAS2", "Analog Mic2",
        "AMIC1", "MIC BIAS1",
        "MIC BIAS1", "Analog Mic1",
        "AMIC3", "MIC BIAS3",
        "MIC BIAS3", "Analog Mic3",
        "TX_AIF1 CAP", "VA_MCLK",
        "TX_AIF2 CAP", "VA_MCLK",
        "RX AIF1 PB", "VA_MCLK",
        "RX AIF2 PB", "VA_MCLK",
        "RX AIF3 PB", "VA_MCLK",
        "RX AIF4 PB", "VA_MCLK",
        "HPHL_OUT", "VA_MCLK",
        "HPHR_OUT", "VA_MCLK",
        "AUX_OUT", "VA_MCLK",
        "IN1_HPHL", "HPHL_OUT",
        "IN2_HPHR", "HPHR_OUT",
        "IN3_AUX", "AUX_OUT",
        "TX SWR_ADC0", "ADC1_output",
        "TX SWR_ADC2", "ADC2_output",
        "RX_TX DEC0_INP", "TX DEC0_MUX",
        "RX_TX DEC1_INP", "TX DEC1_MUX",
        "RX_TX DEC2_INP", "TX DEC2_MUX",
        "RX_TX DEC3_INP", "TX DEC3_MUX",
        "SpkrLeft IN", "WSA_SPK1_OUT",
        "SpkrRight IN", "WSA_SPK2_OUT",
        "WSA_SPK1_OUT", "VA_MCLK",
        "WSA_SPK2_OUT", "VA_MCLK";
    qcom,pri-mi2s-gpios = <&cdc_pri_mi2s_gpios>;
    qcom,wsa-max-devs = <0>;
    status = "okay";
};

/* ADSP */
&remoteproc@6080000 {
    status = "okay";
};

/* PMI632 QG */
&qcom,pmi632-qg {
    compatible = "qcom,qcomPMI632-qg";
    status = "okay";
};
'''
            
            # Insert audio nodes after /chosen/ node
            if '/chosen/' in dts_text:
                idx = dts_text.find('/chosen/')
                idx2 = dts_text.find(';', idx)
                if idx2 > 0:
                    modified_text = dts_text[:idx2+1] + '\n' + new_node + '\n}' + dts_text[idx2+1:]
                else:
                    modified_text = dts_text + '\n' + new_node
            else:
                modified_text = dts_text.rstrip() + '\n' + new_node
            
            # Convert back to DTB
            modified_fdt = pyfdt.Fdt(modified_text)
            modified_dtb = pyfdt.flatten(modified_fdt)
            
            # Save modified DTB
            modified_dtb_path = r'd:\cheip-os\modified-dtb.bin'
            with open(modified_dtb_path, 'wb') as f:
                f.write(modified_dtb)
            print(f"   Modified DTB saved: {len(modified_dtb)} bytes -> {modified_dtb_path}")
        
        # Step 4: Rebuild boot image
        print("\n=== Rebuilding boot image ===")
        
        # Find ramdisk start in file
        ramdisk_file_offset = fdt_offset + dtb_total_size
        remaining_after_dtb = data[ramdisk_file_offset:]
        
        # Use the declared ramdisk size from header, but take actual data
        actual_ramdisk_size = min(ramdisk_size, len(remaining_after_dtb))
        ramdisk_data = data[ramdisk_file_offset:ramdisk_file_offset + actual_ramdisk_size]
        
        print(f"   Ramdisk starts at file offset: {ramdisk_file_offset:#x}")
        print(f"   Declared ramdisk size: {ramdisk_size} bytes")
        print(f"   Actual ramdisk data size: {len(ramdisk_data)} bytes")
        
        # Create new boot image
        new_dtb_size = len(modified_dtb)
        new_boot_size = 64 + kernel_size + new_dtb_size + len(ramdisk_data)
        
        print(f"   New boot image size: {new_boot_size} bytes")
        print(f"   Original boot image size: {len(data)} bytes")
        
        new_boot = bytearray(new_boot_size)
        
        # Write header (first 64 bytes)
        new_boot[:64] = data[:64]
        
        # Write kernel (from offset 64)
        new_boot[64:64+kernel_size] = kernel_data
        
        # Write modified DTB after kernel
        new_boot[64+kernel_size:64+kernel_size+new_dtb_size] = modified_dtb
        
        # Write ramdisk after modified DTB
        new_boot[64+kernel_size+new_dtb_size:64+kernel_size+new_dtb_size+len(ramdisk_data)] = ramdisk_data
        
        # Save new boot image
        new_boot_path = r'd:\cheip-os\new-boot.img'
        with open(new_boot_path, 'wb') as f:
            f.write(new_boot)
        print(f"   New boot image saved: {new_boot_path}")
        print(f"   New boot image size: {len(new_boot)} bytes")
        
        # Step 5: Flash instructions
        print("\n=== Flash Instructions ===")
        print("   1. Boot into OrangeFox recovery")
        print(f"   2. Flash new boot image:")
        print(f"      Terminal: dd if={new_boot_path} of=/dev/block/by-name/boot")
        print(f"      Or: Use OrangeFox 'Install' menu -> select the .img file")
        print("   3. Reboot: reboot")
        print("   4. Test audio:")
        print(f"      ls /sys/class/sound")
        print(f"      speaker-test -c2 -Dfront")
        print("   5. Test charging:")
        print(f"      ls /sys/class/power_supply/")
        print(f"      cat /sys/class/power_supply/battery/status")
        
        return modified_dtb_path, new_boot_path
        
    except ImportError:
        print("   pyfdt not available")
        print("   Install: pip install pyfdt (or use apt-get install device-tree-compiler)")
    except Exception as e:
        print(f"   Error modifying DTB: {e}")
        import traceback
        traceback.print_exc()
    
    print("\n=== Extraction complete ===")

if __name__ == '__main__':
    extract_and_modify()