# Rencana verifikasi

Lihat [hasil awal H1](runs/2026-12-19-h1.md) dan [prosedur Sway](sway.md). Salin [lembar bukti](../templates/bukti.md) per run. Bedakan Lulus, Gagal, Terblokir dan Belum diukur.

[Prosedur pairing H3](lan.md) · [Hasil H3 dan matriks OS](runs/2026-12-19-h3.md)

[Prosedur H4](continuity.md) · [Hasil H4](runs/2026-12-19-h4.md)

[Bukti dan pengujian desktop H4.5](runs/2026-12-19-h45.md)

[Host GNOME H4.6](runs/2026-12-19-h46.md)

[Mulai otomatis H4.7](runs/2026-12-19-h47.md)

[Checklist Windows F16](windows.md) · [Bukti LD-1604](runs/2026-12-19-ld1604.md)

[Bukti LD-1605](runs/2026-12-19-ld1605.md)

## H1 · Keputusan awal

Gunakan sesi Sway fisik dengan jendela uji tanpa data pribadi. Catat output, posisi, mode dan workspace awal. Buat satu output, seret editor, periksa pola B di frame lokal dan pastikan pola A tidak muncul. Kembalikan editor ke workspace fisik, nonaktifkan hanya output uji dan bandingkan dengan inventaris awal. Jika salah satu langkah gagal, catat NO-GO dan ulangi pada backend yang sesuai. Jangan lanjutkan streaming layar nyata.

## Matriks penerimaan §8

| Uji | Tiket bukti | Syarat |
|---|---|---|
| AT-01 Extend | LD-302, LD-303 | Dua output dan sumber salah tidak pernah terkirim |
| AT-02 Dua OS | LD-604 | Pairing, video, fullscreen Windows dan Linux |
| AT-03 Kontinuitas | LD-701–703, LD-802–803 | Putus 15 detik, pulih ≤5 detik setelah LAN siap, timeout default 120 detik dan recover |
| AT-04 Privasi | LD-501–503, LD-1201–1202 bila aktif | Tidak ada preview, replay, akses lama atau pengiriman ganda |
| AT-05 Antrean | LD-402, LD-404 | Kapasitas terjaga dan frame segar kembali |
| AT-06 Pengukuran | LD-1001–1003, LD-1101–1103 | Metrik terpisah, profil jelas dan ekspor bersih |
| AT-07 Cleanup | LD-901–903, LD-801–803, LD-1101 | Sepuluh reconnect lalu stop dan recover tanpa sisa |

## Protokol benchmark

1. Catat OS, compositor, GPU, encoder, codec, bitrate, refresh kedua panel, browser, skala dan ukuran font. Mulai 1280×720 target 60 fps, host Ethernet ke router dan viewer Wi-Fi 5 GHz satu ruangan. Buat run terpisah untuk topologi lain.
2. Jalankan 30 menit, ambil sampel berkala, lalu 10 reconnect. Rekam median dan p95 fps decode, drop, antrean maksimum, RSS serta memori GPU terpisah bila ada. Periksa kenaikan berkelanjutan pada 15 menit terakhir. Bandingkan inventaris sebelum dan setelah stop lengkap.
3. Untuk reconnect, catat jaringan siap saat konektivitas LAN ke host terverifikasi kembali, lalu catat frame baru pertama pada jam viewer yang sama. Laporkan selisih tiap siklus dan kegagalan.
4. Gunakan renderer pola bersama di kedua output. Rekam kedua panel dalam satu bidang kamera 120 atau 240 fps. Untuk ≥60 transisi, hitung selisih indeks frame viewer dikurangi fisik, dikalikan 1000/fps kamera. Laporkan p50 dan p95, resolusi waktu 8,33 atau 4,17 ms serta bias refresh. Target tambahan p50 ≤50 ms dan p95 ≤80 ms. Tanpa kamera, tandai belum diukur. Jangan pakai RTT sebagai pengganti.
5. Bandingkan teks dan scroll dengan konten sintetis. Ulangi pada kedua perangkat Wi-Fi, guest terisolasi dan bandwidth terbatas. Catat apakah penyebab gangguan teridentifikasi.

## Pemulihan dan rilis

Jika recover tidak terverifikasi, periksa daftar output serta workspace Sway, fokuskan workspace editor lewat pemilih workspace, lalu pindahkan workspace ke output fisik melalui konfigurasi Sway setempat. Pastikan editor bisa difokuskan. Hindari menonaktifkan display yang ambigu. Validasi langkah spesifik pada mesin H1 sebelum menerbitkan panduan pengguna.

LD-1104 menilai bukti AT-01 hingga AT-07 tanpa mensyaratkan P1. Catat target performa yang terlewat dan sumbatan. Jangan klaim angka yang belum terbukti. Saat keamanan LAN belum lolos, batasi sebagai prototipe lab. Untuk H7, verifikasi instalasi bersih, daftar komponen dan lisensi, matriks host/viewer, keterbatasan serta demo drag → gangguan → reconnect → recover. Tambahkan alih hanya setelah kedua tiket F12 lulus. Jangan menerbitkan paket dari pekerjaan dokumentasi ini.

[Firewall sesi, panel diagnostik dan uji bandwidth H5](runs/2026-12-19-h48-h5.md)
