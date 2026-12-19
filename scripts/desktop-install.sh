#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${1:-} != --built ]]; then
  bash scripts/h3-build.sh
  npm ci --prefix desktop
  npm run build --prefix desktop
  cargo build --locked --manifest-path desktop/Cargo.toml
fi
data="${XDG_DATA_HOME:-$HOME/.local/share}"
base="$data/deskrelay"
install -d "$base/scripts/h3" "$data/applications"
install -m755 desktop/target/debug/deskrelay-desktop target/debug/{deskrelay,deskrelay-lan,deskrelay-h2} "$base/"
install -m644 scripts/h3/{output,gnome,lan_firewall}.py "$base/scripts/h3/"
install -m644 desktop/icons/icon.png "$base/"
# Dependensi lokal opsional dari persiapan H2.
plugin="target/h2/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0/libgstnice.so"
if [[ -f $plugin ]]; then install -Dm644 "$plugin" "$base/gst/libgstnice.so"; fi
if [[ -x target/h2/usr/bin/grim ]]; then install -m755 target/h2/usr/bin/grim "$base/"; fi
cat > "$base/start" <<'SH'
#!/bin/sh
base=$(dirname "$0")
export PATH="$base:$PATH"
export GST_PLUGIN_PATH="$base/gst${GST_PLUGIN_PATH:+:$GST_PLUGIN_PATH}"
exec "$base/deskrelay-desktop"
SH
chmod 755 "$base/start"
entry="$data/applications/id.deskrelay.host.desktop"
cat > "$entry" <<ENTRY
[Desktop Entry]
Type=Application
Name=DeskRelay
Comment=Gunakan monitor kedua melalui LAN
Exec="$base/start"
Icon=$base/icon.png
Terminal=false
Categories=Utility;
ENTRY
if command -v desktop-file-validate >/dev/null; then desktop-file-validate "$entry"; fi
