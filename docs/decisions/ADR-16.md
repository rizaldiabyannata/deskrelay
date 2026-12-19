# ADR-16 · Satu browser tersimpan

19 Desember 2026 · LD-504 · [F05](../features/F05.md). Memperbarui kode [ADR-10](ADR-10.md) dan mempertahankan pemulihan per tab [ADR-11](ADR-11.md).

## Keputusan

Kode sekali pakai terdiri dari enam angka acak termasuk nol di depan. Masa berlaku 90 detik, lima percobaan per menit per proses dan izin host setiap sesi tetap wajib. Kode lebih mudah ditebak sehingga pemilik harus menolak permintaan asing. QR hanya berisi alamat.

Pada host desktop, centang **Ingat perangkat ini** di Chrome dan pilih **Izinkan dan ingat HP** di laptop. Host menyimpan satu kunci publik di direktori data pengguna. Browser menyimpan pasangan kunci WebCrypto dengan kunci privat non-ekstraktabel di IndexedDB setelah konfirmasi host. Bukti perangkat mencakup tantangan baru dan kunci tab. Kunci tab tetap sementara dan terpisah untuk Parked.

Saat undangan dibuka, **Hubungkan tanpa kode** meminta persetujuan baru meski angka sudah kedaluwarsa. Hentikan siaran mempertahankan pasangan. Cabut akses untuk HP yang dikenali atau Lupakan HP di host menghapus kunci publik. Lupakan di browser ini hanya menghapus identitas lokal. Penggantian HP memerlukan kode dan persetujuan baru.

## Alternatif dan konsekuensi

Alamat IP dapat berpindah antarperangkat. Menyimpan kode bersama memperpanjang umur rahasia yang diketik. Identitas browser bergantung pada profil dan origin HTTPS. Perubahan IP host, penghapusan data situs atau keluar dari mode privat dapat memerlukan pairing ulang. Tetap verifikasi sertifikat host. Izin firewall Ubuntu terpisah.
