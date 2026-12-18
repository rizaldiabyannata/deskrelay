# ADR-08 · Pisahkan alat verifikasi H1

19 Desember 2026 · DeskRelay · Keputusan lokal untuk [F01](../features/F01.md), [F02](../features/F02.md) dan [F06](../features/F06.md), mengikuti ADR-01 dan ADR-02.

## Keputusan dan alternatif

Host membaca inventaris lewat swaymsg. Audit membandingkan JSON secara luring. Operator mengendalikan siklus output dalam sesi uji. Otomatisasi mutasi memerlukan bukti kepemilikan dan rollback yang baru diuji di LD-203. Renderer HTML terpisah menggunakan satu jam untuk kedua kanvas. Dua halaman dengan jam mandiri dapat bergeser dan mengganggu pengukuran.

## Konsekuensi

LD-101 dan LD-102 hanya memeriksa prasyarat. LD-201 dan LD-202 tetap memerlukan [pemeriksaan fisik](../qa/sway.md). LD-601 tidak memerlukan signaling atau viewer produksi. Evaluasi ulang saat LD-203 atau bila browser membatasi pembaruan panel. Alat dapat dilepas tanpa mengubah kontrak sesi. Lihat [hasil H1](../qa/runs/2026-12-19-h1.md).
