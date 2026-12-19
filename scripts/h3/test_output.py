import tempfile
import unittest
from pathlib import Path
from output import prepare, verify, save

class Adapter:
    def __init__(self):
        self.items = {"eDP-1": {"id": 1, "active": True}}
        self.commands = []
        self.fail = False

    def inventory(self):
        return self.items.copy()

    def command(self, cmd):
        self.commands.append(cmd)
        if cmd == "create_output":
            self.items["HEADLESS-2"] = {"active": True, "id": 8}
        elif cmd.endswith("disable"):
            del self.items["HEADLESS-2"]
        elif self.fail:
            raise RuntimeError()
        else:
            self.items["HEADLESS-2"] = dict(id=8, active=True, rect=dict(x=0,y=0,width=1280,height=720),
                current_mode=dict(width=1280,height=720,refresh=60000))

class Tests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name)/"journal"
        self.a = Adapter()

    def start(self):
        return prepare(self.a, self.path, "sway1")

    def test_restart(self):
        record = self.start()
        self.a.items["HEADLESS-3"] = {"id": 10, "active": True}
        self.assertEqual(self.start(), record)
        self.assertIn("HEADLESS-3", self.a.items)
        self.assertEqual(self.a.commands.count("create_output"), 1)
        self.assertNotIn("token", self.path.read_text())
        self.assertRaises(RuntimeError, verify, record, self.a.inventory(), "sway2")
        self.a.items["HEADLESS-2"]["id"] = 12
        self.assertRaises(RuntimeError, self.start)
        self.assertEqual(len(self.a.commands), 2)

    def test_crash_before_proof(self):
        save(self.path, {"before":self.a.inventory(),"socket":"sway1"})
        self.a.command("create_output")
        self.assertRaises(RuntimeError,self.start)
        self.assertEqual(len(self.a.commands),1)

    def test_reused_name_prevents_rollback(self):
        original = self.a.command
        def replace(cmd):
            if " mode " in cmd:
                self.a.items["HEADLESS-2"]["id"] = 90
                raise RuntimeError("Output diganti")
            original(cmd)
        self.a.command = replace
        self.assertRaises(RuntimeError, self.start)
        self.assertEqual(self.a.items["HEADLESS-2"]["id"], 90)
        self.assertEqual(self.a.commands, ["create_output"])
        self.assertTrue(self.path.exists())

    def test_rollback(self):
        self.a.fail = True
        self.assertRaises(RuntimeError,self.start)
        self.assertEqual(self.a.commands[-1],"output HEADLESS-2 disable")
        self.assertEqual(list(self.a.items),["eDP-1"])
        self.assertFalse(self.path.exists())

    def test_partial_then_recover(self):
        from output import recover
        self.start()
        original = self.a.command
        location = {42: ("HEADLESS-2", False)}
        self.a.windows = lambda: location
        with self.assertRaises(RuntimeError):
            recover(self.a, self.path, "sway1")
        self.assertTrue(self.path.exists())
        self.assertFalse(any("disable" in c for c in self.a.commands))
        def command(cmd):
            if cmd.startswith("[con_id=42]"):
                location[42] = ("eDP-1", cmd.endswith("focus"))
            else:
                original(cmd)
        self.a.command = command
        recover(self.a, self.path, "sway1")
        self.assertFalse(self.path.exists())
        self.assertEqual(self.a.items, {"eDP-1": {"id": 1, "active": True}})

    def test_replaced_target(self):
        from output import recover
        self.start()
        self.a.items["eDP-1"] = dict(active=True,id=99)
        self.assertRaises(RuntimeError, recover, self.a, self.path, "sway1")
        self.assertEqual(len(self.a.commands), 2)
