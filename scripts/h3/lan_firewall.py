"""Aturan runtime firewalld milik satu proses DeskRelay (siaran F15 atau Kendali Bersama F16)."""
import ipaddress
import json
import pathlib
import re
import secrets
import subprocess
import sys

PRIVATE = tuple(map(ipaddress.ip_network, ("10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16")))


def read(*args):
    return subprocess.check_output(args, text=True, timeout=12).strip()


def network(ip, interfaces):
    matches = [(dev["ifname"], ipaddress.IPv4Interface((ip, addr["prefixlen"])).network)
               for dev in interfaces for addr in dev["addr_info"] if addr["local"] == ip]
    (name, subnet), = matches
    if not any(subnet.subnet_of(block) for block in PRIVATE):
        raise ValueError("LAN tidak valid")
    return name, subnet


def start(ip, pid, port=8443, comm="deskrelay-lan", proto="tcp"):
    if pid <= 1 or pathlib.Path(f"/proc/{pid}/comm").read_text().strip() != comm:
        raise ValueError("Listener tidak aktif")
    if pathlib.Path("/proc/sys/net/ipv4/conf/drtest").exists() and set(
            p.name for p in pathlib.Path("/proc/sys/net/ipv4/conf").iterdir()
    ) == {"all", "default", "lo", "drtest"}:
        return  # namespace lab tetap berbagi bus sistem
    manage(ip, pid, port, proto)


def manage(ip, pid, port=8443, proto="tcp"):
    if not 1024 <= port <= 65535 or proto not in ("tcp", "udp"):
        raise ValueError("Port tidak valid")
    if read("systemctl", "show", "firewalld", "-p", "ActiveState", "--value") in ("inactive", "failed"):
        return
    name, subnet = network(ip, json.loads(read("ip", "-j", "-4", "addr", "show", "up")))
    try:
        zone = read("firewall-cmd", "--get-zone-of-interface=" + name)
    except subprocess.CalledProcessError as exc:
        if exc.output.strip() != "no zone":
            raise
        zone = read("firewall-cmd", "--get-default-zone")
    if not re.fullmatch(r"[a-zA-Z0-9_.-]+", zone):
        raise ValueError("Zona tidak valid")
    priority = secrets.randbelow(32767) + 1
    rule = (f'rule family="ipv4" priority="{priority}" source address="{subnet}" '
            f'destination address="{ip}" port port="{port}" protocol="{proto}" accept')
    # Hanya program sistem yang dijalankan oleh manajer sistem. Argumen aturan selalu terpisah dari kode statis.
    cmd = f"/usr/bin/firewall-cmd --zone={zone}"
    subprocess.run([
        "/usr/bin/systemd-run", "--collect", "--quiet", "--service-type=exec",
        f"--unit=deskrelay-lan-{pid}-{proto}-{priority}",
        f"""--property=ExecStartPre=:/bin/sh -c '"$@" >/dev/null; test "$?" = 1' check {cmd} '--query-rich-rule={rule}'""",
        f"--property=ExecStartPre={cmd} '--add-rich-rule={rule}'",
        f"--property=ExecStop={cmd} '--remove-rich-rule={rule}'",
        "--property=NoNewPrivileges=yes", "--property=Restart=no",
        # Jendela penemuan UDP berakhir paling lama 90 detik walaupun proses masih hidup (ADR-19).
        *(["/usr/bin/timeout", "90"] if proto == "udp" else []),
        "/usr/bin/tail", f"--pid={pid}", "-s", "0.3", "-f", "/dev/null",
    ], check=True, timeout=90)


if __name__ == "__main__":
    start(sys.argv[1], int(sys.argv[2]), *(f(a) for f, a in zip((int, str, str), sys.argv[3:6])))
