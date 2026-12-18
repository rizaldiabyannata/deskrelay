# ADR-01 · Host Linux Sway dan Rust

Acuan PRD · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

Extend bergantung pada kemampuan compositor.

## Keputusan

Batasi alpha ke konfigurasi Sway yang lulus H1. Pisahkan DisplayBackend dan CaptureBackend dari pengelola sesi Rust.

## Alternatif

Mirror gagal memenuhi skenario drag. Adapter lintas OS serentak memperbesar matriks uji.

## Konsekuensi dan evaluasi

Catat backend dan versi per mesin. Tinjau lagi ketika Windows IDD atau jalur macOS yang dapat didistribusikan punya bukti.

## Cakupan

[F01 · Preflight host](../features/F01.md) · [F02 · Output virtual dan extend](../features/F02.md) · [F03 · Capture terisolasi](../features/F03.md)
