"""Exercise the UI command protocol offline. No real power or network commands."""
import os, runpy, socket, sys, unittest
from pathlib import Path
from unittest.mock import patch,Mock
os.chdir(Path(__file__).resolve().parent)
power = runpy.run_path('runtime/power.py')

class Commands(unittest.TestCase):
    def client(self, file, args, reply=b'OK'):
        s=Mock()
        s.recv.return_value=reply
        s.makefile.return_value.read.side_effect=[reply,b""]
        with patch('sys.argv',[file]+args),patch('socket.socket') as maker,patch('os.execv',side_effect=SystemExit(0)) as execute:
            maker.return_value.__enter__.return_value=s
            with self.assertRaises(SystemExit) as ex:
                runpy.run_path('runtime/'+file,run_name='__main__')
            return ex.exception.code,s,execute
    def test_bluetooth(self):
        valid=runpy.run_path("runtime/btctl.py")["allowed"]
        self.assertTrue(valid(["--timeout","20","scan","on"]))
        self.assertTrue(valid(["--agent","NoInputNoOutput","--timeout","25","pair","00:11:22:33:44:55"]))
        self.assertFalse(valid(["trust","--help"]))
        self.assertFalse(valid(["discoverable","on"]))
        rc,s,_=self.client("doas",["-n","/usr/libexec/cheip/cheip-helper","btctl","devices"])
        self.assertEqual(rc,0)
        s.connect.assert_called_once_with("/run/cheip-bt.sock")
    def test_power_actions(self):
        for verb,action in [('off','poweroff'),('reboot','reboot')]:
            rc,s,_=self.client('doas',['/usr/libexec/cheip/cheip-helper','power',verb])
            self.assertEqual(rc,0)
            s.connect.assert_called_once_with('/run/cheip-power.sock')
            s.sendall.assert_called_once_with(verb.encode())
            a,b=socket.socketpair()
            with a,b,patch.dict(power['handle'].__globals__,authorized=lambda _:True),patch('subprocess.run',return_value=Mock(returncode=0)) as run:
                a.sendall(verb.encode())
                a.shutdown(socket.SHUT_WR)
                power['handle'](b)
                self.assertEqual(a.recv(2),b'OK')
                run.assert_called_once_with(['/usr/bin/systemctl','--no-block',action],timeout=8)
    def test_rejection(self):
        for data,ok in [(b'off',False),(b'reboot now',True),(b'off\n',True),(b'',True)]:
            a,b=socket.socketpair()
            with a,b,patch.dict(power['handle'].__globals__,authorized=lambda _:ok),patch('subprocess.run') as run:
                a.sendall(data)
                a.shutdown(socket.SHUT_WR)
                power['handle'](b)
                run.assert_not_called()
        rc,s,_=self.client('doas',['/usr/libexec/cheip/cheip-helper','power','off','now'])
        self.assertNotEqual(rc,0)
        s.connect.assert_not_called()
    def test_scan(self):
        args='-t -f IN-USE,SSID,SIGNAL,SECURITY dev wifi list --rescan yes'.split()
        rc,s,execute=self.client('nmcli',args)
        s.connect.assert_called_once_with('/run/cheip-wifi.sock')
        s.sendall.assert_called_once_with(b'scan')
        execute.assert_called_once_with('/usr/bin/nmcli',['nmcli']+args[:-1]+['no'])
    def test_connected_refresh(self):
        args="-t -f IN-USE,SSID,SIGNAL,SECURITY dev wifi list --rescan no".split()
        rc,s,execute=self.client("nmcli",args,reply=b"")
        s.sendall.assert_called_once_with(b"scan")
        execute.assert_called_once_with("/usr/bin/nmcli",["nmcli"]+args)
    def test_switch(self):
        for verb in ('on','off'):
            rc,s,_=self.client('nmcli',['radio','wifi',verb])
            self.assertEqual(rc,0)
            s.sendall.assert_called_once_with(verb.encode())
            s.connect.assert_called_once_with('/run/cheip-wifi.sock')
unittest.main()
