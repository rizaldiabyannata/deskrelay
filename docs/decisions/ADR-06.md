# ADR-06 · Pemisahan metrik dan privasi

Acuan PRD · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

Statistik jaringan tidak mengukur kapan piksel berubah.

## Keputusan

Pisahkan RTT, estimasi buffer, decode dan delta kamera. Ekspor lokal terbatas angka, versi dan profil yang ditentukan skema.

## Alternatif

Satu skor latency menyembunyikan sumber data. Dump statistik mentah berisiko memuat identitas.

## Konsekuensi dan evaluasi

Perlu fixture data kosong dan uji field asing. Tinjau skema bila metrik baru ditambahkan.

## Cakupan

[F10 · Panel Bukti dan ekspor lokal](../features/F10.md) · [F11 · Benchmark dan kelayakan alpha](../features/F11.md) · [F13 · Profil Kerja dan Gerak](../features/F13.md)
