#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${1:-} != --isolated ]]; then
  exec unshare -Urn bash -ec '
    ip link set lo up
    ip link add drtest type dummy
    ip addr add 10.42.0.1/24 dev drtest
    ip link set drtest up
    ip route add default dev drtest
    if [[ ${H5:-} == bandwidth ]]; then
      [[ ${H4:-} == gnome ]]
      export DR_LAB=$(mktemp -d)
      (
        until [[ -e "$DR_LAB/limit" ]]; do sleep .05; done
        tc qdisc add dev lo root tbf rate 8kbit burst 1600 latency 40ms
        touch "$DR_LAB/limited"
        sleep 2.5
        tc qdisc del dev lo root
        touch "$DR_LAB/restored"
      ) &
      helper=$!
      cleanup_bandwidth() {
        kill "$helper" 2>/dev/null || true
        wait "$helper" 2>/dev/null || true
        rm -rf -- "$DR_LAB"
      }
      trap cleanup_bandwidth EXIT
      unshare -U --map-user="$1" --map-group="$2" bash scripts/h3-test.sh --isolated
      exit
    fi
    exec unshare -U --map-user="$1" --map-group="$2" bash scripts/h3-test.sh --isolated
  ' h3 "$(id -u)" "$(id -g)"
fi
[[ "$(ls /proc/sys/net/ipv4/conf | sort | xargs)" == "all default drtest lo" ]]
umask 077
dir=$(mktemp -d)
export HOME="$dir" XDG_RUNTIME_DIR="$dir" WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
unset WAYLAND_SOCKET SWAYSOCK WAYLAND_DISPLAY DISPLAY DBUS_SESSION_BUS_ADDRESS XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME
export PATH="$PWD/target/h2/usr/bin:$PATH" GST_PLUGIN_PATH="$PWD/target/h2/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0"
trap 'if [[ -n ${sway_pid:-} ]]; then kill "$sway_pid" 2>/dev/null || true; wait "$sway_pid" || true; fi; rm -rf "$dir"' EXIT
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=DeskRelayLab -keyout "$dir/ca.key" -out "$dir/ca.pem" 2>/dev/null
openssl req -newkey rsa:2048 -nodes -subj /CN=DeskRelay -keyout "$dir/key.pem" -out "$dir/request" 2>/dev/null
openssl x509 -req -in "$dir/request" -CA "$dir/ca.pem" -CAkey "$dir/ca.key" -CAcreateserial -days 1 -out "$dir/cert.pem" -extfile <(printf 'subjectAltName=IP:10.42.0.1\nextendedKeyUsage=serverAuth\n')
for db in "$dir/.pki/nssdb" "$dir/.local/share/pki/nssdb"; do
  mkdir -p "$db"
  certutil -N -d "sql:$db" --empty-password
  certutil -A -d "sql:$db" -n DeskRelayLab -t 'C,,' -i "$dir/ca.pem"
done
if [[ ${H4:-} == gnome ]]; then
  unset PIPEWIRE_REMOTE PIPEWIRE_RUNTIME_DIR
  export XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=GNOME LIBGL_ALWAYS_SOFTWARE=1
  result=0
  dbus-run-session -- bash scripts/h3/gnome-lab.sh || result=$?
  sleep 1
  exit "$result"
fi
printf 'xwayland disable\noutput HEADLESS-1 mode 1280x720@60Hz\ndefault_border none\n' > "$dir/config"
sway -c "$dir/config" >/dev/null 2>&1 &
sway_pid=$!
export SWAYSOCK="$dir/sway-ipc.$(id -u).$sway_pid.sock"
for i in {1..100}; do [[ -S "$SWAYSOCK" ]] && break; sleep .05; done
for sock in "$dir"/wayland-*; do if [[ -S "$sock" ]]; then export WAYLAND_DISPLAY="${sock##*/}"; break; fi; done
[[ -S "$SWAYSOCK" && -S "$dir/$WAYLAND_DISPLAY" ]]
if [[ ${H4:-} == desktop ]]; then
  node viewer/desktop-test.mjs
  exit
fi
# Simulasikan proses awal yang berhenti setelah create tanpa cleanup.
python3 scripts/h3/output.py prepare "$dir/deskrelay-output.json"
protocol=scripts/h3/wlr-virtual-pointer-unstable-v1.xml
wayland-scanner client-header "$protocol" "$dir/ptr.h"
wayland-scanner private-code "$protocol" "$dir/ptr.c"
cc -I"$dir" scripts/h3/drag.c "$dir/ptr.c" -o "$dir/drag" $(pkg-config --cflags --libs wayland-client)
if [[ ${H4:-} == resources ]]; then timeout 60 python3 scripts/h3/resources.py; exit; fi
node viewer/h3-test.mjs
