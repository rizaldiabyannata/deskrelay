#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
root="$(cd .. && pwd)"
local="$root/target/h2/usr"
export PATH="$local/bin:$PATH"
export GST_PLUGIN_PATH="$local/lib/$(uname -m)-linux-gnu/gstreamer-1.0${GST_PLUGIN_PATH:+:$GST_PLUGIN_PATH}"
# Hanya lo dalam namespace sementara, termasuk proses Chrome dan ICE.
exec unshare -Urn bash -c 'ip link set lo up && ip route add default dev lo && exec unshare -U --map-user="$1" --map-group="$2" node local.mjs "${@:3}"' h2 "$(id -u)" "$(id -g)" "$@"
