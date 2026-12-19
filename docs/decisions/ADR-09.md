# ADR-09 · Uji media lokal H2

19 Desember 2026 · DeskRelay · Keputusan lokal untuk [F04](../features/F04.md) dan [F06](../features/F06.md), mengikuti [ADR-03](ADR-03.md).

## Konteks dan alternatif

Pairing belum tersedia. Membuka signaling LAN terlalu dini berisiko mengirim layar tanpa persetujuan. Sumber videotestsrc cukup untuk tes encoder tetapi melewatkan capture compositor.

## Keputusan

Jalankan Sway headless sementara dengan satu output sintetis. Periksa identitasnya sebelum setiap capture grim. Host Rust memakai pool RGB 3–6 buffer, antrean appsrc dua frame dengan pelepasan tertua, x264enc dan webrtcbin. Jalankan host serta Chrome dalam namespace jaringan yang hanya memiliki loopback. Rute bawaan ke lo memungkinkan ICE Chrome menemukan jalur lokal. Tukarkan SDP lewat proses induk tanpa server atau penyimpanan. Viewer meminta keyframe setelah satu detik tanpa kemajuan decode.

## Konsekuensi dan evaluasi

Pemanggilan grim dan swaymsg berulang serta salinan RGB membatasi laju. Ukur biaya tiap tahap sebelum mengoptimalkan. Ambang macet sementara perlu diuji lagi pada LD-603. Kapasitas pool perlu dievaluasi bersama RSS pada LD-1101. Untuk membatalkan, jalankan host tanpa fitur h2. LD-501 dan LD-502 harus menyediakan trust serta persetujuan sebelum melanjutkan ke LAN. Lihat [bukti H2](../qa/runs/2026-12-19-h2.md).
