"""Accept power menu actions only from a direct child of this Cheip shell."""
from pathlib import Path
import os
import socket
import struct
import subprocess

SOCKET = '/run/sofiar-guest/run/cheip-power.sock'
SHELL = '/run/sofiar-guest/usr/bin/cheip-shell'
COMMANDS = {b'off': 'poweroff', b'reboot': 'reboot'}


def authorized(conn):
    pid, uid, _ = struct.unpack('3i', conn.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))
    if uid != 32011:
        return False
    parent = int(Path(f'/proc/{pid}/status').read_text().split('PPid:')[1].split()[0])
    return os.path.samefile(f'/proc/{parent}/exe', SHELL)


def handle(conn):
    conn.settimeout(3)
    if not authorized(conn):
        return
    action = COMMANDS.get(conn.makefile('rb').read(8))
    if action is None:
        return
    # Let systemd stop services and unmount filesystems before kernel poweroff.
    result = subprocess.run(['/usr/bin/systemctl', '--no-block', action], timeout=8)
    if result.returncode == 0:
        conn.sendall(b'OK')
    else:
        # The menu keeps an opaque overlay after a rejected request.
        subprocess.run(['/usr/bin/systemctl', '--no-block', 'restart', 'cheip.service'], timeout=8)


def main():
    os.umask(0o077)
    with socket.socket(socket.AF_UNIX) as server:
        server.bind(SOCKET)
        os.chown(SOCKET, 0, 32011)
        os.chmod(SOCKET, 0o660)
        server.listen(2)
        while True:
            conn, _ = server.accept()
            with conn:
                try:
                    handle(conn)
                except (OSError, ValueError, IndexError, subprocess.TimeoutExpired):
                    pass


if __name__ == '__main__':
    main()
