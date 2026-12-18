# DeskRelay · Rencana implementasi v0.1

Monitor kedua untuk host Rust di Linux Sway dan penerima Chrome/Chromium desktop melalui LAN. Paket ini berisi spesifikasi dan alat pemeriksaan dokumen. Belum ada aplikasi yang dapat dijalankan atau hasil pengujian mesin.

## Mulai di sini

1. Baca [aturan agen](AGENTS.md) dan [peta PRD](docs/README.md).
2. Buka [backlog](docs/BACKLOG.md). Untuk H1, mulai dengan probe LD-101 dan pola uji LD-601. Lanjutkan ke [uji Sway](docs/qa/README.md) sebelum integrasi.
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
