"""Sumber RGB sintetis H2. Tidak pernah memakai socket desktop pengguna."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile
import time


def wait(check):
    for _ in range(100):
        if value := check():
            return value
        time.sleep(0.05)
    raise RuntimeError("Sumber uji tidak siap")


def capture(root):
    env = dict(PATH=os.environ["PATH"], HOME=str(root), XDG_RUNTIME_DIR=str(root),
               LANG="C.UTF-8", WLR_BACKENDS="headless", WLR_HEADLESS_OUTPUTS="1",
               WLR_RENDERER="pixman", WLR_LIBINPUT_NO_DEVICES="1")
    config = root / "config"
    config.write_text("xwayland disable\noutput HEADLESS-1 mode 1280x720@60Hz\ndefault_border none\n")
    children = []

    def launch(*cmd):
        child = sp.Popen(cmd, env=env, cwd=root, stdout=sp.DEVNULL, stderr=sp.DEVNULL)
        children.append(child)
        return child

    def inventory():
        result = sp.check_output(["swaymsg", "-r", "-t", "get_outputs"], env=env, timeout=2)
        outputs = json.loads(result)
        if len(outputs) != 1 or outputs[0]["name"] != "HEADLESS-1" or not outputs[0]["active"]:
            raise RuntimeError("Identitas output berubah")
        return outputs[0]["id"]

    try:
        sway = launch("sway", "-c", str(config))
        env["SWAYSOCK"] = str(wait(lambda: next(root.glob(f"sway-ipc.*.{sway.pid}.sock"), None)))
        env["WAYLAND_DISPLAY"] = wait(lambda: next(
            (p.name for p in root.glob("wayland-*") if p.is_socket()), None))
        identity = inventory()
        pattern = launch("foot", "--term=xterm-256color", "-o", "colors.background=672048",
                         "python3", "-u", "-c", """
import time
for n in range(10**9):
    print('\\033[HDeskRelay   B   1280 x 720   seed 42   frame %09d  Il1 O0' % n)
    print('\\033[4;1H' + ' ' * (n % 90) + '████████' + ' ' * (90 - n % 90))
    time.sleep(1/60)
""")
        time.sleep(0.35)
        while sway.poll() is None and pattern.poll() is None and inventory() == identity:
            data = sp.check_output(["grim", "-t", "ppm", "-o", "HEADLESS-1", "-"],
                                   env=env, timeout=2)
            header = b"P6\n1280 720\n255\n"
            if not data.startswith(header) or len(data) != len(header) + 1280 * 720 * 3:
                raise RuntimeError("Format capture berubah")
            sys.stdout.buffer.write(memoryview(data)[len(header):])
            sys.stdout.buffer.flush()
    finally:
        for child in reversed(children):
            child.terminate()
            try:
                child.wait(timeout=2)
            except sp.TimeoutExpired:
                child.kill()
                child.wait()


with tempfile.TemporaryDirectory(prefix="deskrelay-h2-") as folder:
    try:
        capture(Path(folder))
    except BrokenPipeError:
        os.dup2(os.open(os.devnull, os.O_WRONLY), 1)
