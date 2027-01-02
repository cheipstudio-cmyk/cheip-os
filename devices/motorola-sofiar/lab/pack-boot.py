"""Assemble the lab boot image from trusted local inputs. No phone access."""
import gzip,hashlib,os,shutil,struct,subprocess,sys,tempfile
from pathlib import Path
here=Path(__file__).resolve().parent
if len(sys.argv)!=6:sys.exit('Usage: pack-boot.py header Image.gz dtb donor-ramdisk-dir output.img')
header,kern,tree,donor,out=map(Path,sys.argv[1:])
def require(test,msg):
    if not test: raise SystemExit(msg)
h=bytearray(header.read_bytes())
k=kern.read_bytes()
dt=tree.read_bytes()
require(len(h)==4096 and h[:8]==b'ANDROID!' and struct.unpack_from('<II',h,36)==(4096,2),'expected Android boot v2')
require(struct.unpack_from('<I',h,24)[0]==0 and struct.unpack_from('<I',h,1632)[0]==0,'unsupported extra image')
require(b'androidboot.hab.product=sofiar' in h and b'codex.software_graphics=1' in h and b'codex.permanent_install=1' in h,'wrong board or boot profile')
require(hashlib.sha256(dt).hexdigest()=='10c0ba3667753077e7107604c375588201c0b9966d3f9e29139ef3494fd3adb4','DTB mismatch')
require(gzip.decompress(k)[56:60]==b'ARMd','expected gzip arm64 Image')
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    for d in 'dev sys proc tmp config bin sbin etc modules cheip'.split():(root/d).mkdir(mode=0o755)
    def add(src,dest,mode=0o644):
        require(src.is_file() and not src.is_symlink(),str(src))
        shutil.copyfile(src,root/dest)
        (root/dest).chmod(mode)
    for f in 'busybox qrtr-ns qrtr-cfg qrtr-lookup pd-mapper rmtfs tqftpserv pm-unavailable.so'.split():
        add(donor/'bin'/f,'bin/'+f,0o755)
    (root/'bin/sh').symlink_to('busybox')
    (root/'sbin/mdev').symlink_to('../bin/busybox')
    for f in ['sensors_class.ko','wlan.ko','focaltech_0flash_mmi.ko']:add(donor/'modules'/f,'modules/'+f)
    for f in ['init','firmware-bridge.sh','native-wifi-test.sh']:add(here/f,f,0o755)
    for f in 'backlight-stop bt-audio btctl.py connect.py desktop doas graphics launch nmcli power.py radio-unit radio.py start-radio unit'.split():
        add(here/'runtime'/f,'cheip/'+f,0o755 if f in ('doas','nmcli') else 0o644)
    for p in root.rglob('*'):os.utime(p,(0,0),follow_symlinks=False)
    raw=subprocess.check_output(['sh','-ec','find . -mindepth 1 -print0 | LC_ALL=C sort -z | cpio --quiet --reproducible --null -o -H newc --owner=0:0'],cwd=root)
    ram=gzip.compress(raw,mtime=0)
struct.pack_into('<I',h,8,len(k))
struct.pack_into('<I',h,16,len(ram))
struct.pack_into('<I',h,1648,len(dt))
sig=hashlib.sha1()
for piece in (k,ram,b'',b'',dt):sig.update(piece+struct.pack('<I',len(piece)))
h[576:608]=sig.digest().ljust(32,b'\0')
def pad(d):return d+bytes(-len(d)%4096)
data=h+pad(k)+pad(ram)+pad(dt)
require(len(data)<=64*1024*1024,'too large')
with out.open('xb') as dst:dst.write(data)
print(out.name,len(data),hashlib.sha256(data).hexdigest())
