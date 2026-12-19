# ADR-14 · TLS otomatis pada desktop

19 Desember 2026 · [F15](../features/F15.md) · [ADR-10](ADR-10.md) · [ADR-11](ADR-11.md)

Desktop memilih IP privat dari rute keluar bila tersedia. Pengguna dapat memilih IP lain jika VPN atau beberapa jaringan aktif. Permintaan rute dilakukan di kernel tanpa mengirim paket.

Tanpa pasangan PEM, OpenSSL membuat sertifikat server lokal untuk IP terpilih, berlaku satu hari, dengan kunci baru tiap siaran. Direktori acak privat berada di XDG_RUNTIME_DIR. Desktop menghapus berkas setelah host memuatnya dan merespons atau saat gagal secara normal. Penghentian paksa sebelum respons dapat meninggalkan berkas sampai direktori runtime dibersihkan.

HTTPS dan WSS tetap melindungi halaman, kode dan persetujuan. HTTP biasa tidak menjamin keaslian aplikasi viewer dan tidak menyediakan konteks aman untuk Web Crypto di IP LAN. DeskRelay tidak memasang CA, mengubah kebijakan Chrome atau membuka relay publik. Browser dapat menolak sertifikat lokal. Cocokkan sidik jari SHA-256 di kedua perangkat sebelum memasukkan kode. Jika tidak dapat diverifikasi, hentikan koneksi. Mode PEM tetap tersedia untuk jaringan yang telah memiliki sertifikat tepercaya.
