# ADR-05 · Generasi sesi dan urutan event

Usulan · 19 Desember 2026 · [Sumber](../product/PRD-v0.1.md)

## Konteks

Reconnect, stop dan handoff dapat datang bersamaan.

## Keputusan

Usulkan satu pemroses event per sesi. Tambahkan generasi setiap invalidasi. Tolak callback dengan generasi lama, termasuk timer. Gunakan jam monoton dan syarat waktu sekarang kurang dari tenggat untuk reconnect.

## Alternatif

Kunci terpisah per transport menyulitkan pembuktian urutan. Alternatif lain adalah kapabilitas sesi sekali rotasi.

## Konsekuensi dan evaluasi

Uji event terbalik, batas persis 120 detik dan resume setelah suspend. Pastikan waktu suspend diperhitungkan atau minta izin baru saat validitas tidak pasti. Putuskan setelah tes balapan.

## Cakupan

[F06 · Viewer browser dan status siaran](../features/F06.md) · [F07 · Monitor Tetap dan reconnect](../features/F07.md) · [F08 · Stop dan pengembalian jendela](../features/F08.md) · [F12 · Alih Penerima](../features/F12.md)
