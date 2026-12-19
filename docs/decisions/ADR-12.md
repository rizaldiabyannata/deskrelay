# ADR-12 · Kendali desktop lokal untuk host

19 Desember 2026 · H4.5 · [F15](../features/F15.md) · [ADR-10](ADR-10.md) · [ADR-11](ADR-11.md) · [ADR-06](ADR-06.md)

## Keputusan

Tauri 2 memuat React dan TypeScript terbundel. Hanya proses host Rust yang mengatur akses. Desktop membuka pasangan socket Unix anonim dan memberikan satu ujung sebagai stdin ke deskrelay-lan. Snapshot atas permintaan memuat status, nomor permintaan, alamat peer, sisa waktu dan kode selama undangan masih berlaku. QR berisi URL saja. Tombol izin dan tolak membawa nomor permintaan. CLI mempertahankan terminal. Penutupan kanal menghentikan host, sedangkan pemulihan eksplisit memakai deskrelay recover dan pemeriksaan jurnal H4.

## Alternatif dan konsekuensi

Meniru TTY mengharuskan parsing teks terminal dan berisiko merekam kode. API HTTP kontrol menambah permukaan jaringan. Kanal privat membutuhkan pemasangan biner pendamping dan adapter yang sesuai di direktori yang sama. Instalasi lokal memakai WebKitGTK dan AppIndicator. Tanpa watcher, tombol Keluar tetap tersedia. Menutup jendela langsung menghentikan host untuk menghindari siaran tersembunyi.

Penghitung appsrc memberi laju masukan dan drop per proses media. Sampel hilang setelah tiga detik atau saat generasi berganti. Panel lintas perangkat, pengukuran decode dan benchmark tetap di H5.
