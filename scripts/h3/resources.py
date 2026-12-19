"""Uji proses media dalam namespace jaringan terisolasi."""
import json
import os
from pathlib import Path
import socket
import subprocess
import time

def resources():
    workers = captures = 0
    for p in Path("/proc").glob("[0-9]*"):
        try:
            name = (p / "comm").read_text().strip()
            if name not in ("deskrelay-h2", "python3", "grim"):
                continue
            if not (p / "ns/net").samefile("/proc/self/ns/net"):
                continue
            if name == "deskrelay-h2":
                workers += 1
            elif name == "grim" or b"output.py\0capture\0" in (p / "cmdline").read_bytes():
                captures += 1
        except OSError:
            continue
    udp = sum(len(Path("/proc/net", f).read_text().splitlines()) - 1 for f in ("udp","udp6"))
    return workers, captures, udp

if __name__ == "__main__":
    assert sorted(name for _, name in socket.if_nameindex()) == ["drtest", "lo"]
    assert os.environ["WLR_BACKENDS"] == "headless"
    record = Path(os.environ["XDG_RUNTIME_DIR"], "deskrelay-output.json").read_text()
    baseline = resources()
    assert baseline == (0,0,0)
    for stage in ("capture","buffer","encoder","transport","normal"):
        env = dict(os.environ, DESKRELAY_LAN="10.42.0.1", DESKRELAY_OUTPUT=record,
                   DESKRELAY_TEST_FAIL=stage)
        with subprocess.Popen(["target/debug/deskrelay-h2"], env=env,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE) as worker:
            if stage != "normal":
                worker.wait(timeout=12)
            if stage == "normal":
                assert "offer" in json.loads(worker.stdout.readline())
                active = resources()
                assert active[0:2] == (1,1) and active[2] > 0, active
            _, errors = worker.communicate(timeout=12)
            if stage == "normal":
                assert worker.returncode == 0
            else:
                assert worker.returncode != 0 and f"injeksi {stage}".encode() in errors, stage
        for _ in range(100):
            if resources() == baseline:
                break
            time.sleep(.02)
        assert resources() == baseline
        print(stage, "worker/capture/UDP", baseline, "→", resources())
