# Cara kerja agen DeskRelay

Berlaku untuk seluruh repo. Baca juga AGENTS.md terdekat di setiap direktori yang disentuh. Gunakan bahasa Indonesia untuk dokumentasi dan istilah API asli pada kode.

## Sebelum mengubah berkas

1. Periksa perubahan lokal dan pertahankan pekerjaan pengguna. Mulai dari ID yang ditugaskan di [backlog](docs/BACKLOG.md). Jika tugas bebas, pilih tiket P0 pertama dengan seluruh prasyarat Done dan gerbang lulus. LD-101 dan LD-601 dapat dimulai terpisah.
2. Baca satu PRD terkait, ADR yang ditautkan, [kontrak](docs/architecture.md) dan [isu terbuka](docs/open.md). PRD induk menentukan batas produk. Jika ada konflik, catat keputusan yang dibutuhkan dan lanjutkan bagian independen. ADR usulan tidak mengubah lingkup.
3. Ubah Todo menjadi Doing. Untuk Blocked, catat penyebab, bukti dan langkah pembuka di bawah tabel hari terkait. Review berarti implementasi siap ditinjau. Done membutuhkan bukti semua AC tiket. Pisahkan status pekerjaan dari hasil eksperimen. NO-GO boleh menyelesaikan laporan spike tetapi tetap menahan integrasi.

## Pelaksanaan

- Batasi perubahan pada tiket aktif. Rancang tes sukses dan kegagalan dahulu. Pisahkan adapter OS dari logika sesi agar jam dan event dapat disimulasikan.
- Jangan ubah monitor fisik, kirim sumber alternatif, buka relay publik, atau simpan token dan konten layar di log. Bila kepemilikan output tidak jelas, hentikan mutasi.
- Jika membutuhkan perangkat yang tidak tersedia, jalankan uji sintetis yang relevan lalu tandai uji perangkat belum dijalankan. Jangan menyimpulkan GO dari mock.
- H1 wajib membuktikan extend, isolasi dan pemulihan fisik. H6 hanya membuka P1 setelah LD-1104 lulus. Dahulukan F12. Kegagalan F12 tidak menghalangi alpha P0 bila fitur dinonaktifkan.
- Untuk perubahan lintas modul, catat alternatif dan konsekuensi di ADR baru. Perbarui indeks, PRD dan dependensi terkait. Simpan PRD induk v0.1 sebagai arsip.

## Sebelum serah terima

Jalankan tes area yang tersedia, periksa diff dan jalankan `python3 scripts/check_docs.py`. Setelah perubahan status atau isi tiket, selaraskan CSV dengan tabel dan PRD. Rekam hasil di [format bukti](docs/templates/bukti.md) dengan data sintetis. Laporkan ID, berkas, perintah, hasil, batas verifikasi dan langkah berikutnya. Publikasi eksternal terpisah dari persiapan rilis.

## Contoh tugas pertama

> Kerjakan LD-101. Baca F01 dan ADR-01. Buat probe baca-saja serta tes sesi non-Sway. Laporkan versi dan hal yang masih perlu diuji di mesin fisik. Jangan membuat output pada tiket ini.
