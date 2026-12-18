# ADR-03 · Capture spesifik dan media bounded

Acuan PRD · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

Kebocoran monitor fisik dan antrean usang merusak pengalaman.

## Keputusan

Ikat capture ke output terverifikasi. Prototipe memakai GStreamer Rust dan webrtcbin. Batasi antrean raw dan utamakan frame terbaru. Coba H.264 lalu VP8.

## Alternatif

Transport buatan sendiri menambah pekerjaan. Drop encoded acak dapat memutus dependensi frame.

## Konsekuensi dan evaluasi

Hentikan media saat sumber hilang. Catat codec per uji. Evaluasi DMA-BUF hanya sesudah profil salinan dan dukungan rantai buffer diperiksa.

## Cakupan

[F03 · Capture terisolasi](../features/F03.md) · [F04 · Pipeline video responsif](../features/F04.md) · [F09 · Siklus hidup resource dan crash](../features/F09.md) · [F13 · Profil Kerja dan Gerak](../features/F13.md)
