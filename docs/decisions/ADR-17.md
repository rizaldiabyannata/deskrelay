# ADR-17 · Indikator performa lokal

19 Desember 2026 · [F10](../features/F10.md) · LD-1004 · Melanjutkan [ADR-06](ADR-06.md).

## Keputusan

Host menampilkan FPS masukan, jumlah frame yang dibuang appsrc dan RSS proses video. Viewer menampilkan FPS decode rata-rata hingga lima sampel terbaru, RTT jaringan dan estimasi waktu di jitter buffer. Angka dibulatkan di indikator viewer. Panel Diagnostik mempertahankan presisi dan ekspor sebelumnya. Data kosong ditandai — atau pesan menunggu. Saat video dipulihkan, pesan menggantikan angka. Saat terputus, indikator viewer disembunyikan.

Sakelar host aktif secara bawaan. Di HP pengguna menyalakan indikator jika perlu agar area video tetap bebas saat pertama dibuka. Preferensi tersimpan per aplikasi atau origin jika penyimpanan tersedia. Mematikan indikator hanya menyembunyikan tampilan. Pemantauan koneksi dan diagnostik tetap berjalan.

## Alternatif dan konsekuensi

Satu skor atau warna kualitas membutuhkan ambang yang belum diuji pada perangkat nyata. Angka terpisah membantu membedakan sumber masalah tanpa mengklaim latensi fisik. Indikator berada di luar bilah kontrol agar tetap terbaca dalam layar penuh. Indikator tidak menangkap sentuhan.
