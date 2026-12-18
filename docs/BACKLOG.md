# Backlog DeskRelay v0.1

Urutan mengikuti dependensi dan target tujuh hari. Hari adalah sasaran, bukan estimasi durasi. Tabel ini adalah sumber status. CSV adalah snapshot untuk impor. Rincian pengujian ada di tiap PRD.

**Mulai** dengan LD-101 dan LD-601 yang independen. NO-GO pada LD-302 menahan integrasi H2 dan seterusnya. Selesaikan perbaikan P0 sebelum P1. LD-1105 tetap bisa berjalan tanpa P1.

## H1 · Kelayakan Sway

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-101"></a>LD-101 | P0 | Susun probe lingkungan Sway | [F01](features/F01.md) | - | Blocked |
| <a id="ld-102"></a>LD-102 | P0 | Periksa jalur media dan LAN | [F01](features/F01.md) | LD-101 | Review |
| <a id="ld-201"></a>LD-201 | P0 | Buat output uji dan catat identitasnya | [F02](features/F02.md) | LD-101 | Blocked |
| <a id="ld-202"></a>LD-202 | P0 | Buktikan pengembalian jendela secara manual | [F02](features/F02.md) | LD-201 | Blocked |
| <a id="ld-601"></a>LD-601 | P0 | Buat pola uji dua layar | [F06](features/F06.md) | - | Done |
| <a id="ld-301"></a>LD-301 | P0 | Uji pemilihan sumber pada Sway | [F03](features/F03.md) | LD-201 LD-601 | Todo |
| <a id="ld-302"></a>LD-302 | P0 | Putuskan kelayakan host H1 | [F03](features/F03.md) | LD-301 LD-202 LD-102 | Todo |

[Bukti H1](qa/runs/2026-12-19-h1.md) · [Prosedur fisik](qa/sway.md)

- LD-101 terblokir karena sesi Sway tidak tersedia. Ulangi probe positif dan verifikasi backend pada host referensi.
- LD-102 siap ditinjau untuk matriks kegagalan. Tunggu LD-101 sebelum menutup dependensi.
- LD-201 menunggu LD-101 dan sesi Sway fisik untuk membuat output serta menyeret editor.
- LD-202 menunggu output LD-201. Uji pengembalian editor sebelum dan sesudah capture.
- LD-601 menyediakan [pola deterministik](../fixtures/README.md). Hasil ini tidak membuka gerbang H1.

## H2 · Media lokal

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-401"></a>LD-401 | P0 | Hubungkan capture ke encoder | [F04](features/F04.md) | LD-302 | Todo |
| <a id="ld-402"></a>LD-402 | P0 | Batasi antrean raw | [F04](features/F04.md) | LD-401 | Todo |
| <a id="ld-403"></a>LD-403 | P0 | Buktikan decode di browser lokal | [F04](features/F04.md) | LD-402 | Todo |
| <a id="ld-602"></a>LD-602 | P0 | Buat pemutar fullscreen lokal | [F06](features/F06.md) | LD-403 | Todo |

## H3 · Extend dan pairing

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-501"></a>LD-501 | P0 | Siapkan HTTPS dan signaling LAN | [F05](features/F05.md) | LD-403 | Todo |
| <a id="ld-901"></a>LD-901 | P0 | Definisikan catatan kepemilikan | [F09](features/F09.md) | LD-403 | Todo |
| <a id="ld-903"></a>LD-903 | P0 | Deteksi sisa saat startup | [F09](features/F09.md) | LD-901 | Todo |
| <a id="ld-203"></a>LD-203 | P0 | Jadikan pembuatan output idempoten | [F02](features/F02.md) | LD-903 | Todo |
| <a id="ld-502"></a>LD-502 | P0 | Terapkan undangan dan persetujuan | [F05](features/F05.md) | LD-501 LD-203 | Todo |
| <a id="ld-303"></a>LD-303 | P0 | Hentikan media saat sumber berubah | [F03](features/F03.md) | LD-203 LD-502 | Todo |
| <a id="ld-503"></a>LD-503 | P0 | Cabut sesi dan periksa kebocoran | [F05](features/F05.md) | LD-502 | Todo |
| <a id="ld-603"></a>LD-603 | P0 | Sinkronkan status host dan viewer | [F06](features/F06.md) | LD-602 LD-503 LD-303 | Todo |
| <a id="ld-604"></a>LD-604 | P0 | Validasi dua OS viewer | [F06](features/F06.md) | LD-603 | Todo |

## H4 · Kontinuitas sesi

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-701"></a>LD-701 | P0 | Implementasikan Parked dan timer | [F07](features/F07.md) | LD-603 | Todo |
| <a id="ld-702"></a>LD-702 | P0 | Uji reconnect Wi-Fi nyata | [F07](features/F07.md) | LD-701 | Todo |
| <a id="ld-703"></a>LD-703 | P0 | Tangani suspend dan alasan gangguan | [F07](features/F07.md) | LD-701 | Todo |
| <a id="ld-902"></a>LD-902 | P0 | Lepaskan resource pada setiap jalur keluar | [F09](features/F09.md) | LD-903 LD-603 | Todo |
| <a id="ld-801"></a>LD-801 | P0 | Satukan stop dan penghentian media | [F08](features/F08.md) | LD-701 LD-902 | Todo |
| <a id="ld-802"></a>LD-802 | P0 | Implementasikan deskrelay recover | [F08](features/F08.md) | LD-801 | Todo |
| <a id="ld-803"></a>LD-803 | P0 | Tangani pemulihan parsial | [F08](features/F08.md) | LD-802 | Todo |

## H5 · Kinerja dan bukti

| ID | Prioritas | Tugas | PRD | Prasyarat | Status |
|---|---|---|---|---|---|
| <a id="ld-404"></a>LD-404 | P0 | Uji penurunan bandwidth | [F04](features/F04.md) | LD-303 LD-902 | Todo |
| <a id="ld-1001"></a>LD-1001 | P0 | Kumpulkan metrik terpisah | [F10](features/F10.md) | LD-902 LD-603 | Todo |
| <a id="ld-1002"></a>LD-1002 | P0 | Tampilkan panel host dan viewer | [F10](features/F10.md) | LD-1001 | Todo |
| <a id="ld-1003"></a>LD-1003 | P0 | Batasi JSON lokal | [F10](features/F10.md) | LD-1001 | Todo |
| <a id="ld-1101"></a>LD-1101 | P0 | Jalankan baseline dan uji ketahanan | [F11](features/F11.md) | LD-604 LD-702 LD-703 LD-803 LD-404 LD-1002 LD-1003 | Todo |
| <a id="ld-1102"></a>LD-1102 | P0 | Ukur tampilan dan kualitas teks | [F11](features/F11.md) | LD-1101 | Todo |
| <a id="ld-1103"></a>LD-1103 | P0 | Uji topologi LAN lain | [F11](features/F11.md) | LD-1101 | Todo |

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
