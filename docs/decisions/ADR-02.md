# ADR-02 · Output dimiliki sesi kerja

Acuan PRD · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

Transport dapat hilang saat editor masih di output.

## Keputusan

Pisahkan identitas output dari viewer dan pipeline. Parkir default 120 detik. Saat timeout akhiri hak viewer dan pertahankan pilihan host.

## Alternatif

Menghapus output saat disconnect berisiko memindahkan jendela. Menyimpan hak tanpa batas memperpanjang akses.

## Konsekuensi dan evaluasi

Perlu inventaris kepemilikan, rekonsiliasi crash dan recover terverifikasi. Tinjau bila ID berubah saat resume.

## Cakupan

[F02 · Output virtual dan extend](../features/F02.md) · [F07 · Monitor Tetap dan reconnect](../features/F07.md) · [F08 · Stop dan pengembalian jendela](../features/F08.md) · [F09 · Siklus hidup resource dan crash](../features/F09.md) · [F12 · Alih Penerima](../features/F12.md)
