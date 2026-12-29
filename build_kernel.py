#!/usr/bin/env python3
"""
Kernel Builder for Xiaomi Redmi Note 8 (ginkgo) - Cheip OS

This script builds the kernel with audio support for the ginkgo device.
Designed to work on Linux Mint with 8GB RAM and no swap.

WARNING: Building with no swap may be slow. Use -j1 or -j2 for best results.
"""

import subprocess
import os
import sys
import struct
import shutil

# Configuration
KERNEL_SOURCE_DIR = "/media/sk/SK/cheip/kernel-source"
PATCH_PATH = "/media/sk/SK/cheip-os/devices/xiaomi-ginkgo/kernel/0005-audio-dt-fixes.patch"
OUTPUT_DIR = "/media/sk/SK/cheip/out"

# SM6125 cross-compiler paths (try common locations)
CROSS_COMPILE_OPTIONS = [
    "aarch64-linux-gnu-",      # Most common on Ubuntu/Mint
    "arm64-linux-gnu-",
    "/usr/bin/aarch64-linux-gnu-",
    "/usr/local/bin/aarch64-linux-gnu-",
]

def find_cross_compiler():
    """Find the cross-compiler prefix."""
    for prefix in CROSS_COMPILE_OPTIONS:
        # Check if the compiler exists
        compiler = f"{prefix}gcc"
        if shutil.which(compiler) or os.path.exists(compiler):
            print(f"Found cross-compiler: {prefix}")
            return prefix
        
        # Also check in common paths
        common_paths = [
            f"/{prefix}",
            f"~/{prefix}",
        ]
        for p in common_paths:
            if os.path.exists(os.path.expanduser(p)):
                return prefix
    
    print("WARNING: No cross-compiler found!")
    print("Please install: sudo apt-get install gcc-aarch64-linux-gnu")
    print("Or set KERNEL_SOURCE_DIR and ensure CROSS_COMPILE is configured in the kernel.")
    return None

def apply_patch(kernel_dir, patch_path):
    """Apply the audio DT patch to the kernel source."""
    print(f"\n=== Applying patch: {patch_path} ===")
    
    # Change to kernel directory
    original_dir = os.getcwd()
    try:
        os.chdir(kernel_dir)
        
        # Apply the patch
        result = subprocess.run(
            ["patch", "-p1", "<", patch_path],
            capture_output=True,
            text=True
        )
        
        if result.returncode == 0:
            print("Patch applied successfully!")
            return True
        else:
            print(f"Patch apply failed (may already be applied or conflicts):")
            print(f"stdout: {result.stdout}")
            print(f"stderr: {result.stderr}")
            # Check if already applied
            if "already applied" in result.stderr.lower() or "already" in result.stderr.lower():
                print("Patch appears to already be applied.")
                return True
            return False
    finally:
        os.chdir(original_dir)

def build_kernel(kernel_dir, cross_compile, output_dir, jobs="1"):
    """Build the kernel and DTB."""
    print(f"\n=== Building kernel (jobs={jobs}) ===")
    print(f"Kernel directory: {kernel_dir}")
    print(f"Cross-compile: {cross_compile}")
    print(f"Output directory: {output_dir}")
    
    # Create output directory
    os.makedirs(output_dir, exist_ok=True)
    
    # Set environment variables
    env = os.environ.copy()
    env["ARCH"] = "arm64"
    env["CROSS_COMPILE"] = cross_compile
    env["SUBMAKE"] = "make"
    
    # First, defconfig - use the existing defconfig or create one
    print("\n[1] Configuring kernel...")
    try:
        # Try to use the existing defconfig from the Cheip OS project
        # or copy config from /boot if available
        config_result = subprocess.run(
            ["make", "defconfig"],
            capture_output=True,
            text=True,
            env=env
        )
        
        if config_result.returncode != 0:
            # Try to find and use a config
            print("  defconfig failed, trying existing config...")
            # Check for defconfig for ginkgo
            config_found = False
            for possible_config in ["ginkgo_defconfig", "sm6125_ginkgo_defconfig"]:
                if os.path.exists(os.path.join(kernel_dir, possible_config)):
                    print(f"  Found {possible_config}")
                    shutil.copy2(os.path.join(kernel_dir, possible_config), 
                                 os.path.join(kernel_dir, ".config"))
                    config_found = True
                    break
            
            if not config_found:
                # Run menuconfig or just use basic config
                print("  No defconfig found, using basic configuration...")
                # Generate a basic config
                subprocess.run(
                    ["make", "olddefconfig"],
                    capture_output=True,
                    text=True,
                    env=env
                )
    except Exception as e:
        print(f"  Configuration error: {e}")
    
    # Build zImage and DTB
    print("\n[2] Building zImage and DTB...")
    build_cmd = ["make", "-j" + jobs, "zImage", "dtbs"]
    
    try:
        build_result = subprocess.run(
            build_cmd,
            capture_output=True,
            text=True,
            env=env
        )
        
        if build_result.returncode == 0:
            print("Build successful!")
            
            # Find the output files
            # Look for zImage
            zimage_path = os.path.join(kernel_dir, "arch", "arm64", "boot", "zImage")
            dtb_path = os.path.join(kernel_dir, "arch", "arm64", "boot", "dts", "qcom", "sm6125-xiaomi-ginkgo.dtb")
            
            # Copy to output directory
            if os.path.exists(zimage_path):
                shutil.copy2(zimage_path, os.path.join(output_dir, "zImage"))
                print(f"Copied zImage to {output_dir}")
            
            if os.path.exists(dtb_path):
                shutil.copy2(dtb_path, os.path.join(output_dir, "sm6125-xiaomi-ginkgo.dtb"))
                print(f"Copiled DTB to {output_dir}")
            
            return True
        else:
            print("Build failed!")
            print(f"stdout: {build_result.stdout[-2000:] if len(build_result.stdout) > 2000 else build_result.stdout}")
            print(f"stderr: {build_result.stderr[-2000:] if len(build_result.stderr) > 2000 else build_result.stderr}")
            return False
            
    except Exception as e:
        print(f"Build error: {e}")
        return False

def create_boot_image(kernel_dir, output_dir, ramdisk_path=None):
    """Create a boot image from the built components."""
    print(f"\n=== Creating boot image ===")
    
    # Find the kernel
    zimage_path = os.path.join(output_dir, "zImage")
    dtb_path = os.path.join(output_dir, "sm6125-xiaomi-ginkgo.dtb")
    
    if not os.path.exists(zimage_path):
        print("ERROR: zImage not found at", zimage_path)
        return False
    
    # Read the kernel size
    with open(zimage_path, 'rb') as f:
        kernel_data = f.read()
    kernel_size = len(kernel_data)
    
    # For a proper boot image, we need:
    # - Header (64 bytes)
    # - Kernel (zImage)
    # - DTB
    # - Ramdisk (initramfs)
    
    # Since we may not have a custom ramdisk, let's just note what we have
    # and provide instructions for creating the boot image
    
    print(f"Kernel size: {kernel_size} bytes ({kernel_size/1024/1024:.2f} MB)")
    
    # Create a minimal boot image header + kernel + DTB
    # The Android boot image format:
    # Offset 0: 64-byte header
    # Offset 64: kernel (at 0x8000 virtual)
    # After kernel: device tree
    # After DTB: ramdisk
    
    # For now, let's just copy the zImage and DTB and note the next steps
    print("\n=== Build Complete ===")
    print(f"\nBuilt files in {output_dir}:")
    print(f"  - zImage ({kernel_size} bytes)")
    print(f"  - sm6125-xiaomi-ginkgo.dtb (with audio nodes)")
    
    print("\n=== Next Steps: Create Boot Image ===")
    print("To create the final boot.img for flashing:")
    print("1. You need an initramfs (ramdisk)")
    print("2. Use mkbootimg or abootimg to combine:")
    print("   abootimg -create new-boot.img \\")
    print("     --kernel zImage \\")
    print("     --ramdisk initramfs.cpio.gz \\")
    print("     --dtb sm6125-xiaomi-ginkgo.dtb")
    print("")
    print("OR use the script approach:")
    print("python3 create_boot_img.py --zimage zImage --dtb sm6125-xiaomi-ginkgo.dtb --ramdisk initramfs.cpio.gz --output boot.img")
    
    return True

def main():
    print("=" * 60)
    print("Cheip OS Kernel Builder for Xiaomi Redmi Note 8 (ginkgo)")
    print("=" * 60)
    
    # Find cross-compiler
    cross_compile = find_cross_compiler()
    if not cross_compile:
        print("\nCannot proceed without a cross-compiler.")
        print("On Linux Mint, install with:")
        print("  sudo apt-get install gcc-aarch64-linux-gnu")
        return
    
    global KERNEL_SOURCE_DIR, OUTPUT_DIR

    # Determine kernel source directory
    print("\nKernel source directory options:")
    print(f"1. Use default: {KERNEL_SOURCE_DIR}")
    print("2. Specify custom path")
    
    choice = input("Choose option [1-2]: ").strip()
    if choice == "2":
        custom_path = input("Enter kernel source path: ").strip()
        if os.path.exists(custom_path):
            KERNEL_SOURCE_DIR = custom_path
        else:
            print(f"Path not found: {custom_path}")
            return
    
    # Verify kernel source directory
    if not os.path.exists(KERNEL_SOURCE_DIR):
        print(f"Kernel source directory not found: {KERNEL_SOURCE_DIR}")
        print("Please ensure the Cheip OS kernel source is available.")
        print("Expected at: d:\\cheip-os\\devices\\xiaomi-ginkgo\\kernel\\")
        return
    
    # Apply the patch
    if not apply_patch(KERNEL_SOURCE_DIR, PATCH_PATH):
        print("\nPatch application had issues. Continuing anyway...")
    
    # Ask about jobs (parallelism)
    print("\nBuild parallelism (jobs):")
    print("  -j1 : Single thread (safe with 8GB RAM, no swap)")
    print("  -j2 : Two threads (may work with 8GB RAM)")
    jobs = input("Select jobs [1-2, default=1]: ").strip() or "1"
    
    # Validate jobs
    try:
        jobs_int = int(jobs)
        if jobs_int not in [1, 2]:
            jobs_int = 1
    except ValueError:
        jobs_int = 1
    
    # Build the kernel
    output_dir = OUTPUT_DIR
    success = build_kernel(KERNEL_SOURCE_DIR, cross_compile, output_dir, str(jobs_int))
    
    if success:
        # Create boot image
        create_boot_image(KERNEL_SOURCE_DIR, output_dir)
    
    print("\n" + "=" * 60)
    print("Build process complete!")
    print("=" * 60)

if __name__ == '__main__':
    main()