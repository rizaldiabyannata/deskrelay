"""Adapter Sway khusus sesi uji tanpa pengelola output lain."""
import json
import os
from pathlib import Path
import re
import socket
import struct
import subprocess as sp
import sys

def stamp(check_peer=False):
    ipc = Path(os.environ["SWAYSOCK"])
    display = Path(os.environ["XDG_RUNTIME_DIR"]) / os.environ["WAYLAND_DISPLAY"]
    if not ipc.is_socket() or not display.is_socket():
        raise RuntimeError("Socket Sway hilang")
    if check_peer:
        peers = []
        for path in (ipc, display):
            with socket.socket(socket.AF_UNIX) as sock:
                sock.connect(str(path))
                peers.append(struct.unpack("3i",sock.getsockopt(socket.SOL_SOCKET,socket.SO_PEERCRED,12)))
        if peers[0]!=peers[1] or peers[0][1]!=os.getuid():
            raise RuntimeError("Compositor IPC dan Wayland berbeda")
    return [[p.stat().st_dev, p.stat().st_ino, p.stat().st_ctime_ns] for p in (ipc,display)]

class Sway:
    def __init__(self):
        self.identity = stamp(check_peer=True)

    def query(self,*args):
        if stamp()!=self.identity:
            raise RuntimeError("Compositor berubah")
        return json.loads(sp.check_output(["swaymsg","-r",*args],timeout=3))

    def command(self,cmd):
        if not all(r["success"] for r in self.query(cmd)):
            raise RuntimeError("Perintah Sway gagal")

    def windows(self):
        result = {}
        def visit(node, output=None):
            if node["type"] == "output":
                output = node["name"]
            if node.get("pid") or node.get("window"):
                result[node["id"]] = (output, node["focused"])
            for sub in node["nodes"] + node["floating_nodes"]:
                visit(sub, output)
        visit(self.query("-t", "get_tree"))
        return result

    def inventory(self):
        result = {}
        for item in self.query("-t","get_outputs"):
            if item["name"] in result:
                raise RuntimeError("Nama ganda")
            result[item["name"]] = {k:item.get(k) for k in
                ("id","active","current_mode","rect","scale","transform")}
        return result

def save(path,record):
    tmp = path.with_suffix(".tmp")
    with tmp.open("w") as file:
        json.dump(record,file)
        file.flush()
        os.fsync(file.fileno())
    tmp.replace(path)

def verify(record,items,socket):
    name = record.get("name","")
    item = items.get(name,{})
    if (record.get("socket") != socket or not re.fullmatch(r"HEADLESS-[0-9]+",name)
        or name in record["before"] or not item.get("active")
        or not isinstance(record.get("id"),int) or record["id"] <= 0
        or record["id"] != item.get("id")):
        raise RuntimeError("Identitas output tidak dapat dipastikan")
    return item

def mode_ok(item):
    mode = item.get("current_mode") or {}
    rect = item.get("rect") or {}
    return (mode.get("width"),mode.get("height"),mode.get("refresh"),
            rect.get("width"),rect.get("height")) == (1280,720,60000,1280,720)

def prepare(adapter,path,socket):
    current = adapter.inventory()
    if path.exists():
        record = json.loads(path.read_text())
        item = verify(record,current,socket)
        if "recovering" in record or not record.get("ready") or not mode_ok(item):
            raise RuntimeError("Perlu rekonsiliasi manual")
        print("Output terverifikasi tersedia untuk pemulihan",file=sys.stderr)
        return record
    if not any(i["active"] for i in current.values()):
        raise RuntimeError("Tidak ada output awal")
    record = dict(before=current,socket=socket)
    save(path,record)
    adapter.command("create_output")
    after = adapter.inventory()
    added = after.keys()-current.keys()
    if len(added)!=1 or any(after.get(k)!=v for k,v in current.items()):
        raise RuntimeError("Inventaris ambigu")
    name = added.pop()
    record.update(name=name,id=after[name]["id"])
    verify(record,after,socket)
    save(path,record)
    try:
        verify(record,adapter.inventory(),socket)
        adapter.command(f"output {name} mode 1280x720@60Hz")
        final = adapter.inventory()
        item = verify(record,final,socket)
        if not mode_ok(item) or any(final.get(k)!=v for k,v in current.items()):
            raise RuntimeError("Layout berubah")
        r = item["rect"]
        for old in current.values():
            if old.get("active") and (b:=old.get("rect")) and (
                r["x"] < b["x"]+b["width"] and b["x"] < r["x"]+r["width"]
                and r["y"] < b["y"]+b["height"] and b["y"] < r["y"]+r["height"]):
                raise RuntimeError("Output bertumpuk")
        record["ready"] = True
        save(path,record)
        return record
    except Exception:
        verify(record,adapter.inventory(),socket)
        adapter.command(f"output {name} disable")
        if not adapter.inventory().get(name,{}).get("active"):
            path.unlink()
        raise

def recover(adapter, path, socket):
    record = json.loads(path.read_text())
    current = adapter.inventory()
    verify(record, current, socket)
    source = record["name"]
    def valid(name, items):
        old = record["before"][name]
        return (old.get("active") and old.get("id") and items.get(name) == old
                and (re.fullmatch(r"(eDP|DP|HDMI-A|DVI-D|LVDS|VGA)-[0-9-]+", name)
                     or (os.getenv("WLR_BACKENDS") == "headless" and name == "HEADLESS-1")))
    target = next((n for n in record["before"] if valid(n, current)), None)
    if not target or not record.get("ready"):
        raise RuntimeError("Tujuan tidak pasti")
    def check():
        items = adapter.inventory()
        verify(record, items, socket)
        if not valid(target, items):
            raise RuntimeError("Tujuan berubah")
    windows = adapter.windows()
    ids = set(record.get("recovering", []))
    ids.update(i for i, (name, _) in windows.items() if name == source)
    if not all(type(i) is int and i > 0 for i in ids):
        raise RuntimeError("ID tidak valid")
    record["recovering"] = sorted(ids)
    save(path, record)
    for i in sorted(ids):
        check()
        location = adapter.windows().get(i)
        if location and location[0] == source:
            adapter.command(f"[con_id={i}] move container to output {target}")
        if adapter.windows().get(i, (None,))[0] != target:
            raise RuntimeError("Lokasi belum terverifikasi")
        check()
        adapter.command(f"[con_id={i}] focus")
        if adapter.windows().get(i) != (target, True):
            raise RuntimeError("Fokus belum terverifikasi")

    def confirm():
        locations = adapter.windows()
        if (any(n == source for n, _ in locations.values())
            or any(locations.get(i, (None,))[0] != target for i in ids)):
            raise RuntimeError("Periksa lokasi")
    confirm()
    check()
    adapter.command(f"output {source} disable")
    after = adapter.inventory()
    if after.get(source, {}).get("active") or not valid(target, after):
        raise RuntimeError("Periksa output")
    confirm()
    path.unlink()

def capture(record):
    adapter = Sway()
    def check():
        if not mode_ok(verify(record,adapter.inventory(),stamp())):
            raise RuntimeError("Mode berubah")
    while True:
        check()
        data = sp.check_output(["grim","-t","ppm","-o",record["name"],"-"],timeout=2)
        check()
        header = b"P6\n1280 720\n255\n"
        if not data.startswith(header) or len(data)!=len(header)+1280*720*3:
            raise RuntimeError("Format berubah")
        sys.stdout.buffer.write(memoryview(data)[len(header):])
        sys.stdout.buffer.flush()

if __name__ == "__main__":
    os.umask(0o077)
    os.environ.pop("WAYLAND_SOCKET",None)
    try:
        if sys.argv[1]=="prepare":
            record = prepare(Sway(),Path(sys.argv[2]),stamp())
            item = verify(record,Sway().inventory(),stamp())
            print(record["name"],item["rect"]["x"],item["rect"]["y"])
        elif sys.argv[1]=="recover":
            recover(Sway(), Path(sys.argv[2]), stamp())
        elif sys.argv[1]=="capture":
            capture(json.loads(sys.argv[2]))
    except BrokenPipeError:
        os.dup2(os.open(os.devnull,os.O_WRONLY),1)
    except Exception:
        sys.exit("Sumber hilang atau kepemilikan ambigu. Periksa jurnal sebelum melanjutkan.")
