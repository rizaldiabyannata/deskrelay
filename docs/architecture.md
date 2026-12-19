# Kontrak antarkomponen

Rancangan awal untuk [PRD induk](product/PRD-v0.1.md) §5–6. Nama event dan field di bawah merupakan usulan internal.

| Pemilik | Masukan dan keluaran | Saat gagal |
|---|---|---|
| DisplayBackend | Inventaris awal dan mode → identitas, posisi dan bukti kepemilikan | Rollback hanya perubahan milik operasi |
| CaptureBackend | Identitas valid → frame raw bernomor dengan waktu monoton | Hentikan sumber, beri tahu sesi |
| SessionManager | Izin host, identitas viewer, generasi, waktu → hak kirim | Tolak permintaan usang sebelum mengaktifkan transport |
| Media | Frame raw → antrean terbatas → encoder → webrtcbin | Lepaskan buffer dan pulihkan keyframe atau laporkan gangguan |
| Viewer | Media sah dan event sesi → video, status dan statistik | Tutup gambar lama, tampilkan status |
| Metrics | Penghitung host dan browser → panel dan ekspor | Hilangkan nilai tak tersedia dari JSON |

## Transisi yang diuji

| Awal | Peristiwa dan syarat | Akhir dan efek |
|---|---|---|
| Idle | Preflight dan create berhasil | Output Ready, tanpa media |
| Output Ready | Undangan sah dan izin host | Paired, buat transport |
| Paired | Sumber tervalidasi dan pengiriman dimulai | Streaming, viewer live setelah decode |
| Streaming | Transport hilang | Parked, mulai tenggat sekali dan tutup pipeline lama |
| Parked | Viewer dan generasi sah sebelum tenggat | Streaming pada output sama setelah koneksi siap |
| Parked | Tenggat habis | Stopped, sesi dicabut dan output tetap tersedia |
| Stopped | Host memilih pakai ulang | Output Ready, persetujuan baru |
| Streaming / Parked / Paired | Stop atau revoke | Stopped, batalkan retry dan hentikan pengiriman |
| Streaming | Handoff disetujui | Cabut A, konfirmasi transport tertutup, baru pasangkan B. Jika B gagal, kembali ke Output Ready tanpa menghidupkan A |
| Ada output | Recover | Hentikan media, pulihkan jendela, verifikasi, lalu Idle. Jika verifikasi gagal, tahan status pemulihan dan tampilkan panduan |

Pisahkan status transport, otorisasi dan keberadaan output. Callback generasi lama tidak boleh mengubah sesi baru. Baca [usulan urutan event](decisions/ADR-05.md). Penutupan browser yang tidak terkonfirmasi diperlakukan sebagai gangguan, tanpa menebak penyebab.

[Keputusan H4](decisions/ADR-11.md) menerapkan nomor generasi per koneksi, bukti kepemilikan kunci tab dan tenggat Parked. Perintah lokal `deskrelay recover` menunggu sesi berhenti dan mengambil alih kunci jurnal sebelum memindahkan jendela.

## Host desktop H4.5

[ADR-12](decisions/ADR-12.md) menghubungkan [F15](features/F15.md) ke Gate H3–H4. Tauri meneruskan aksi yang dikenal lewat kanal privat. Status Live host mengikuti transport, sedangkan viewer menunggu decode. Proses media mengirim sampel lokal lewat stdout internal ke transport. Pesan sampel dikonsumsi sebelum penerusan sinyal WSS. Cabut menghapus izin dan mempertahankan listener. Stop menutup listener. Pulihkan memverifikasi tujuan dan memindahkan jendela sebelum melepas output.

## Host GNOME H4.6

[ADR-13](decisions/ADR-13.md) menambahkan adapter proses lokal untuk sesi Mutter. Jalur GNOME hanya tersedia dari desktop. Kamera, monitor fisik dan sumber PipeWire bawaan tidak boleh menjadi pengganti. Pemulihan memeriksa inventaris monitor. Fokus jendela memerlukan verifikasi perangkat tersendiri.

## TLS desktop H4.7

[ADR-14](decisions/ADR-14.md) menempatkan pemilihan IP dan pembuatan sertifikat sementara di desktop. CLI tetap menerima pasangan PEM. Penerima memverifikasi identitas host sebelum pairing.

## Firewall desktop dan diagnostik H5

[ADR-15](decisions/ADR-15.md) mengikat aturan runtime firewalld ke proses listener. Akses video tetap memerlukan pairing dan izin. Pesan internal sample memuat fps masukan, drop raw, kedalaman maksimum teramati dan RSS proses media dalam KiB. Host menyembunyikan sampel berusia tiga detik. Viewer menghitung selisih penghitung WebRTC per aliran dan RTT pasangan ICE terpilih menurut [ADR-06](decisions/ADR-06.md).

[ADR-16](decisions/ADR-16.md) memisahkan identitas browser tersimpan dari kunci pemulihan tab. Keduanya tidak menggantikan izin host pada sesi baru.

[ADR-17](decisions/ADR-17.md) mengatur indikator performa host dan viewer. Keduanya memakai sampel lokal tanpa mengubah protokol atau ekspor.
