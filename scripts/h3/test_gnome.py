import unittest
from gnome import extension, serial_for


class NativeHost(unittest.TestCase):
    def setUp(self):
        self.base = {"eDP-1": (0, 0, 1920, 1080, 1, True)}
        self.extra = (1920, 0, 1280, 720, 1, False)

    def test_only_one_distinct_virtual_screen(self):
        good = dict(self.base, **{"Meta-0": self.extra})
        self.assertEqual(extension(self.base, good), "Meta-0")
        for bad in [self.base, dict(good, extra=self.extra),
                    {"Meta-0": self.extra}, dict(self.base, HDMI=self.extra),
                    dict(self.base, **{"Meta-0": (100, 0, *self.extra[2:])}),
                    dict(good, **{"eDP-1": (0, 1, *self.base["eDP-1"][2:])})]:
            with self.assertRaises(ValueError):
                extension(self.base, bad)

    def test_exact_mutter_source(self):
        props = {"media.class": "Stream/Output/Video", "media.name": "meta-screen-cast-src",
                 "node.name": "gnome-shell", "object.serial": 72, "client.id": 8}
        nodes = [{"id": 4, "info": {"props": props}},
                 {"id": 8, "info": {"props": {"pipewire.sec.pid": 99}}}]
        self.assertEqual(serial_for(nodes, 4, 99), 72)
        for node, pid in [(4, 100), (5, 99)]:
            with self.assertRaises(ValueError):
                serial_for(nodes, node, pid)
        props["object.serial"] = "default"
        with self.assertRaises(ValueError):
            serial_for(nodes, 4, 99)
