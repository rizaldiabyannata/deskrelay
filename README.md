# DeskRelay · Rencana implementasi v0.1

Monitor kedua untuk host Rust di Linux Sway dan penerima Chrome/Chromium desktop melalui LAN. Tahap H1 menyediakan CLI pemeriksaan dan pola sintetis. Streaming belum tersedia.

## Jalankan dari akar repo

Gunakan Rust edisi 2024 dan Node.js 22 untuk tes pola.

```sh
cargo test --locked
node --test fixtures/pattern.test.cjs
cargo run -- probe
cargo run -- media 0
```

Probe memerlukan Sway dan swaymsg. Pemeriksaan media memakai gst-inspect-1.0 serta port loopback sementara. Keduanya memakai GNU timeout. Lihat [prosedur audit](docs/qa/sway.md), [pola dua layar](fixtures/README.md) dan [hasil H1](docs/qa/runs/2026-12-19-h1.md).

## Mulai di sini

1. Baca [aturan agen](AGENTS.md) dan [peta PRD](docs/README.md).
2. Buka [backlog](docs/BACKLOG.md). Lanjutkan ke [uji Sway](docs/qa/README.md) sebelum integrasi.
3. Jalankan `python3 scripts/check_docs.py` dari akar repo. Untuk papan tugas eksternal, impor [CSV](docs/backlog.csv) dengan ID sebagai kunci unik dan dependensi dipisahkan spasi.

## Struktur kerja

| Lokasi | Tanggung jawab |
|---|---|
| [host](host/AGENTS.md) | Adapter display dan capture, sesi Rust, media, signaling, metrik dan CLI |
| [viewer](viewer/AGENTS.md) | Pairing, pemutar browser, status dan panel |
| [fixtures](fixtures/AGENTS.md) | Sumber sintetis, jam dan gangguan deterministik |
| [bench](bench/AGENTS.md) | Skenario, pengukuran dan laporan per konfigurasi |
| [docs](docs/README.md) | Sumber produk, PRD fitur, keputusan, risiko dan QA |
| [templates](docs/templates/README.md) | Format PRD, keputusan, bukti dan serah terima |

Jika digabungkan ke repo lama, bandingkan petunjuk agen yang sudah ada sebelum menggabungkan isinya. Pertahankan riwayat keputusan.
