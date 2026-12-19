# ADR-15 · Firewall selama siaran desktop

19 Desember 2026 · [F15](../features/F15.md) · [F10](../features/F10.md) · [ADR-06](ADR-06.md)

## Keputusan

Setelah listener mengonfirmasi bind dan sebelum mengeluarkan kode, desktop meminta systemd menjalankan unit sementara saat firewalld aktif. Ubuntu dapat meminta autentikasi lewat polkit. Aplikasi dan skrip pengguna tetap berjalan sebagai pengguna biasa. Unit hanya menjalankan program sistem. Parameter berasal dari IPv4 privat yang dipilih, satu subnet RFC1918 yang cocok, zona terverifikasi, PID anak dan prioritas acak positif.

Unit memeriksa bahwa aturan yang sama belum ada, menambahkan aturan runtime dari subnet tersebut ke IP host pada TCP 8443, lalu memantau PID listener. ExecStop menghapus aturan itu saat proses berakhir termasuk setelah crash. Cabut akses dan masa tunggu sambung ulang masih membutuhkan listener. Izin ditolak atau subnet ambigu membatalkan mulai. Lab drtest tidak menyentuh bus firewall host.

## Alternatif dan batas

Port permanen berlaku di luar sesi. Timeout tetap dapat memutus sesi panjang. Cleanup oleh aplikasi saja bisa terlewat saat crash. Unit sementara tidak memasang layanan permanen atau aturan polkit. Tidak ada rentang UDP yang dibuka. UFW dan firewall lain tidak dikelola. Bila firewalld dimuat ulang, mulai ulang siaran. Jika penghapusan aturan gagal, periksa unit di jurnal sistem. Aturan yang sudah ada di luar DeskRelay tetap berlaku.

Panel diagnostik mengikuti ADR-06. Ekspor lokal dari kedua sisi berupa JSON yang dapat disalin, tanpa pengiriman otomatis. Tampilan HP diuji dengan viewport Chrome. Validasi lintas OS tetap diperlukan.
