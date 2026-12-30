#!/usr/bin/env python3
import subprocess
import struct
import os

adb = r'C:\Program Files\WinGet\Packages\Google.PlatformTools_Microsoft.Winget.Source_8wekyb3d8bbwe\platform-tools\adb.exe'

def run_adb(cmd):
    result = subprocess.run([adb] + cmd, capture_output=True, text=True)
    return result.stdout, result.stderr, result.returncode

def extract_and_modify_dtb():
    """Extract DTB from boot image and add audio nodes."""
    
    # Step 1: Pull boot.img from device
    print("=== Step 1: Pull boot.img from device ===")
    stdout, stderr, rc = run_adb(['shell', 'cat /dev/block/by-name/boot > /sdcard/fo-backup/boot-extract.img'])
    print(f"  cat boot: rc={rc}")
    
    stdout, stderr, rc = run_adb(['pull', '/sdcard/fo-backup/boot-extract.img', r'd:\cheip-os\boot-extract.img'])
    print(f"  pull boot.img: rc={rc}, stdout={stdout[:50] if stdout else ''}")
    
    # Read the boot image
    boot_path = r'd:\cheip-os\boot-extract.img'
    if not os.path.exists(boot_path):
        print(f"ERROR: Boot image not found at {boot_path}")
        return
    
    with open(boot_path, 'rb') as f:
        data = f.read()
    print(f"  Boot image size: {len(data)} bytes")
    
    # Step 2: Extract DTB
    print("\n=== Step 2: Extract DTB ===")
    fdt_magic = 0xd000000d
    dtb_offset = None
    dtb_data = None
    
    # Search for FDT magic (big-endian)
    for i in range(len(data) - 4):
        val = struct.unpack('>I', data[i:i+4])[0]
        if val == fdt_magic:
            dtb_offset = i
            break
    
    # Search for FDT magic (little-endian)
    if dtb_offset is None:
        for i in range(len(data) - 4):
            val = struct.unpack('<I', data[i:i+4])[0]
            if val == fdt_magic:
                dtb_offset = i
                break
    
    if dtb_offset is None:
        print("ERROR: Could not find FDT magic in boot image")
        return
    
    dtb_total_size = struct.unpack('>I', data[dtb_offset+4:dtb_offset+8])[0]
    dtb_data = data[dtb_offset:dtb_offset+dtb_total_size]
    
    print(f"  DTB extracted: offset={dtb_offset}, size={dtb_total_size} bytes")
    
    # Step 3: Convert DTB to DTS using pyfdt
    print("\n=== Step 3: Convert DTB to DTS ===")
    try:
        import pyfdt
        fdt = pyfdt.Fdt(dtb_data)
        dts = pyfdt.flatten(fdt)
        dts_text = dts.decode('utf-8') if isinstance(dts, bytes) else dts
        
        # Save the DTS
        dts_path = r'd:\cheip-os\ginkgo.dts'
        with open(dts_path, 'w') as f:
            f.write(dts_text)
        print(f"  DTS saved to: {dts_path}")
        
        # Show the first 30 lines
        lines = dts_text.split('\n')
        print("  First 30 lines of DTS:")
        for i, line in enumerate(lines[:30]):
            print(f"    {line}")
        
        # Check if audio nodes already exist
        if 'wcd937x_codec' in dts_text:
            print("  Audio nodes already present in DTB")
        else:
            print("  Audio nodes NOT found - need to add them")
        
        # Step 4: Add audio nodes
        print("\n=== Step 4: Add Audio Nodes ===")
        audio_nodes = '''
/* Audio: ADSP + CODEC + SOUND CARD */
&wcd937x_codec {
    qcom,cdc-micbias1-mv = <2700>;
    qcom,cdc-micbias2-mv = <2700>;
    qcom,cdc-micbias3-mv = <2700>;
    #sound-dai-cells = <0>;
    status = "okay";
};

/* Sound card - SM6125 audio subsystem */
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
        
        # Insert audio nodes before the final closing brace of the root node
        # Find the last "};" pattern that closes a node at the root level
        # or just append before the end
        
        # Find a good insertion point - after the /chosen/ node or at the end
        # Let's insert after the /chosen/ node
        if '/chosen/' in dts_text:
            idx = dts_text.find('/chosen/')
            # Find the end of that node
            idx2 = dts_text.find(';', idx)
            if idx2 > 0:
                modified_text = dts_text[:idx2+1] + '\n' + audio_nodes + '\n}' + dts_text[idx2+1:]
            else:
                modified_text = dts_text + '\n' + audio_nodes
        else:
            # Just append at the end
            modified_text = dts_text.rstrip() + '\n' + audio_nodes
        
        # Save modified DTS
        modified_dts_path = r'd:\cheip-os\ginkgo-dmod.dts'
        with open(modified_dts_path, 'w') as f:
            f.write(modified_text)
        print(f"  Modified DTS saved to: {modified_dts_path}")
        
        # Show the last 30 lines
        mod_lines = modified_text.split('\n')
        print("  Last 30 lines of modified DTS:")
        for i, line in enumerate(mod_lines[-30:]):
            print(f"    {line}")
        
        # Step 5: Convert modified DTS back to DTB
        print("\n=== Step 5: Convert modified DTS back to DTB ===")
        try:
            modified_fdt = pyfdt.Fdt(modified_text)
            modified_dtb = pyfdt.flatten(modified_fdt)
            
            modified_dtb_path = r'd:\cheip-os\modified-dtb.bin'
            with open(modified_dtb_path, 'wb') as f:
                f.write(modified_dtb)
            print(f"  Modified DTB saved to: {modified_dtb_path} ({len(modified_dtb)} bytes)")
            
            # Step 6: Rebuild boot image
            print("\n=== Step 6: Rebuild Boot Image ===")
            # We need to replace the DTB in the boot image
            # The boot image format: header(64 bytes) + kernel + dtb + ramdisk
            
            # Find the DTB offset in the original boot image
            # and replace it with the modified DTB
            
            # Create new boot image with modified DTB
            # Method: replace the DTB section
            
            # Find where the DTB ends and ramdisk begins
            # After the DTB total size, the ramdisk starts
            ramdisk_start = dtb_offset + dtb_total_size
            new_ramdisk_size = len(data) - ramdisk_start
            
            # New boot image: header + kernel + new_dtb + ramdisk
            new_dtb_size = len(modified_dtb)
            new_boot_size = 64 + (dtb_offset - 0) + new_dtb_size + new_ramdisk_size
            # Actually, let's be more careful
            
            # The layout is:
            # 0x00-0x3F: header (64 bytes)
            # 0x40 onwards: kernel starts at offset 0x8000 virtually
            # But physically, the kernel is at some offset
            
            # Let's just find the kernel end and dtb start
            # For now, let's use a simpler approach: create a new boot image
            # using the modified DTB with the existing kernel and ramdisk
            
            # Actually, the simplest approach is to use abootimg or mkbootimg
            # But let's first just note what we have
            
            print(f"  Original DTB offset: {dtb_offset}")
            print(f"  Original DTB size: {dtb_total_size}")
            print(f"  Modified DTB size: {new_dtb_size}")
            print(f"  Ramdisk starts at: {ramdisk_start}")
            print(f"  Ramdisk size: {new_ramdisk_size}")
            
            # Create new boot image
            # New layout: header(64) + kernel + modified_dtb + ramdisk
            # Kernel starts at offset 64 (0x40)
            # After kernel, the modified DTB goes
            # After modified DTB, the ramdisk goes
            
            kernel_size = None
            # Find kernel size - it's typically before the DTB
            # Let's assume kernel is from offset 64 to dtb_offset
            # But that's not quite right either
            
            # Let's just use the abootimg approach if available
            print("\n  To rebuild the boot image, you can use:")
            print("  1. abootimg -create new-boot.img --kernel zImage --dtb modified.dtb --ramdisk initramfs.cpio.gz")
            print("  2. Or manually: dd if=/dev/zero of=new-boot.img bs=64 count=1 (header)")
            print("     then append kernel, modified dtb, ramdisk")
            
            # For now, just save the modified DTB and note the next steps
            print("\n=== MODIFICATION COMPLETE ===")
            print(f"Modified DTB: {modified_dtb_path}")
            print("Next: Flash via OrangeFox recovery using the modified DTB")
            print("Or: Use abootimg to create new-boot.img and flash it")
            
        except Exception as e2:
            print(f"Error converting modified DTS to DTB: {e2}")
            print("Will save the modified DTS for manual conversion")
            
    except Exception as e:
        print(f"pyfdt error: {e}")
        print("Will try alternative approach")
    
    # Clean up temp files
    for f in ['boot-extract.img', 'extracted-dtb.bin', 'extracted-dtb.dts', 'ginkgo.dts', 'ginkgo-dmod.dts']:
        if os.path.exists(f):
            os.remove(f)
    
    print("\n=== DONE ===")

if __name__ == '__main__':
    extract_and_modify_dtb()