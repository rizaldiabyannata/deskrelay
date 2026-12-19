import json
import subprocess
import unittest
from unittest.mock import patch

import lan_firewall as fw

IP = '192.168.5.11'
LAN = [{'ifname': 'wifi0', 'addr_info': [{'local': IP, 'prefixlen': 24}]}]


class Firewall(unittest.TestCase):
    def test_reject_unknown_ambiguous_and_public_subnets(self):
        for devices in [[], LAN * 2, [{'ifname': 'eth0', 'addr_info': [{'local': IP, 'prefixlen': 8}]}]]:
            with self.assertRaises(ValueError):
                fw.network(IP, devices)

    @patch('lan_firewall.subprocess.run')
    @patch('lan_firewall.read', return_value='inactive')
    def test_inactive(self, read, run):
        fw.manage(IP, 123)
        run.assert_not_called()

    @patch('lan_firewall.subprocess.run')
    @patch('lan_firewall.read', side_effect=['active', json.dumps(LAN), 'public'])
    def test_owned_runtime_only(self, read, run):
        fw.manage(IP, 123)
        args = run.call_args.args[0]
        rule, = [a.split('--add-rich-rule=')[1] for a in args if '--add-rich-rule=' in a]
        self.assertIn('source address="192.168.5.0/24"', rule)
        self.assertIn('destination address="192.168.5.11"', rule)
        self.assertIn('port port="8443" protocol="tcp" accept', rule)
        self.assertIn('--pid=123', args)
        self.assertNotIn('--permanent', ' '.join(args))
        self.assertTrue(any('ExecStop=' in a and '--remove-rich-rule=' + rule in a for a in args))
        self.assertTrue(any('--query-rich-rule=' + rule in a for a in args))

    @patch('lan_firewall.subprocess.run')
    @patch('lan_firewall.read', side_effect=['active', json.dumps(LAN), 'public'])
    def test_shared_control_port(self, read, run):
        fw.manage(IP, 123, 8444)
        self.assertIn('port port="8444" protocol="tcp" accept', ' '.join(run.call_args.args[0]))
        for port in (80, 70000):
            with self.assertRaises(ValueError):
                fw.manage(IP, 123, port)
        with self.assertRaises(ValueError):
            fw.manage(IP, 123, 8444, 'icmp')

    @patch('lan_firewall.subprocess.run')
    @patch('lan_firewall.read', side_effect=['active', json.dumps(LAN), 'public'])
    def test_discovery_window_is_bounded(self, read, run):
        fw.manage(IP, 123, 8444, 'udp')
        args = run.call_args.args[0]
        self.assertIn('port port="8444" protocol="udp" accept', ' '.join(args))
        self.assertEqual(args[args.index('/usr/bin/timeout') + 1], '90')
        self.assertTrue(any('ExecStop=' in a and 'protocol="udp"' in a for a in args))

    @patch('lan_firewall.subprocess.run', side_effect=subprocess.CalledProcessError(1, 'systemd-run'))
    @patch('lan_firewall.read', side_effect=['active', json.dumps(LAN), 'public'])
    def test_denied(self, read, run):
        with self.assertRaises(subprocess.CalledProcessError):
            fw.manage(IP, 123)
        run.assert_called_once()
