#!/usr/bin/env bash
# Bangun tarball rilis Linux x86_64: biner release, skrip pembantu dan install.sh.
# Hasil: target/package/deskrelay-<versi>-linux-<arch>.tar.gz
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:-$(sed -n 's/^version = "\(.*\)"/\1/p' host/Cargo.toml | head -1)}
cargo build --locked --release --features h3 --bins
npm ci --prefix desktop
npm run build --prefix desktop
cargo build --locked --release --manifest-path desktop/Cargo.toml
name="deskrelay-$version-linux-$(uname -m)"
out=target/package/$name
rm -rf "$out" && install -d "$out/scripts/h3"
install -m755 desktop/target/release/deskrelay-desktop target/release/{deskrelay,deskrelay-lan,deskrelay-h2} "$out/"
install -m644 scripts/h3/{output,gnome,lan_firewall}.py "$out/scripts/h3/"
install -m644 desktop/icons/icon.png LICENSE "$out/"
install -m755 scripts/desktop-install.sh "$out/install.sh"
tar -C target/package -czf "target/package/$name.tar.gz" "$name"
echo "target/package/$name.tar.gz"
