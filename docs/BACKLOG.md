# Backlog DeskRelay v0.1

Urutan mengikuti dependensi dan target tujuh hari. Hari adalah sasaran, bukan estimasi durasi. Tabel ini adalah sumber status. CSV adalah snapshot untuk impor. Rincian pengujian ada di tiap PRD.

**Mulai** dengan LD-101 dan LD-601 yang independen. NO-GO pada LD-302 menahan integrasi H2 dan seterusnya. Selesaikan perbaikan P0 sebelum P1. LD-1105 tetap bisa berjalan tanpa P1.

## H1 · Kelayakan Sway

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-101"></a>LD-101 | P0 | Susun probe lingkungan Sway | [F01](features/F01.md) | - | Done |
| <a id="ld-102"></a>LD-102 | P0 | Periksa jalur media dan LAN | [F01](features/F01.md) | LD-101 | Done |
| <a id="ld-201"></a>LD-201 | P0 | Buat output uji dan catat identitasnya | [F02](features/F02.md) | LD-101 | Done |
| <a id="ld-202"></a>LD-202 | P0 | Buktikan pengembalian jendela secara manual | [F02](features/F02.md) | LD-201 | Done |
| <a id="ld-601"></a>LD-601 | P0 | Buat pola uji dua layar | [F06](features/F06.md) | - | Done |
| <a id="ld-301"></a>LD-301 | P0 | Uji pemilihan sumber pada Sway | [F03](features/F03.md) | LD-201 LD-601 | Done |
| <a id="ld-302"></a>LD-302 | P0 | Putuskan kelayakan host H1 | [F03](features/F03.md) | LD-301 LD-202 LD-102 | Done |

[Bukti H1](qa/runs/2026-12-19-h1.md) · [Uji headless Sway](qa/runs/2026-12-19-sway.md) · [Prosedur fisik](qa/sway.md)

- [Uji Sway fisik](qa/runs/2026-12-19-fisik.md) melengkapi LD-101, LD-102, LD-201, LD-202 dan LD-301. [Pola LD-601](../fixtures/README.md) tersedia terpisah.
- LD-302 mendapat GO teknis pada konfigurasi yang diuji. H2 lokal dilanjutkan atas arahan pengguna setelah kembali ke Ubuntu.

## H2 · Media lokal

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-401"></a>LD-401 | P0 | Hubungkan capture ke encoder | [F04](features/F04.md) | LD-302 | Done |
| <a id="ld-402"></a>LD-402 | P0 | Batasi antrean raw | [F04](features/F04.md) | LD-401 | Done |
| <a id="ld-403"></a>LD-403 | P0 | Buktikan decode di browser lokal | [F04](features/F04.md) | LD-402 | Done |
| <a id="ld-602"></a>LD-602 | P0 | Buat pemutar fullscreen lokal | [F06](features/F06.md) | LD-403 | Done |

[Bukti media lokal H2](qa/runs/2026-12-19-h2.md) · [ADR-09](decisions/ADR-09.md). Pemeriksaan visual dua perangkat masih terbuka.

## H3 · Extend dan pairing

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-501"></a>LD-501 | P0 | Siapkan HTTPS dan signaling LAN | [F05](features/F05.md) | LD-403 | Done |
| <a id="ld-901"></a>LD-901 | P0 | Definisikan catatan kepemilikan | [F09](features/F09.md) | LD-403 | Done |
| <a id="ld-903"></a>LD-903 | P0 | Deteksi sisa saat startup | [F09](features/F09.md) | LD-901 | Done |
| <a id="ld-203"></a>LD-203 | P0 | Jadikan pembuatan output idempoten | [F02](features/F02.md) | LD-903 | Done |
| <a id="ld-502"></a>LD-502 | P0 | Terapkan undangan dan persetujuan | [F05](features/F05.md) | LD-501 LD-203 | Done |
| <a id="ld-303"></a>LD-303 | P0 | Hentikan media saat sumber berubah | [F03](features/F03.md) | LD-203 LD-502 | Done |
| <a id="ld-503"></a>LD-503 | P0 | Cabut sesi dan periksa kebocoran | [F05](features/F05.md) | LD-502 | Done |
| <a id="ld-603"></a>LD-603 | P0 | Sinkronkan status host dan viewer | [F06](features/F06.md) | LD-602 LD-503 LD-303 | Done |
| <a id="ld-604"></a>LD-604 | P0 | Validasi dua OS viewer | [F06](features/F06.md) | LD-603 | Blocked |

[Bukti H3 dan matriks OS](qa/runs/2026-12-19-h3.md) · [Prosedur pairing](qa/lan.md) · [ADR-10](decisions/ADR-10.md)

- LD-604 terblokir karena tidak ada viewer Windows terhubung. Chrome Linux headless lulus pairing, drag, fullscreen dan stop. Ulangi di Windows dan Linux pada dua perangkat lab, lalu catat versi, codec dan keterbacaan teks.

## H4 · Kontinuitas sesi

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-701"></a>LD-701 | P0 | Implementasikan Parked dan timer | [F07](features/F07.md) | LD-603 | Done |
| <a id="ld-702"></a>LD-702 | P0 | Uji reconnect Wi-Fi nyata | [F07](features/F07.md) | LD-701 | Blocked |
| <a id="ld-703"></a>LD-703 | P0 | Tangani suspend dan alasan gangguan | [F07](features/F07.md) | LD-701 | Done |
| <a id="ld-902"></a>LD-902 | P0 | Lepaskan resource pada setiap jalur keluar | [F09](features/F09.md) | LD-903 LD-603 | Done |
| <a id="ld-801"></a>LD-801 | P0 | Satukan stop dan penghentian media | [F08](features/F08.md) | LD-701 LD-902 | Done |
| <a id="ld-802"></a>LD-802 | P0 | Implementasikan deskrelay recover | [F08](features/F08.md) | LD-801 | Blocked |
| <a id="ld-803"></a>LD-803 | P0 | Tangani pemulihan parsial | [F08](features/F08.md) | LD-802 | Done |

[Bukti H4](qa/runs/2026-12-19-h4.md) · [Prosedur H4](qa/continuity.md) · [ADR-11](decisions/ADR-11.md)

- LD-702 menunggu uji putus Wi-Fi nyata 15 detik pada perangkat kedua. Simulasi offline Chrome 15 detik pulih dalam 1,237 detik. Ulangi pada profil referensi dan ukur sejak LAN siap.
- LD-802 terblokir karena sesi Sway fisik tidak aktif. Tombol dan CLI lulus di Sway headless. Ulangi dari siaran aktif dan setelah timeout di Sway fisik, lalu verifikasi fokus editor dan inventaris. Bukti LD-803 mencakup AC simulasi tersendiri.

## H4.5 · Aplikasi desktop

| ID | Prioritas | Judul | Fitur | Dependensi | Status |
|---|---|---|---|---|---|
| <a id="ld-1501"></a>LD-1501 | P0 | Kendalikan host dari desktop | [F15](features/F15.md) | LD-801 LD-803 | Done |

[Bukti LD-1501](qa/runs/2026-12-19-h45.md) · Dashboard dan sesi lab lulus. Verifikasi perangkat H3–H4 tetap terpisah.

## H4.6 · Native GNOME Host

| ID | Prioritas | Judul | Fitur | Dependensi | Status |
|---|---|---|---|---|---|
| <a id="ld-1502"></a>LD-1502 | P0 | Jalankan host langsung di GNOME Wayland | [F15](features/F15.md) | LD-1501 | Done |

[Bukti LD-1502](qa/runs/2026-12-19-h46.md) · Lab GNOME lulus. Uji fisik tetap terbuka.

## H4.7 · Mulai otomatis

| ID | Prioritas | Judul | Fitur | Dependensi | Status |
|---|---|---|---|---|---|
| <a id="ld-1503"></a>LD-1503 | P0 | Mulai siaran tanpa memilih berkas TLS | [F15](features/F15.md) | LD-1502 | Done |

[Bukti LD-1503](qa/runs/2026-12-19-h47.md) · Host otomatis lulus. Chrome dapat meminta konfirmasi.

## H4.8 · Firewall sesi

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-1504"></a>LD-1504 | P0 | Kelola firewall selama siaran | [F15](features/F15.md) | LD-1503 | Done |

[Bukti LD-1504](qa/runs/2026-12-19-h48-h5.md) · firewalld pada Ubuntu.

## H4.9 · Perangkat tersimpan

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-504"></a>LD-504 | P0 | Ingat satu perangkat dan ringkas kode | [F05](features/F05.md) | LD-503 LD-1504 | Done |

[Bukti LD-504](qa/runs/2026-12-19-h49.md) · dua sesi dengan Chrome Linux.

## H5 · Kinerja dan bukti

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-404"></a>LD-404 | P0 | Uji penurunan bandwidth | [F04](features/F04.md) | LD-303 LD-902 | Done |
| <a id="ld-1001"></a>LD-1001 | P0 | Kumpulkan metrik terpisah | [F10](features/F10.md) | LD-902 LD-603 | Done |
| <a id="ld-1002"></a>LD-1002 | P0 | Tampilkan panel host dan viewer | [F10](features/F10.md) | LD-1001 LD-1501 | Done |
| <a id="ld-1003"></a>LD-1003 | P0 | Batasi JSON lokal | [F10](features/F10.md) | LD-1001 | Done |
| <a id="ld-1004"></a>LD-1004 | P0 | Tampilkan indikator performa opsional | [F10](features/F10.md) | LD-1002 | Done |
| <a id="ld-605"></a>LD-605 | P0 | Cegah kedipan saat jeda decode | [F06](features/F06.md) | LD-603 | Done |
| <a id="ld-1101"></a>LD-1101 | P0 | Jalankan baseline dan uji ketahanan | [F11](features/F11.md) | LD-604 LD-702 LD-703 LD-803 LD-404 LD-1002 LD-1003 | Todo |
| <a id="ld-1102"></a>LD-1102 | P0 | Ukur tampilan dan kualitas teks | [F11](features/F11.md) | LD-1101 | Todo |
| <a id="ld-1103"></a>LD-1103 | P0 | Uji topologi LAN lain | [F11](features/F11.md) | LD-1101 | Todo |

[Bukti LD-605](qa/runs/2026-12-19-recovery.md) · [Bukti LD-1004](qa/runs/2026-12-19-hud.md) · [Bukti LD-404 dan LD-1001–1003](qa/runs/2026-12-19-h48-h5.md). LD-1101 menunggu LD-604 dan LD-702. Sesi HP aktif tidak diuji putus jaringan secara paksa.

## H6 · Tinjauan P0 dan fitur pilihan

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-1104"></a>LD-1104 | P0 | Tinjau gerbang P0 | [F11](features/F11.md) | LD-1102 LD-1103 | Todo |
| <a id="ld-1201"></a>LD-1201 | P1 | Urutkan pencabutan dan aktivasi | [F12](features/F12.md) | LD-1104 | Todo |
| <a id="ld-1202"></a>LD-1202 | P1 | Uji balapan dan kegagalan B | [F12](features/F12.md) | LD-1201 | Todo |
| <a id="ld-1301"></a>LD-1301 | P1 opsional | Terapkan preset manual | [F13](features/F13.md) | LD-1104 | Todo |
| <a id="ld-1302"></a>LD-1302 | P1 opsional | Bandingkan kedua profil | [F13](features/F13.md) | LD-1301 | Todo |

## H7 · Alpha

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-1105"></a>LD-1105 | P0 | Validasi paket dan demo alpha | [F11](features/F11.md) | LD-1104 | Todo |

## Setelah v0.1 · Kendali Bersama

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-1601"></a>LD-1601 | P2 | Pilih backend input bersama | [F16](features/F16.md) | LD-1501 | Blocked |
| <a id="ld-1602"></a>LD-1602 | P2 | Pasangkan dua PC dan atur posisi layar | [F16](features/F16.md) | LD-1601 | Doing |
| <a id="ld-1603"></a>LD-1603 | P2 | Alihkan input dan clipboard secara aman | [F16](features/F16.md) | LD-1602 | Doing |
| <a id="ld-1604"></a>LD-1604 | P2 | Sediakan aplikasi desktop Windows | [F16](features/F16.md) | LD-1602 | Doing |
| <a id="ld-1605"></a>LD-1605 | P2 | Validasi alur editing dengan preview di PC kedua | [F16](features/F16.md) | LD-1603 LD-1604 | Doing |

[ADR-18](decisions/ADR-18.md) diterima: adapter sendiri berlisensi MIT. F16 tetap setelah v0.1 dan tidak menahan alpha.

**LD-1601 Blocked** · [Spike](qa/runs/2026-12-19-ld1601.md). Penyebab: belum ada PC kedua maupun mesin Windows, dan dialog izin portal membutuhkan klik pengguna di sesi fisik. Bukti: portal GNOME 50 menyediakan RemoteDesktop v2 dan InputCapture v1 setelah portal sisa sesi Sway dimulai ulang. Langkah pembuka: uji dialog portal sebelum dan sesudah reboot, latensi p95 dua PC, serta UIPI, layar kunci dan kursor tanpa mouse di Windows.

[Bukti awal LD-1602](qa/runs/2026-12-19-ld1602.md) · Dimulai atas permintaan pengguna sebelum LD-1601 Done. Logika pairing, tepi dan rencana firewall lulus secara sintetis. Port 8444 dan penemuan UDP diputuskan di [ADR-19](decisions/ADR-19.md). Penemuan UDP, kanal TLS dengan SPAKE2 dan panel desktop lulus secara sintetis. Uji dua PC, firewalld aktif dan Windows belum dijalankan.

[Bukti awal LD-1603](qa/runs/2026-12-19-ld1603.md) · Dimulai atas permintaan pengguna sebelum LD-1602 Done. Alur input, tombol tertahan, hotkey darurat dan clipboard lulus secara sintetis dengan adapter tiruan. Adapter GNOME sudah dibuat, tetapi uji fisiknya belum dijalankan. Adapter Windows dibuat di LD-1604. Latensi p95 belum diukur.

[Bukti awal LD-1604](qa/runs/2026-12-19-ld1604.md) · Dimulai atas permintaan pengguna sebelum LD-1602 Done. Adapter Windows (hook LL, `SendInput`, clipboard, layar kunci, peringatan UIPI), firewall `netsh` dengan satu UAC dan konfigurasi NSIS sudah dibuat. Kode lulus cek tipe dan clippy lintas target dari Linux. [Checklist instalasi bersih](qa/windows.md) belum dijalankan karena tidak ada mesin Windows.

[Bukti awal LD-1605](qa/runs/2026-12-19-ld1605.md) · Dimulai atas permintaan pengguna sebelum LD-1603 dan LD-1604 Done. Alat ukur CPU/GPU, prosedur dua arah dan [panduan pengguna](panduan/editing-dua-pc.md) untuk Syncthing, SMB dan mpv sudah dibuat. Alat lulus uji satu mesin. Uji dua PC fisik belum dijalankan.
