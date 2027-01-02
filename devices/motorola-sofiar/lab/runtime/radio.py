"""Start the built-in sofiar Qualcomm controller on its dedicated serial port."""
import fcntl, os, select, struct, subprocess, termios as T, time, tty
from pathlib import Path

port='/dev/ttyHS0'
assert 'androidboot.device=sofiar' in Path('/proc/cmdline').read_text().split()
assert Path('/sys/class/tty/ttyHS0/device').resolve().name=='4c90000.qcom,qup_uart'
assert not Path('/sys/class/bluetooth/hci0').exists()
if subprocess.run(['fuser',port],capture_output=True).returncode==0:
    raise SystemExit('port already in use')
subprocess.run(['rfkill','unblock','bluetooth'],check=True)
time.sleep(.25)

def configure(rate,flow):
    attrs=T.tcgetattr(fd)
    attrs[2]=T.CLOCAL|T.CREAD|T.CS8|(T.CRTSCTS if flow else 0)
    attrs[4]=attrs[5]=rate
    T.tcsetattr(fd,T.TCSANOW,attrs)
def open_port():
    dev=os.open(port,os.O_RDWR|os.O_NOCTTY|os.O_NONBLOCK)
    fcntl.flock(dev,fcntl.LOCK_EX|fcntl.LOCK_NB)
    tty.setraw(dev)
    fcntl.ioctl(dev,0x544d,0)
    return dev
def send(buf):
    while buf:
        if not select.select([], [fd], [], 2)[1]:raise TimeoutError('transmit')
        buf=buf[os.write(fd,buf):]
def read(n,t=2):
    response=bytearray()
    end=time.monotonic()+t
    while len(response)<n:
        if not select.select([fd],[],[],max(0,end-time.monotonic()))[0]:
            raise TimeoutError('response: '+response.hex())
        response.extend(os.read(fd,n-len(response)))
    return bytes(response)
def event():
    prefix=read(3)
    if prefix[0]!=4:raise ValueError('HCI header '+prefix.hex())
    return prefix[1],read(prefix[2])
fd=open_port()
for rate,pulse in ((T.B2400,0xc0),(T.B115200,0xfc)):
    configure(rate,False)
    send(bytes([pulse]))
    time.sleep(.15)
fcntl.ioctl(fd,0x544e,0)
os.close(fd)
fd=open_port()
configure(T.B115200,True)
time.sleep(.15)
T.tcflush(fd,T.TCIOFLUSH)
send(bytes.fromhex('01 00 fc 01 19'))
e,v=event()
print('version',e,v.hex())
if e!=255 or v[:6]!=bytes.fromhex('00020f000000') or v[8:]!=bytes.fromhex('020120010740'):
    raise RuntimeError('Unexpected Bluetooth revision')
fw=Path('/run/btfw/image')
patch=(fw/'cmbtfw12.tlv').read_bytes()
tags=bytearray((fw/'cmnv12.bin').read_bytes())
assert len(patch)==45611 and patch[16:20]==bytes.fromhex('0f000201') and patch[14]==3
assert len(tags)==2590 and tags[0]==4 and tags[4]==2
# Copy board data to RAM; keep the factory files read-only.
mac=next(x.partition('=')[2] for x in Path('/proc/cmdline').read_text().split() if x.startswith('androidboot.btmacaddr='))
addr=bytes.fromhex(mac.replace(':',''))[::-1]
assert len(addr)==6 and any(addr) and addr!=b'\xff'*6
j=8
end=j+int.from_bytes(tags[5:8],'little')
seen=set()
while j+12<=end:
    tag,size=struct.unpack_from('<HH',tags,j)
    j+=12
    assert j+size<=end<=len(tags)
    if tag==2:
        assert size==6
        tags[j:j+6]=addr
    if tag==17:
        assert size>=2
        tags[j]&=0x7f # H4 has no in-band sleep handshake
        tags[j+1]=14 # 3 Mbps
    if tag==27:
        assert size>=2
        tags[j]&=254
        tags[j+1]&=254
    seen.add(tag)
    j+=size
assert {2,17,27}<=seen,sorted(seen)
time.sleep(.06)
T.tcflush(fd,T.TCIFLUSH)
configure(T.B115200,False)
send(bytes.fromhex('01 48 fc 01 0e'))
time.sleep(.02)
configure(T.B3000000,True)
time.sleep(.12)
print('speed reply',os.read(fd,128).hex() if select.select([fd],[],[],1)[0] else 'none')
def download(raw,fast):
    for offset in range(0,len(raw),243):
        chunk=raw[offset:offset+243]
        send(bytes([1,0,252,len(chunk)+2,30,len(chunk)])+chunk)
        last=offset+len(chunk)==len(raw)
        if fast and not last:continue
        typ,msg=event()
        if typ!=255 or msg[:3]!=b'\x00\x04\x00':
            raise ValueError((offset,typ,msg.hex()))
        if not last or not fast:
            if select.select([fd],[],[],.06)[0]:
                typ,msg=event()
                if typ!=14:raise ValueError((offset,typ,msg.hex()))
    print('loaded',len(raw))
download(patch,True)
time.sleep(.1)
download(tags,False)
time.sleep(.1)
T.tcflush(fd,T.TCIFLUSH)
send(bytes.fromhex('01 03 0c 00'))
typ,msg=event()
print('reset',typ,msg.hex())
assert typ==14 and msg.endswith(b'\x03\x0c\x00')
send(bytes.fromhex('01 09 10 00'))
typ,msg=event()
assert typ==14 and msg.endswith(addr)
print('controller address verified')
if "HCI UART" in Path('/proc/tty/ldiscs').read_text() or "n_hci" in Path('/proc/tty/ldiscs').read_text():
    fcntl.ioctl(fd,T.TIOCSETD,struct.pack('i',15))
    fcntl.ioctl(fd,0x400455c8,0)
    print('H4 ready')
    while True:time.sleep(300)
