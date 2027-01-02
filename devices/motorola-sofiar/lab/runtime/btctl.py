"""Narrow socket for Cheip's Bluetooth menu. Only the UI requests a pairing."""
from pathlib import Path
import os, socket, struct, subprocess, re, threading, json

sockpath='/run/sofiar-guest/run/cheip-bt.sock'
def allowed(args):
    if args in (['devices'],['devices','Paired'],['devices','Connected'],
                ['power','on'],['power','off'],['pairable','on'],
                ['--timeout','20','scan','on']):
        return True
    return bool(args and re.fullmatch('(?:[a-fA-F0-9]{2}:){5}[a-fA-F0-9]{2}',args[-1])
                and args[:-1] in (['remove'],['disconnect'],['info'],['trust'],
                ['--timeout','20','connect'],['--agent','NoInputNoOutput','--timeout','25','pair']))

def handle(c):
    with c:
        try:
            c.settimeout(4)
            pid,uid,_=struct.unpack('3i',c.getsockopt(socket.SOL_SOCKET,socket.SO_PEERCRED,12))
            if uid!=32011:return
            ppid=int(Path(f'/proc/{pid}/status').read_text().split('PPid:')[1].split()[0])
            if not os.path.samefile(f'/proc/{ppid}/exe','/run/sofiar-guest/usr/bin/cheip-shell'):return
            args=json.loads(c.makefile('rb').read(256))
            if not isinstance(args,list) or not all(isinstance(x,str) for x in args) or not allowed(args):return
            p=subprocess.run(['/bin/bluetoothctl',*args],stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,
                             stderr=subprocess.DEVNULL,env={'PATH':'/usr/bin:/bin','LC_ALL':'C'},timeout=32)
            data=re.sub(rb'\x1b\[[0-9;]*[a-zA-Z]',b'',p.stdout).replace(b'\r',b'')
            c.sendall(b'OK'+data[:262144])
        except (ValueError,IndexError,OSError,subprocess.TimeoutExpired):
            return

if __name__=='__main__':
    os.umask(0o077)
    with socket.socket(socket.AF_UNIX) as s:
        s.bind(sockpath)
        os.chown(sockpath,0,32011)
        os.chmod(sockpath,0o660)
        s.listen(5)
        while True:
            c,_=s.accept()
            threading.Thread(target=handle,args=(c,),daemon=True).start()
