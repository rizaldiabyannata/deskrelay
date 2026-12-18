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
