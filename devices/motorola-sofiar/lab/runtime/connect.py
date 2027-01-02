import os,socket,struct,subprocess,uuid,re
from pathlib import Path
os.umask(0o077)
def connect(c):
    c.settimeout(4)
    pid,uid,_=struct.unpack('3i',c.getsockopt(socket.SOL_SOCKET,socket.SO_PEERCRED,12))
    if uid!=32011:return
    parent=int(Path(f'/proc/{pid}/status').read_text().split('PPid:')[1].split()[0])
    if not os.path.samefile(f'/proc/{parent}/exe','/run/sofiar-guest/usr/bin/cheip-shell'):return
    data=c.makefile("rb").read(513).decode()
    if data in ("on","off","scan"):
        args=["device","wifi","list","--rescan","yes"] if data=="scan" else ["radio","wifi",data]
        result = subprocess.run(["/usr/bin/nmcli","-w","8",*args],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=10)
        if data == "scan":
            Path('/run/cheip-scan-status').write_text(f"scan-exit={result.returncode}\n")
        if result.returncode == 0:
            c.sendall(b"OK")
        return
    name,key,raw,password=data.splitlines()
    if not 1<=len(name.encode())<=32 or raw!=''.join(f'{b};' for b in name.encode()):return
    if str(uuid.UUID(key,version=4))!=key:return
    if not (8<=len(password.encode())<=63 or re.fullmatch('[0-9a-fA-F]{64}',password)):return
    if any(ord(a)<32 for a in name+password):return
    def escape(t):return t.replace(chr(92),chr(92)*2).replace(' ',r'\s')
    path=Path('/etc/NetworkManager/system-connections')/(key+'.nmconnection')
    with path.open('x') as f:
        f.write(f"""[connection]
id={escape(name)}
uuid={key}
type=wifi
autoconnect=true
[wifi]
mode=infrastructure
ssid={raw}
[wifi-security]
key-mgmt=wpa-psk
psk={escape(password)}
[ipv4]
method=auto
[ipv6]
method=auto
""")
    def nm(*args):
        return subprocess.run(['/usr/bin/nmcli','-w','30',*args],timeout=35,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode==0
    if nm('connection','load',str(path)) and nm('connection','up','uuid',key):
        c.sendall(b'OK')
    else:
        nm('connection','delete','uuid',key)
        path.unlink(missing_ok=True)
with socket.socket(socket.AF_UNIX) as s:
    s.bind('/run/sofiar-guest/run/cheip-wifi.sock')
    os.chown('/run/sofiar-guest/run/cheip-wifi.sock',0,32011)
    os.chmod('/run/sofiar-guest/run/cheip-wifi.sock',0o660)
    s.listen(2)
    while True:
        c,_=s.accept()
        with c:
            try:connect(c)
            except (ValueError,OSError,IndexError,subprocess.TimeoutExpired):pass
