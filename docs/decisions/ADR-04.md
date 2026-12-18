# ADR-04 · Persetujuan lokal per viewer

Acuan PRD · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

LAN bersama memungkinkan permintaan dari perangkat asing.

## Keputusan

Batasi signaling HTTPS ke antarmuka terpilih, gunakan undangan sekali pakai, pembatasan percobaan, izin host, sesi revocable dan WebRTC terenkripsi tanpa STUN/TURN publik.

## Alternatif

Akses otomatis lewat QR menghilangkan pemeriksaan host. Relay publik keluar dari lingkup.

## Konsekuensi dan evaluasi

Siapkan trust viewer dan uji penolakan. Masa undangan dan kuota perlu ditetapkan sebelum LD-502 lulus. Jangan samakan TTL undangan dengan timer park.

## Cakupan

[F05 · Pairing dan otorisasi LAN](../features/F05.md) · [F06 · Viewer browser dan status siaran](../features/F06.md) · [F12 · Alih Penerima](../features/F12.md)
