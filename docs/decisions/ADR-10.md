# ADR-10 · Satu viewer dan satu output Sway terverifikasi

19 Desember 2026 · DeskRelay · Keputusan lokal H3 untuk [F02](../features/F02.md), [F03](../features/F03.md), [F05](../features/F05.md), [F06](../features/F06.md) dan [F09](../features/F09.md). Melanjutkan [ADR-02](ADR-02.md), [ADR-04](ADR-04.md) dan [ADR-09](ADR-09.md).

## Konteks dan alternatif

Nama HEADLESS-N dapat digunakan ulang. Restart tanpa bukti kepemilikan bisa membuat duplikat atau menonaktifkan output asing. Signaling lokal lewat proses induk pada H2 tidak menjangkau perangkat kedua. URL yang membawa kode berisiko tersimpan di riwayat browser.

## Keputusan

Host Rust mengunci satu jurnal per direktori runtime. Adapter Python memakai Sway IPC dan grim, memeriksa bahwa socket Wayland dan IPC milik proses yang sama serta mencatat inventaris awal, identitas socket, nama, ID dan status konfigurasi. Verifikasi sebelum dan sesudah capture mendahului penyerahan RGB. Hanya output baru yang terverifikasi boleh dinonaktifkan saat rollback. Bukti tidak lengkap menghentikan operasi.

Pilih satu IPv4 privat. HTTPS dan WSS memakai rustls pada TCP 8443. QR hanya berisi alamat. Host menampilkan kode acak 128 bit di terminal selama proses undangan. Masa berlaku 90 detik, batas lima percobaan global per jendela 60 detik, batas menunggu persetujuan 60 detik. Penukaran atomik menghabiskan kode. Host memeriksa alamat calon viewer dan menyetujui nomor permintaan aktif. Satu kanal WSS memegang hak satu sesi. Persetujuan memulai proses media Rust. Pencabutan menghentikan proses sebelum melepas slot. Tidak ada cookie sesi atau jalur masuk ulang otomatis.

## Konsekuensi dan evaluasi

Batas global sederhana dapat menghalangi viewer sah saat kuota habis. Evaluasi setelah uji dua perangkat. [ADR-11](ADR-11.md) memperbarui aturan H3 untuk sambung ulang dari tab yang sama. Output siap tetap tersedia setelah stop. Jurnal di runtime hanya berlaku selama sesi OS. Inventaris Sway dan grim tidak membentuk transaksi atomik. Gunakan compositor uji terkendali tanpa pengelola output lain. Profilkan biaya pemeriksaan berulang sebelum mengganti adapter.

Untuk kembali ke H2, cabut sesi, kembalikan jendela, periksa output dan tutup host LAN. Lihat [prosedur](../qa/lan.md) serta [bukti H3](../qa/runs/2026-12-19-h3.md).
