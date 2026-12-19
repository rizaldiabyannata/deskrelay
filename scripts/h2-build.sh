#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
lib="$PWD/target/h2/usr/lib/$(uname -m)-linux-gnu"
export PKG_CONFIG_PATH="$lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export GST_PLUGIN_PATH="$lib/gstreamer-1.0${GST_PLUGIN_PATH:+:$GST_PLUGIN_PATH}"
cd host
cargo build --locked --features h2 --bin deskrelay-h2
if [[ ${1:-} == --check ]]; then
  cargo fmt --check
  cargo test --locked --all-features
  cargo clippy --locked --all-features --all-targets -- -D warnings
fi
