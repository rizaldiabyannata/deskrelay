# ADR-18 · Kendali Bersama lewat event input, bukan video

19 Desember 2026 · Diterima · [F16](../features/F16.md) · LD-1601 · [spike](../qa/runs/2026-12-19-ld1601.md)

## Konteks

Pengguna ingin dua PC berbagi beban kerja, misalnya editor di PC utama dan preview di PC kedua, dengan Linux dan Windows. Streaming layar ala F02–F04 justru menambah beban encode di host.

## Usulan

Tambahkan mode Kendali Bersama yang mengirim event mouse, keyboard dan clipboard teks. Setiap PC menggambar layarnya sendiri. Mode ini tidak membuat layar virtual dan tidak memakai pipeline video. Pairing, persetujuan, firewall sesi dan aplikasi desktop memakai ulang F05, F15 dan ADR-15.

Opsi yang dibandingkan di LD-1601:

| Opsi | Kelebihan | Konsekuensi |
|---|---|---|
| Sidecar Deskflow | Matang di Windows dan Linux, TLS dan clipboard sudah ada | GPL-2.0, perlu membungkus konfigurasi dan proses eksternal |
| Crate Lan Mouse | Rust, libei dan DTLS | GPL-3.0-or-later memaksa DeskRelay menjadi GPL-3, belum ada clipboard, Windows masih sebagian, UDP tanpa ack |
| Adapter sendiri | Kendali penuh atas pairing dan UX | Biaya terbesar: libei/portal, SendInput, hook global dan keamanan harus ditulis dan diaudit |

## Keputusan

Pengguna memilih **adapter sendiri** dengan dependensi MIT/Apache: `reis` dan `ashpd` untuk libei dan portal RemoteDesktop/InputCapture di Linux, Win32 `SendInput` dan hook input di Windows, serta `arboard` untuk clipboard teks. Kode GPL tidak dibundel dan tidak di-link. F16 tetap P2 setelah v0.1 dan tidak menahan alpha.

Logika sesi (tepi layar, fokus, tombol tertahan, putus, hotkey darurat) dipisahkan dari adapter OS agar jam dan event dapat disimulasikan. Protokol dan transport memakai ulang pairing F05 dan firewall sesi ADR-15.

## Konsekuensi

- Host Windows tidak membutuhkan driver IDD untuk mode ini.
- Wayland tetap meminta izin portal. Windows tidak bisa mengendalikan jendela admin, UAC dan layar kunci.
- Penggabungan CPU, GPU atau RAM dan offload preview umum dinyatakan tidak layak (lihat riset di F16 §2).
- Biaya terbesar ada pada adapter Windows dan audit keamanan injeksi input. Uji fisik di Windows wajib sebelum GO.
- Lingkup v0.1 tidak berubah.
