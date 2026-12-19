# ADR-11 · Izin sambung ulang dan pemulihan lokal

19 Desember 2026 · Keputusan lokal H4 untuk [F05](../features/F05.md), [F06](../features/F06.md), [F07](../features/F07.md), [F08](../features/F08.md) dan [F09](../features/F09.md). Melanjutkan [ADR-02](ADR-02.md), [ADR-05](ADR-05.md) dan [ADR-10](ADR-10.md).

## Keputusan

Izin berlaku untuk satu tab yang memegang kunci privat P-256 WebCrypto dalam memori. Host memeriksa tanda tangan tantangan baru pada setiap WSS. Hanya kunci sesi yang disetujui boleh kembali saat Parked. Setiap klaim atau sambung ulang mendapat nomor baru. Stop membatalkan undangan, hak sambung ulang dan pengiriman aktif. Reload dan tab baru memerlukan persetujuan baru.

Host memakai waktu sejak boot Linux yang mencakup suspend. Tenggat eksklusif 120 detik dimulai saat gangguan terdeteksi. Percobaan gagal tidak memperpanjang tenggat. Koneksi media yang berhasil mengakhiri Parked. Viewer menunggu bukti decode sebelum menampilkan Live. Tidak ada penyimpanan kode, kunci viewer atau frame ke jurnal.

Proses media memiliki encoder, pool dan transport. Keluarnya proses menutup pipa capture. Host mempertahankan output hingga pemulihan eksplisit. Tombol Zenity dan CLI meminta penghentian lewat socket Unix lokal 0600 lalu mengambil kunci jurnal. Adapter memeriksa identitas compositor, output awal dan tujuan, mencatat ID jendela, memindahkan dan memeriksa fokus satu per satu. Kegagalan menahan jurnal untuk pemeriksaan. Tidak ada kontrol pemulihan melalui LAN.

## Alternatif dan konsekuensi

Kode baru tiap gangguan mengganggu kerja. Cookie persisten memperluas masa akses. Kunci tab membatasi pemulihan ke halaman yang sama dan tidak membuktikan identitas perangkat keras. Mematikan output langsung menyulitkan verifikasi jendela. Pemindahan terpisah membutuhkan beberapa transaksi IPC dan compositor terkendali. Posisi di layar tujuan mengikuti Sway. Uji ulang di [prosedur H4](../qa/continuity.md).
