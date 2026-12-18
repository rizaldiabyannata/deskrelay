# ADR-07 · Distribusi alpha

Acuan PRD · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

Hak distribusi komponen pihak ketiga perlu diperiksa.

## Keputusan

Ikuti pilihan Apache-2.0 untuk kode sendiri dan catat dependensi sistem alpha. Tinjau binding, plugin serta codec sebelum bundling.

## Alternatif

Bundling langsung menyederhanakan instalasi tetapi memerlukan pemeriksaan distribusi per komponen.

## Konsekuensi dan evaluasi

Catat versi, asal, lisensi dan keputusan bundling pada LD-1105. Paket dokumentasi ini tidak memberikan izin redistribusi pihak ketiga.

## Cakupan

[F11 · Benchmark dan kelayakan alpha](../features/F11.md)
