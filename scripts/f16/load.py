"""Sampel CPU dan GPU seluruh sistem selama satu kondisi uji LD-1605 (Linux).

Hanya angka persentase yang dicetak. Tidak ada nama proses, jendela atau berkas.
Pakai: python3 -I scripts/f16/load.py <label> <detik> [interval]
"""
import json
from pathlib import Path
import subprocess
import sys
import time


def cpu_times(stat):
    """(sibuk, total) dari baris `cpu` /proc/stat. iowait dihitung menganggur."""
    fields = [int(v) for v in stat.splitlines()[0].split()[1:8]]
    idle = fields[3] + fields[4]
    return sum(fields) - idle, sum(fields)


def percent(before, after):
    busy, total = after[0] - before[0], after[1] - before[1]
    return 100.0 * busy / total if total > 0 else 0.0


def gpu():
    """Beban GPU dalam persen, atau None bila driver tidak menyediakannya tanpa root."""
    for f in Path("/sys/class/drm").glob("card[0-9]*/device/gpu_busy_percent"):
        try:
            return float(f.read_text())
        except (OSError, ValueError):
            pass
    try:
        out = subprocess.run(["nvidia-smi", "--query-gpu=utilization.gpu", "--format=csv,noheader,nounits"],
                             capture_output=True, text=True, timeout=2)
        return float(out.stdout.split()[0]) if out.returncode == 0 else None
    except (OSError, ValueError, IndexError, subprocess.TimeoutExpired):
        return None


def summary(samples):
    """Median dan p95 nearest-rank, dibulatkan 1 desimal."""
    if not samples:
        return None, None
    s = sorted(samples)
    p95 = s[max(0, -(-95 * len(s) // 100) - 1)]
    mid = len(s) // 2
    p50 = s[mid] if len(s) % 2 else (s[mid - 1] + s[mid]) / 2
    return round(p50, 1), round(p95, 1)


def measure(label, seconds, interval=1.0, read=lambda: Path("/proc/stat").read_text(), sleep=time.sleep):
    cpu, gpus = [], []
    last = cpu_times(read())
    for _ in range(max(1, int(seconds / interval))):
        sleep(interval)
        now = cpu_times(read())
        cpu.append(percent(last, now))
        last = now
        g = gpu()
        if g is not None:
            gpus.append(g)
    c50, c95 = summary(cpu)
    g50, g95 = summary(gpus)
    return {"label": label, "n": len(cpu), "interval_s": interval,
            "cpu_p50": c50, "cpu_p95": c95, "gpu_p50": g50, "gpu_p95": g95}


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    label = "".join(c for c in sys.argv[1] if c.isalnum() or c in "-_")[:32]
    print(json.dumps(measure(label, float(sys.argv[2]), float(sys.argv[3]) if len(sys.argv) == 4 else 1.0)))
