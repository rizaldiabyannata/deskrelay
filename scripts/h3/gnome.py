"""Adapter Mutter. Hanya RecordVirtual, tanpa pemilihan sumber cadangan."""
import fcntl
import json
import os
from pathlib import Path
import select
import socket
import struct
import subprocess
import sys
import tempfile
import time

CAST = "org.gnome.Mutter.ScreenCast"
CONFIG = "org.gnome.Mutter.DisplayConfig"
SIZE = 1280 * 720 * 3


def extension(before, after):
    if not before or len(after) != len(before) + 1 or not before.items() <= after.items():
        raise ValueError("Inventaris berubah")
    name, = after.keys() - before.keys()
    x, y, w, h, scale, primary, *_ = after[name]
    if not name.startswith("Meta-") or (w, h, scale, primary) != (1280, 720, 1, False):
        raise ValueError("Mode virtual tidak sesuai")
    for a, b, width, height, *_ in before.values():
        if x < a + width and a < x + w and y < b + height and b < y + h:
            raise ValueError("Monitor bertumpuk")
    return name


def serial_for(objects, node, pid):
    props = {o["id"]: o["info"]["props"] for o in objects
             if "props" in (o.get("info") or {})}
    p = props.get(node, {})
    serial = p.get("object.serial")
    if (p.get("media.class") != "Stream/Output/Video"
            or p.get("media.name") != "meta-screen-cast-src"
            or p.get("node.name") != "gnome-shell"
            or props.get(p.get("client.id"), {}).get("pipewire.sec.pid") != pid
            or type(serial) is not int or serial <= 0):
        raise ValueError("Identitas PipeWire tidak cocok")
    return serial


def credentials(sock):
    return struct.unpack("3i", sock.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))


def inventory(display):
    _, monitors, logical, options = display.GetCurrentState(timeout=2)
    result = {}
    for x, y, scale, rotation, primary, specs, _ in logical:
        spec, = specs
        modes, = [m[1] for m in monitors if m[0] == spec]
        current, = [m for m in modes if m[-1].get("is-current")]
        w, h = current[1:3]
        if rotation % 2:
            w, h = h, w
        factor = scale if options.get("layout-mode", 1) == 1 else 1
        result[str(spec[0])] = (int(x), int(y), round(w/factor), round(h/factor),
                                float(scale), bool(primary), tuple(spec), current[0], rotation)
    if not result or len(result) != len(logical):
        raise ValueError("Inventaris tidak unik")
    return result


def screens(state):
    return [dict(name=k, width=v[2], height=v[3]) for k, v in state.items()]


def wait_for(check):
    end = time.monotonic() + 6
    while time.monotonic() < end:
        value = check()
        if value:
            return value
        time.sleep(.05)
    raise TimeoutError()


def serve(server, pipeline, display, layout, closed, context, gst):
    sink = pipeline.get_by_name("out")
    bus = pipeline.get_bus()
    peer = None
    check_at = 0
    encoder = Path(__file__).resolve().parents[2] / "deskrelay-h2"
    while True:
        while context.pending():
            context.iteration(False)
        if closed or bus.pop_filtered(gst.MessageType.ERROR | gst.MessageType.EOS):
            raise RuntimeError("Sumber hilang")
        if time.monotonic() >= check_at:
            if inventory(display) != layout:
                raise ValueError("Tata letak berubah")
            check_at = time.monotonic() + .5
        ready, _, _ = select.select([sys.stdin, server], [], [], 0 if peer else .2)
        if sys.stdin in ready:
            return
        if server in ready:
            candidate, _ = server.accept()
            pid, uid, _ = credentials(candidate)
            if peer or uid != os.getuid() or Path(f"/proc/{pid}/exe").resolve() != encoder:
                candidate.close()
                continue
            peer = candidate
            peer.settimeout(1)
        if peer:
            sample = sink.emit("try-pull-sample", gst.SECOND)
            if not sample or sample.get_buffer().get_size() != SIZE:
                raise ValueError("Frame tidak valid")
            try:
                peer.sendall(sample.get_buffer().extract_dup(0, SIZE))
            except OSError:
                peer.close()
                peer = None


def main():
    import dbus
    from dbus.mainloop.glib import DBusGMainLoop
    import gi
    gi.require_version("Gst", "1.0")
    from gi.repository import GLib, Gst

    os.umask(0o077)
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    owner = bus.get_name_owner(CAST)
    if owner != bus.get_name_owner(CONFIG):
        raise ValueError("Sesi berbeda")
    with socket.socket(socket.AF_UNIX) as wayland:
        wayland.connect(str(runtime / os.environ["WAYLAND_DISPLAY"]))
        pid, uid, _ = credentials(wayland)
    daemon = dbus.Interface(bus.get_object("org.freedesktop.DBus", "/org/freedesktop/DBus"),
                            "org.freedesktop.DBus")
    if uid != os.getuid() or daemon.GetConnectionUnixProcessID(owner) != pid:
        raise ValueError("Compositor berbeda")

    def interface(name, path):
        return dbus.Interface(bus.get_object(owner, path), name)

    display = interface(CONFIG, "/org/gnome/Mutter/DisplayConfig")
    before = inventory(display)
    if sys.argv[1:] == ["probe"]:
        print(json.dumps(screens(before)))
        return
    if sys.argv[1:] != ["serve"]:
        raise ValueError()
    Gst.init(None)
    lock = (runtime / "deskrelay-gnome.lock").open("a")
    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    cast = interface(CAST, "/org/gnome/Mutter/ScreenCast")
    session = interface(CAST + ".Session", cast.CreateSession(dbus.Dictionary(signature="sv")))
    pipeline = None
    closed = []
    try:
        session.connect_to_signal("Closed", lambda: closed.append(True))
        path = session.RecordVirtual({"cursor-mode": dbus.UInt32(1, variant_level=1)})
        stream = interface(CAST + ".Stream", path)
        nodes = []
        context = GLib.MainContext.default()
        stream.connect_to_signal("PipeWireStreamAdded", lambda node: nodes.append(int(node)))
        session.Start()

        def received():
            context.iteration(False)
            return nodes

        node, = wait_for(received)
        objects = json.loads(subprocess.check_output(["pw-dump"], timeout=3))
        serial = serial_for(objects, node, pid)
        pipeline = Gst.parse_launch(
            f"pipewiresrc target-object={serial} always-copy=true keepalive-time=50 "
            "! video/x-raw,width=1280,height=720 ! videoconvert ! video/x-raw,format=RGB "
            "! appsink name=out sync=false max-buffers=1 drop=true")
        pipeline.set_state(Gst.State.PLAYING)
        sample = pipeline.get_by_name("out").emit("try-pull-sample", 6 * Gst.SECOND)
        if not sample or sample.get_buffer().get_size() != SIZE:
            raise RuntimeError("Negosiasi gagal")
        layout = inventory(display)
        name = extension(before, layout)
        with tempfile.TemporaryDirectory(dir=runtime) as folder, socket.socket(socket.AF_UNIX) as server:
            address = folder + "/video"
            server.bind(address)
            server.listen(1)
            print(json.dumps(dict(name=name, monitors=screens(layout), socket=address)), flush=True)
            serve(server, pipeline, display, layout, closed, context, Gst)
    finally:
        if pipeline:
            pipeline.set_state(Gst.State.NULL)
        if not closed:
            session.Stop()
        wait_for(lambda: inventory(display) == before)


if __name__ == "__main__":
    main()
