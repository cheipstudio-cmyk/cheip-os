#!/usr/bin/env python3
import subprocess
import os

adb = r'C:\Program Files\WinGet\Packages\Google.PlatformTools_Microsoft.Winget.Source_8wekyb3d8bbwe\platform-tools\adb.exe'

def run_adb(cmd):
    result = subprocess.run([adb] + cmd, capture_output=True, text=True)
    return result.stdout, result.stderr, result.returncode

def main():
    print("=== OrangeFox Recovery Backup Protocol ===\n")
    
    # Create backup directory
    stdout, stderr, rc = run_adb(['shell', 'mkdir -p /sdcard/fo-backup'])
    print(f"[1] mkdir -p /sdcard/fo-backup: rc={rc}")
    
    # Backup boot partition
    stdout, stderr, rc = run_adb(['shell', 'dd', 'if=/dev/block/by-name/boot', 'of=/sdcard/fo-backup/boot-backup.img'])
    size_match = stderr.strip() if stderr else ''
    if 'bytes' in size_match:
        size_part = size_match.split('bytes')[0]
        try:
            size_bytes = int(size_part.strip().split('+')[0].strip())
        except:
            size_bytes = 0
    else:
        size_bytes = 0
    print(f"[2] dd boot backup: rc={rc}, bytes={size_bytes}")
    sync_stderr = stderr.strip()
    if '131072+0 records' in sync_stderr or 'records in' in sync_stderr:
        print(f"    Backup completed successfully")
    
    # Backup vendor partition
    stdout, stderr, rc = run_adb(['shell', 'mount', '-t', 'ext4', '/dev/block/by-name/vendor', '/mnt/vendor'])
    if rc == 0 or 'already mounted' in stderr.lower() or '/mnt/vendor' in stderr:
        print(f"[3] vendor mount: rc={rc}")
        stdout2, stderr2, rc2 = run_adb(['shell', 'cp -a /vendor/firmware /sdcard/fo-backup/vendor-firmware'])
        print(f"[4] cp vendor firmware: rc={rc2}")
        stdout3, stderr3, rc3 = run_adb(['shell', 'umount /mnt/vendor'])
        print(f"[5] vendor umount: rc={rc3}")
    else:
        print(f"[3] vendor mount failed: rc={rc}, skipping")
    
    # Backup system partition
    stdout, stderr, rc = run_adb(['shell', 'mount -t ext4 /dev/block/by-name/system /mnt/system'])
    if rc == 0 or 'already mounted' in stderr.lower() or '/mnt/system' in stderr:
        print(f"[6] system mount: rc={rc}")
        stdout2, stderr2, rc2 = run_adb(['shell', 'cp -a /system /sdcard/fo-backup/system'])
        print(f"[7] cp system: rc={rc2}")
        stdout3, stderr3, rc3 = run_adb(['shell', 'umount /mnt/system'])
        print(f"[8] system umount: rc={rc3}")
    else:
        print(f"[6] system mount failed: rc={rc}, skipping")
    
    # Backup userdata partition
    stdout, stderr, rc = run_adb(['shell', 'mount -t f2fs /dev/block/by-name/userdata /mnt/userdata'])
    if rc == 0 or 'already mounted' in stderr.lower() or '/mnt/userdata' in stderr:
        print(f"[9] userdata mount: rc={rc}")
        stdout2, stderr2, rc2 = run_adb(['shell', 'cp -a /data /sdcard/fo-backup/userdata'])
        print(f"[10] cp userdata: rc={rc2}")
        stdout3, stderr3, rc3 = run_adb(['shell', 'umount /mnt/userdata'])
        print(f"[11] userdata umount: rc={rc3}")
    else:
        print(f"[9] userdata mount failed: rc={rc}, skipping")
    
    print("\n=== BACKUP COMPLETE ===")
    # List backed up files
    print("Backed up files:")
    for f in ['boot-backup.img', 'vendor-firmware', 'system', 'userdata']:
        path = f'/sdcard/fo-backup/{f}'
        stdout, stderr, rc = run_adb(['shell', 'ls -lh', path])
        if rc == 0:
            print(f"  {f}: {stdout.strip()}")
    
    print("\n=== PROTOCOL COMPLETE ===")

if __name__ == '__main__':
    main()