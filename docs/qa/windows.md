# Checklist instalasi bersih Windows · Kendali Bersama

[LD-1604](../BACKLOG.md#ld-1604) · [AC-16.4](../features/F16.md) · [ADR-18](../decisions/ADR-18.md) · [ADR-19](../decisions/ADR-19.md)

Pakai mesin Windows 10 22H2 dan Windows 11 terbaru yang belum pernah memasang DeskRelay, atau VM dengan snapshot bersih. Dibutuhkan satu PC Ubuntu GNOME di LAN privat yang sama. Gunakan teks clipboard sintetis dan jendela tanpa data pribadi. Jangan rekam keystroke atau isi layar.

## Build

Di Windows dengan Rust MSVC, Node 22 dan WebView2:

```powershell
cd desktop
npm ci
npx tauri build
```

Installer berada di `desktop/target/release/bundle/nsis/`. Dari Linux, `bash scripts/desktop-windows-check.sh` hanya memeriksa tipe dan clippy. Hasilnya tidak boleh dirilis.

## Langkah

| # | Langkah | Ekspektasi |
|---|---|---|
| 1 | Catat `netsh advfirewall firewall show rule name=all \| findstr DeskRelay` | Kosong |
| 2 | Jalankan installer dan setujui UAC | Terpasang di Program Files untuk semua pengguna. Ada pintasan Start. |
| 3 | Buka DeskRelay | Panel menampilkan alasan monitor kedua tidak tersedia (butuh driver IDD). Panel monitor, sertifikat dan QR tidak tampil. Pemilih IPv4 privat dan Kendali Bersama tampil. Ikon tray ada. |
| 4 | Pilih tepi lalu **Tawarkan kode** | Satu dialog UAC. Setelah disetujui, kode enam angka tampil. `show rule` menampilkan `DeskRelay-<sesi>-tcp` dan `-udp` dengan profil Private dan remote IP subnet terpilih. |
| 5 | Tolak dialog UAC pada percobaan lain | Pesan "Izin admin Windows ditolak". Tidak ada aturan baru. |
| 6 | Dari Ubuntu, cari lalu masukkan kode, dan setujui di kedua PC | Kedua panel aktif. Aturan UDP hilang paling lambat 90 detik setelah kode dibuat. |
| 7 | Seret kursor Windows ke tepi pasangan | Kursor masuk di Ubuntu. Kursor Windows terparkir di tengah layar (batas yang diketahui). Ketik teks sintetis. Klik, scroll, Shift, Ctrl, AltGr, panah, Home/End, Numpad Enter dan Win sampai dengan benar. |
| 8 | Salin teks sintetis di Windows lalu menyeberang | Teks yang sama bisa ditempel di Ubuntu. Arah sebaliknya juga berlaku. |
| 9 | Dari Ubuntu, kendalikan Windows dan buka jendela admin (misalnya Task Manager) | Panel Windows menampilkan peringatan jendela administrator. Tidak ada crash. Input kembali normal ke jendela biasa. |
| 10 | Tahan Shift di Ubuntu, lalu tekan Win+L di Windows | Pasangan berakhir dengan pesan layar terkunci. Shift tidak tertahan di kedua PC. |
| 11 | Tekan Ctrl+Shift+Alt+Win saat mengendalikan PC lain | Input kembali ke PC lokal dan semua tombol dilepas. |
| 12 | Cabut kabel atau matikan Wi-Fi saat input di Windows | Dalam 3 detik input kembali dan tidak ada tombol tertahan. |
| 13 | Tutup pasangan, lalu ulangi langkah 1 | Kosong |
| 14 | Mulai pasangan lalu matikan proses DeskRelay lewat Task Manager | Skrip elevated menghapus kedua aturan. Langkah 1 kosong. |
| 15 | Copot lewat Settings > Apps | Folder Program Files dan pintasan hilang. Langkah 1 kosong, termasuk sisa aturan yang dibuat manual dengan nama `DeskRelay-test-tcp` sebelum pencopotan. |

Catat hasil per langkah dengan [lembar bukti](../templates/bukti.md). Ukur latensi p95 terpisah sesuai [LD-1601](../BACKLOG.md#ld-1601).
