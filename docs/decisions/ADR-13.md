# ADR-13 · Layar virtual GNOME untuk host desktop

19 Desember 2026 · H4.6 · [F15](../features/F15.md) · [ADR-12](ADR-12.md)

## Keputusan

Pilihan backend tetap selama proses berjalan. Jika jalur SWAYSOCK tidak menunjuk ke socket, desktop memeriksa inventaris GNOME melalui D-Bus. PID pemilik ScreenCast dan DisplayConfig harus cocok dengan compositor Wayland. Adapter membuka sesi Mutter khusus dengan RecordVirtual saat memulai siaran. PipeWire menegosiasikan 1280 × 720. Verifikasi ID dari sinyal sesi, PID klien, jenis sumber dan serial objek sebelum memakai target tersebut. Terima tepat satu monitor Meta tambahan tanpa tumpang tindih atau perubahan tata letak awal. Perubahan inventaris saat aktif menghentikan adapter. Jangan menerapkan konfigurasi monitor.

Koneksi lokal ke sumber mempertahankan layar meski belum ada penampil. Sesudah persetujuan, proses media membaca RGB lewat socket Unix privat. Gate, transport dan bukti sambung ulang mengikuti H3–H4. Stop mempertahankan sesi Mutter. Pulihkan menutup akses lalu sesi milik aplikasi dan memeriksa inventaris awal. Keluar atau putusnya kanal induk juga mengakhiri sesi. GNOME mengelola penempatan jendela.

## Alternatif dan konsekuensi

Pemilih layar biasa dapat membagikan desktop fisik. Sway terpisah tidak memperluas desktop GNOME yang aktif. API Mutter khusus versi dan membutuhkan PipeWire, plugin GStreamer serta binding Python. Jalur ini eksperimental sampai uji fisik membuktikan isolasi, drag dan fokus setelah pemulihan. Jurnal Sway dan CLI Sway tetap terpisah.
