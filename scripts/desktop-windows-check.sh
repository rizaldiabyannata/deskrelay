#!/usr/bin/env bash
# Cek tipe dan clippy aplikasi desktop untuk Windows dari Linux (LD-1604). Hanya pemeriksaan:
# header CRT palsu cukup untuk build script `ring`, tetapi hasilnya tidak boleh dirilis.
# Build rilis dan installer NSIS dijalankan di Windows dengan `npx tauri build`.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
crt=$(mktemp -d)
trap 'rm -rf "$crt"' EXIT
cat >"$crt/assert.h" <<'H'
/* Hanya untuk cargo check lintas target; tidak pernah dirilis. */
#define assert(x) ((void)0)
H
cat >"$crt/stdlib.h" <<'H'
#include <stddef.h>
void abort(void);
H
cat >"$crt/string.h" <<'H'
#include <stddef.h>
void *memcpy(void *, const void *, size_t);
void *memset(void *, int, size_t);
void *memmove(void *, const void *, size_t);
int memcmp(const void *, const void *, size_t);
H
llvm=$(ls -d /usr/lib/llvm-*/bin | sort -V | tail -1)
rustup target add x86_64-pc-windows-msvc >/dev/null
cd "$root/desktop"
PATH="$llvm:$PATH" \
  CC_x86_64_pc_windows_msvc=clang-cl \
  AR_x86_64_pc_windows_msvc="$llvm/llvm-lib" \
  CFLAGS_x86_64_pc_windows_msvc="/imsvc $crt" \
  cargo clippy --target x86_64-pc-windows-msvc -- -D warnings
