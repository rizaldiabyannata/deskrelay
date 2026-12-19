#!/usr/bin/env bash
set -euo pipefail
[[ "$HOME" == "$XDG_RUNTIME_DIR" && "$HOME" == /tmp/tmp.* && -e /proc/sys/net/ipv4/conf/drtest ]]
pipewire >"$HOME/pw" 2>&1 & pw=$!
wireplumber >"$HOME/wp" 2>&1 & wp=$!
gnome-shell --wayland --headless --no-x11 --virtual-monitor 1280x720@60 --wayland-display wayland-test >"$HOME/shell" 2>&1 & gs=$!
trap 'kill "$gs" "$wp" "$pw" 2>/dev/null || true; wait || true' EXIT
export WAYLAND_DISPLAY=wayland-test SWAYSOCK="$HOME/sway-lama.sock"
gdbus wait --session --timeout 12 org.gnome.Mutter.ScreenCast
sleep 2
gst-inspect-1.0 pipewiresrc >/dev/null
node viewer/desktop-test.mjs
