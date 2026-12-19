# Uji kontinuitas H4

## Lab terisolasi di Ubuntu

Siapkan [dependensi H3](lan.md) dan Zenity. Jalankan dari akar repo. Mode tombol memakai posisi tombol Zenity pada tema dan skala lab. Jangan menjalankan pointer uji pada desktop pengguna.

```sh
bash scripts/h3-build.sh
python3 -B -m unittest discover scripts/h3
bash scripts/h3-test.sh
H4=resources bash scripts/h3-test.sh
DESKRELAY_TEST_FAIL=encoder H4=encoder bash scripts/h3-test.sh
H4=active bash scripts/h3-test.sh
GSK_RENDERER=cairo H4=button bash scripts/h3-test.sh
H4=tab bash scripts/h3-test.sh
H4=timeout bash scripts/h3-test.sh
GSK_RENDERER=cairo H4=timeout-button bash scripts/h3-test.sh
```

Uji standar menonaktifkan jaringan konteks Chrome selama 15 detik. Ukur sampai status Live setelah decode pertama. Mode resources menguji build debug dengan injeksi kegagalan per tahap. Mode timeout menunggu 120 detik dan meminta izin baru pada output yang sama. Mode timeout-button langsung memulihkan setelah tenggat.

## Perangkat fisik

1. Ikuti [pairing dua perangkat](lan.md) dengan konten sintetis dan profil referensi. Catat versi, mode, skala, ID output dan posisi editor tanpa menyimpan isi layar atau judul jendela.
2. Putuskan Wi-Fi **viewer uji** selama 15 detik. Pastikan gambar lama hilang. Pertahankan tab yang disetujui. Catat saat LAN siap dan frame baru pertama. Target selisih ≤5 detik dengan ID, mode dan posisi tetap.
3. Ulangi dengan suspend viewer melewati 120 detik. Pastikan akses lama ditolak. Untuk pakai ulang, ketik `undang` lalu setujui nomor baru. Pastikan tidak ada output tambahan.
4. Saat siaran aktif dan setelah timeout, jalankan masing-masing dari terminal lain pada sesi Sway yang sama. Gunakan `target/debug/deskrelay recover` untuk CLI atau `target/debug/deskrelay recover --button` lalu klik **Pulihkan jendela**. Verifikasi viewer berhenti, editor bisa difokuskan pada layar fisik, output DeskRelay nonaktif dan inventaris fisik tetap. Host LAN berhenti setelah permintaan pemulihan.

## Jika pemulihan belum terverifikasi

Pertahankan jurnal. Periksa `swaymsg -t get_outputs` dan `swaymsg -t get_tree` secara lokal. Bila identitas meragukan, hentikan perubahan. Setelah memastikan ID editor dan nama layar tujuan, ganti ID serta TUJUAN berikut.

```sh
swaymsg '[con_id=ID] move container to output TUJUAN'
swaymsg '[con_id=ID] focus'
```

Periksa lokasi serta fokus. Ulangi CLI jika bukti kepemilikan lengkap. Jika jendela telah ditutup atau compositor berganti, lakukan [rekonsiliasi manual](sway.md). Jangan menghapus output berdasarkan nama atau menyimpan hasil get_tree di log.
