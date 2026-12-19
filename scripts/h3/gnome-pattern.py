"""Dua jendela sintetis di compositor lab saja."""
import os
from pathlib import Path
import gi

assert os.environ["WAYLAND_DISPLAY"] == "wayland-test"
assert Path("/proc/sys/net/ipv4/conf/drtest").exists()
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, Gdk, GLib

display = Gdk.Display.get_default()
assert display.get_n_monitors() == 2
# Wayland tidak selalu melaporkan is_primary. Monitor awal lab berada di (0, 0).
original, = [m for m in (display.get_monitor(i) for i in range(2))
             if (m.get_geometry().x, m.get_geometry().y) == (0, 0)]
windows = []
for index in range(2):
    monitor = display.get_monitor(index)
    color = "#ea1515" if monitor == original else "#14ed27"
    window = Gtk.Window()
    css = Gtk.CssProvider()
    css.load_from_data(("window { background: " + color + "; }").encode())
    window.get_style_context().add_provider(css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
    if monitor != original and os.getenv("H5") == "bandwidth":
        area = Gtk.Fixed()
        bar = Gtk.EventBox()
        bar.set_size_request(32, 64)
        white = Gtk.CssProvider()
        white.load_from_data(b"* { background: white; }")
        bar.get_style_context().add_provider(white, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
        area.put(bar, 0, 64)
        window.add(area)
        frame = 0

        def move():
            global frame
            frame += 1
            area.move(bar, (frame % 100) * 12, 64)
            tmp = Path(os.environ["DR_LAB"]) / "next"
            tmp.write_text(str(frame))
            tmp.replace(tmp.with_name("frame"))
            return True

        GLib.timeout_add(50, move)
    window.fullscreen_on_monitor(window.get_screen(), index)
    window.show_all()
    windows.append(window)

# Pastikan kedua jendela masih tampil di monitor utama setelah Pulihkan.
restored = False

def check_restore(*_):
    def verify():
        global restored
        restored = display.get_n_monitors() == 1 and all(
            w.get_mapped() and display.get_monitor_at_window(w.get_window()) == original
            for w in windows
        )
        if not restored:
            print("GDK", display.get_n_monitors(), [(w.get_mapped(), display.get_monitor_at_window(w.get_window()) == original) for w in windows])
        Gtk.main_quit()
        return False

    GLib.timeout_add(1000, verify)


display.connect("monitor-removed", check_restore)
Gtk.main()
assert restored
