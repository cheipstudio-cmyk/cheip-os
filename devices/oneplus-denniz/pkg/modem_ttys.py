#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Bridge the MT6893 CCCI SIM1 AT/MUX channel to a legacy tty for ModemManager.

The kernel CCCI AT port is an 0710 basic-mode byte pipe, not a tty. ModemManager
only discovers subsystem=tty devices, so this daemon exposes the SIM1 AT channel
(DLCI 3) through an otherwise unused legacy pty pair (ptypN/ttypN). Bytes from
ModemManager on the slave are framed as UIH on DLCI 3; UIH payloads from the
modem are written back to the slave.

A root-only Unix socket (/run/denniz-modem-ctl.sock) also accepts single AT
commands for the mobile data helper. They are serialized with ModemManager's
traffic on the same AT channel.
"""
import argparse
import os
import re
import select
import socket
import sys
import time
import tty

sys.path.insert(0, '/usr/local/lib/mt6893-modem')
from modem_at_probe import AtError, FdReader, _write_retry  # noqa: E402
from modem_slot_probe import (BasicMux, DM, DISC, FLAG, SLOTS, SABM,  # noqa: E402
                              UA, UIH, basic_fcs, enter_basic)

MAX_PAYLOAD = 512
AT_TERMINAL = re.compile(rb'(?:\r?\n|\A)(?:OK|ERROR|\+CME ERROR:|\+CMS ERROR:)')


def parse_frame(buf):
    """Parse one complete basic-mode MUX frame from buf, like BasicMux.receive."""
    while True:
        start = buf.find(FLAG)
        if start < 0:
            buf.clear()
            return None
        if start:
            del buf[:start]
        if len(buf) < 4:
            return None
        address, control, size = buf[1:4]
        if address == FLAG or not address & 1:
            del buf[0]
            continue
        hlen = 4 if size & 1 else 5
        if len(buf) >= hlen:
            length = size >> 1
            if hlen == 5:
                length |= buf[4] << 7
            end = hlen + length
            if length > MAX_PAYLOAD:
                del buf[0]
                continue
            if len(buf) >= end + 2:
                if (buf[end + 1] != FLAG or
                        basic_fcs(bytes(buf[1:hlen])) != buf[end]):
                    del buf[0]
                    continue
                payload = bytes(buf[hlen:end])
                del buf[:end + 1]  # keep closing flag for a shared flag
                return address >> 2, control, payload
        return None


REG_LINE = re.compile(rb'(\+(?:CREG|CGREG|CEREG):)([^\r\n]*)')


def normalize_reg_payload(data):
    """MTK adds trailing fields ModemManager 1.25 does not parse in CREG."""
    if b'+CREG:' not in data and b'+CGREG:' not in data and b'+CEREG:' not in data:
        return data

    def repl(match):
        prefix, body = match.group(1), match.group(2)
        fields = body.split(b',')
        # MTK answers AT+CREG?/CGREG?/CEREG? with <n>=3; ModemManager's
        # parser only knows 0..2 and otherwise ignores the reply, leaving the
        # modem stuck in "enabled"/"searching" even when registered.  The
        # fields are the n=3 layout, so present it as n=2.
        if fields and fields[0].strip() == b'3':
            lead = fields[0][:len(fields[0]) - len(fields[0].lstrip())]
            fields[0] = lead + b'2'
        if len(fields) > 5:
            fields = fields[:5]
        return prefix + b','.join(fields)

    return REG_LINE.sub(repl, data)


ECPI_LINE = re.compile(rb'\+ECPI:[^\r\n]*(?:\r\n|\r|\n)?')
CIEV_LINE = re.compile(rb'(\+CIEV:[^,\r\n]*,)[ \t]*(\d+)')


def normalize_urc_payload(data):
    """Make MTK unsolicited results safe for ModemManager's generic AT parser.

    MTK reports call progress as +ECPI URCs, which ModemManager does not know:
    when one arrives during an AT command it is treated as an unhandled command
    response and the command fails (e.g. a redial right after a call). Drop
    them.  +CIEV is known to ModemManager, but MTK writes a space after the
    comma while ModemManager's regexp expects the value right after it, so
    remove the space to let it be consumed as a URC.
    """
    if b'+ECPI:' in data:
        data = ECPI_LINE.sub(b'', data)
        if not data.strip(b'\r\n'):
            return b''
    if b'+CIEV:' in data:
        data = CIEV_LINE.sub(rb'\1\2', data)
    return data


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--at-device', default='/dev/ccci-at-10209000.modem-platform')
    ap.add_argument('--master', default='/dev/ptyp5')
    ap.add_argument('--slave', default='/dev/ttyp5')
    ap.add_argument('--slot', choices=('auto', '1', '2'), default='auto',
                    help='SIM slot to bridge (default: detect SIM1 or SIM2)')
    ap.add_argument('--enter-basic', action='store_true',
                    help='send the raw AT MUX startup chat on a fresh modem boot')
    ap.add_argument('--ready-file', default='/run/denniz-modem-tty')
    ap.add_argument('--mux-marker', default='/run/denniz-modem-mux')
    ap.add_argument('--ctl-socket', default='/run/denniz-modem-ctl.sock')
    ap.add_argument('--log', default='/var/log/cheip-denniz-modem-tty.log')
    ap.add_argument('--trace', action='store_true')
    args = ap.parse_args()

    logf = open(args.log, 'a', buffering=1)

    def log(*parts):
        logf.write('%s %s\n' % (time.strftime('%H:%M:%S'), ' '.join(str(p) for p in parts)))
        logf.flush()

    # Open the legacy pty master before the slave; on this kernel opening a
    # slave with no master returns EIO.
    master_fd = os.open(args.master, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
    at_fd = os.open(args.at_device, os.O_RDWR | os.O_NOFOLLOW | os.O_CLOEXEC)
    os.set_blocking(at_fd, False)
    # Hold the slave open and put it in raw mode; ModemManager opens the same
    # slave tty. The master stays open for the whole daemon lifetime.
    slave_fd = os.open(args.slave, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
    tty.setraw(slave_fd)

    mux = BasicMux(FdReader(at_fd), lambda data: _write_retry(
        lambda d: os.write(at_fd, d), data))

    def enable_and_check_sim(mux_obj, dlci):
        # After MD release the modem starts with CFUN=0 (radio off); SIM is
        # busy until the radio is enabled. Do that, then wait until the SIM is
        # ready (messaging setup fails if ModemManager probes while off).
        for _ in range(10):
            try:
                lines = mux_obj.exchange(dlci, 'AT+CFUN?', 2.0, prefix='+CFUN:')
                if any('+CFUN: 1' in line for line in lines):
                    break
            except AtError:
                pass
            try:
                mux_obj.exchange(dlci, 'AT+CFUN=1', 6.0)
            except AtError:
                pass
            time.sleep(1)
        for _ in range(60):
            try:
                lines = mux_obj.exchange(dlci, 'AT+CPIN?', 2.0, prefix='+CPIN:')
                text = ' '.join(lines)
                if '+CPIN: READY' in text:
                    log('radio ready:', text)
                    return True
                if '+CME ERROR: 14' not in text and ('ERROR' in lines or '+CPIN:' in text):
                    log('radio state:', text)
                    return False
            except AtError:
                pass
            time.sleep(0.5)
        return False

    def wait_network(mux_obj, dlci):
        try:
            mux_obj.exchange(dlci, 'AT+ECPI=0', 2.0)
        except AtError:
            pass
        for _ in range(80):
            try:
                lines = mux_obj.exchange(dlci, 'AT+CREG?', 2.0, prefix='+CREG:')
                text = ' '.join(lines)
                m = re.search(r'\+CREG:\s*\d+,\s*(\d+)', text)
                if m and int(m.group(1)) in (1, 5):
                    log('network registered:', text)
                    return True
            except AtError:
                pass
            time.sleep(1)
        log('network: not registered yet, continuing')
        return False

    log('opening', args.at_device, 'to', args.slave)
    try:
        if args.enter_basic:
            enter_basic(mux.reader, mux.write)
            log('entered basic MUX')
            try:
                open(args.mux_marker, 'w').close()
            except OSError:
                pass
        mux.open_channel(0, 4.0)
        if args.slot == 'auto':
            # The Nord 2 tray has SIM1 (DLCI 3) and SIM2 (DLCI 8); probe both
            # and bridge whichever has a ready card (SIM1 first if both do).
            chosen = None
            for slot in (1, 2):
                dlci = SLOTS[slot]
                try:
                    mux.open_channel(dlci, 4.0)
                except AtError as e:
                    log('slot %d channel failed: %s' % (slot, e))
                    continue
                log('AT channel open dlci=%d slot=%d' % (dlci, slot))
                if enable_and_check_sim(mux, dlci):
                    chosen = slot
                    break
                log('slot %d: no ready SIM' % slot)
            sim_ok = chosen is not None
            if chosen is None:
                # Keep SIM1 as the default so ModemManager still reports
                # sim-missing until a card is inserted.
                chosen = 1
                dlci = SLOTS[chosen]
                log('no SIM ready in either slot, defaulting to SIM1')
            else:
                dlci = SLOTS[chosen]
                log('using SIM%d (dlci=%d)' % (chosen, dlci))
            if sim_ok:
                wait_network(mux, dlci)
        else:
            chosen = int(args.slot)
            dlci = SLOTS[chosen]
            mux.open_channel(dlci, 4.0)
            log('AT channel open dlci=%d slot=%d' % (dlci, chosen))
            if enable_and_check_sim(mux, dlci):
                wait_network(mux, dlci)
    except Exception as e:
        log('startup failed:', type(e).__name__, str(e))
        return 1

    # Root-only control socket for the mobile-data helper.
    try:
        os.unlink(args.ctl_socket)
    except OSError:
        pass
    ctl_srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    ctl_srv.bind(args.ctl_socket)
    os.chmod(args.ctl_socket, 0o600)
    ctl_srv.listen(8)
    ctl_srv.setblocking(False)

    try:
        open(args.ready_file, 'w').close()
    except OSError:
        pass
    log('ready: %s' % args.ready_file)

    tty_in = bytearray()
    tty_out = bytearray()

    def queue_tty_out(data):
        if data:
            tty_out.extend(data)

    def send_mux(payload):
        try:
            if args.trace:
                log('AT>', repr(payload[:160]))
            mux.send(dlci, UIH, payload)
        except Exception as e:
            log('mux send failed:', type(e).__name__, str(e))
            raise

    tty_pending = False
    tty_pending_since = 0.0
    tty_resp_tail = b''

    def note_tty_response(data):
        nonlocal tty_pending, tty_resp_tail
        # ModemManager keeps one command in flight on its serial port.
        tty_resp_tail = (tty_resp_tail + data)[-4096:]
        if AT_TERMINAL.search(tty_resp_tail):
            tty_pending = False
            tty_resp_tail = b''

    def flush_tty_in():
        nonlocal tty_pending, tty_pending_since
        while tty_in:
            idx_cr = tty_in.find(b'\r')
            idx_sub = tty_in.find(b'\x1a')
            cands = [i for i in (idx_cr, idx_sub) if i >= 0]
            if not cands:
                break
            idx = min(cands)
            payload = bytes(tty_in[:idx + 1])
            ch = tty_in[idx]
            del tty_in[:idx + 1]
            if ch == 0x0d:
                while tty_in and tty_in[0] == 0x0a:
                    del tty_in[0]
            if len(payload) > MAX_PAYLOAD:
                log('dropping oversized AT payload', len(payload))
                continue
            tty_pending = True
            tty_pending_since = time.monotonic()
            send_mux(payload)

    # Control socket state: connections waiting for a complete line, queued
    # commands, and the one helper command currently on the AT channel.
    ctl_readers = {}
    ctl_queue = []
    active_ctl = None

    def finish_ctl(fd, response):
        try:
            conn = socket.fromfd(fd, socket.AF_UNIX, socket.SOCK_STREAM)
            os.close(fd)
            conn.settimeout(1.0)
            conn.sendall(response)
            conn.close()
        except OSError:
            try:
                os.close(fd)
            except OSError:
                pass

    def start_ctl_if_ready():
        nonlocal active_ctl, tty_pending
        if active_ctl is not None or not ctl_queue:
            return
        now = time.monotonic()
        if tty_pending and now - tty_pending_since < 4.0:
            return
        if tty_pending:
            tty_pending = False
        fd, cmd = ctl_queue.pop(0)
        if not cmd:
            finish_ctl(fd, b'\r\nERROR\r\n')
            return
        if len(cmd) > MAX_PAYLOAD - 2:
            finish_ctl(fd, b'\r\nERROR\r\n')
            return
        if args.trace:
            log('CTL>', repr(cmd[:160]))
        try:
            send_mux(cmd.encode('ascii') + b'\r')
        except Exception:
            finish_ctl(fd, b'\r\nERROR\r\n')
            return
        active_ctl = {'fd': fd, 'buf': bytearray(), 'started': now}

    def handle_frame(channel, control, payload):
        nonlocal active_ctl
        kind = control & ~0x10
        if channel == 0:
            if kind == SABM:
                mux.send(0, UA | (control & 0x10))
            return
        if channel != dlci:
            return
        if kind == SABM:
            mux.send(dlci, UA | (control & 0x10))
            return
        if kind in (DM, DISC):
            log('dlci %d closed control=0x%02x' % (dlci, control))
            return
        if kind == UIH:
            if active_ctl is not None:
                if args.trace:
                    log('CTL<', repr(payload[:160]))
                active_ctl['buf'].extend(payload)
                if AT_TERMINAL.search(active_ctl['buf']):
                    buf = bytes(active_ctl['buf'])
                    fd = active_ctl['fd']
                    active_ctl = None
                    finish_ctl(fd, buf)
                return
            payload = normalize_urc_payload(normalize_reg_payload(payload))
            if not payload:
                return
            if args.trace:
                log('AT<', repr(payload[:160]))
            note_tty_response(payload)
            queue_tty_out(payload)

    at_buf = mux.buffer
    while True:
        now = time.monotonic()
        start_ctl_if_ready()
        if tty_pending and now - tty_pending_since > 4.0:
            tty_pending = False
        if active_ctl is not None and now - active_ctl['started'] > 20.0:
            fd = active_ctl['fd']
            active_ctl = None
            finish_ctl(fd, b'\r\nERROR\r\n')
        rfds = [at_fd, ctl_srv] + list(ctl_readers)
        if active_ctl is None:
            rfds.append(master_fd)
        try:
            r, _, _ = select.select(rfds, [master_fd] if tty_out else [], [], 0.1)
        except InterruptedError:
            continue
        if at_fd in r:
            try:
                chunk = os.read(at_fd, 4096)
            except BlockingIOError:
                chunk = b''
            if chunk:
                at_buf.extend(chunk)
                while True:
                    item = parse_frame(at_buf)
                    if item is None:
                        break
                    handle_frame(*item)
        if ctl_srv in r:
            while True:
                try:
                    conn, _ = ctl_srv.accept()
                except BlockingIOError:
                    break
                conn.setblocking(False)
                ctl_readers[conn.fileno()] = (conn, bytearray())
        for fd in list(ctl_readers):
            if fd not in r:
                continue
            conn, buf = ctl_readers[fd]
            try:
                chunk = conn.recv(512)
            except BlockingIOError:
                continue
            except OSError:
                chunk = b''
            if not chunk:
                del ctl_readers[fd]
                try:
                    conn.close()
                except OSError:
                    pass
                continue
            buf.extend(chunk)
            if b'\n' in buf:
                line = bytes(buf.split(b'\n', 1)[0]).strip()
                del ctl_readers[fd]
                conn.detach()
                try:
                    os.set_blocking(fd, True)
                except OSError:
                    pass
                try:
                    cmd = line.decode('ascii')
                except UnicodeDecodeError:
                    finish_ctl(fd, b'\r\nERROR\r\n')
                    continue
                ctl_queue.append((fd, cmd))
            elif len(buf) > 512:
                del ctl_readers[fd]
                conn.close()
        if active_ctl is None and master_fd in r:
            try:
                chunk = os.read(master_fd, 4096)
            except BlockingIOError:
                chunk = b''
            if chunk:
                tty_in.extend(chunk)
                flush_tty_in()
        if tty_out:
            try:
                n = os.write(master_fd, tty_out)
                del tty_out[:n]
            except BlockingIOError:
                pass
    return 0


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(0)
