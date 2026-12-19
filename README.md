# DeskRelay · Rencana implementasi v0.1

Monitor kedua untuk host Rust di Linux Sway atau GNOME Wayland eksperimental dan penerima Chrome/Chromium desktop melalui LAN. Tahap H1 menyediakan CLI pemeriksaan dan pola sintetis. H2 mengalirkan pola sintetis ke Chrome lokal. H3 menyediakan pairing dan siaran LAN untuk lab dengan persetujuan host.

## Jalankan dari akar repo

Gunakan Rust edisi 2024 dan Node.js 22 untuk tes pola.

```sh
cargo test --locked
node --test fixtures/pattern.test.cjs
cargo run -- probe
cargo run -- media 0
```

Probe memerlukan Sway dan swaymsg. Pemeriksaan media memakai gst-inspect-1.0 serta port loopback sementara. Keduanya memakai GNU timeout. Lihat [prosedur audit](docs/qa/sway.md), [pola dua layar](fixtures/README.md) dan [hasil H1](docs/qa/runs/2026-12-19-h1.md).

## Jalankan H2 di Ubuntu

Gunakan terminal desktop biasa. Sesi Sway tambahan tidak perlu dibuka. Siapkan Chrome dengan H.264 (jalur bawaan /usr/bin/google-chrome, dapat diubah melalui CHROME_BIN), Python 3, npm, iproute2, util-linux dengan user namespace aktif, sway, foot, grim dan pkg-config. Gunakan GStreamer 1.28 atau lebih baru untuk penghitung drop. Paket Ubuntu yang diperlukan mencakup libgstreamer1.0-dev, libgstreamer-plugins-base1.0-dev, libgstreamer-plugins-bad1.0-dev, liborc-0.4-dev, gstreamer1.0-plugins-{base,good,bad,ugly} dan gstreamer1.0-nice.

```sh
bash scripts/h2-build.sh --check
npm ci --prefix viewer
npm test --prefix viewer
npm start --prefix viewer
```

Perintah terakhir membuka viewer interaktif. Tutup jendela untuk berhenti. Setiap sesi memakai Sway headless sementara, tanpa akses ke output desktop utama. Skrip juga mengenali dependensi lokal yang diekstrak di target/h2/usr pada mesin uji. Setelah membersihkan target, gunakan paket pengembangan sistem dan bangun ulang. Lihat [bukti dan batas H2](docs/qa/runs/2026-12-19-h2.md).

## Uji H3 dari Ubuntu

Gunakan [panduan trust dan uji H3](docs/qa/lan.md) untuk prasyarat tambahan dan pengujian dua perangkat. Setelah dependensi viewer tersedia, jalankan tes otomatis terisolasi berikut.

```sh
bash scripts/h3-build.sh
python3 -B -m unittest discover scripts/h3
bash scripts/h3-test.sh
```

Lihat [hasil H3](docs/qa/runs/2026-12-19-h3.md). Windows dan keterbacaan teks dua perangkat masih perlu diverifikasi.

## Mulai di sini

1. Baca [aturan agen](AGENTS.md) dan [peta PRD](docs/README.md).
2. Buka [backlog](docs/BACKLOG.md). Lanjutkan ke [uji Sway](docs/qa/README.md) sebelum integrasi.
3. Jalankan `python3 scripts/check_docs.py` dari akar repo. Untuk papan tugas eksternal, impor [CSV](docs/backlog.csv) dengan ID sebagai kunci unik dan dependensi dipisahkan spasi.

## Struktur kerja

| Lokasi | Tanggung jawab |
|---|---|
| [host](host/AGENTS.md) | Adapter display dan capture, sesi Rust, media, signaling, metrik dan CLI |
| [viewer](viewer/AGENTS.md) | Pairing, pemutar browser, status dan panel |
| [fixtures](fixtures/AGENTS.md) | Sumber sintetis, jam dan gangguan deterministik |
| [bench](bench/AGENTS.md) | Skenario, pengukuran dan laporan per konfigurasi |
| [docs](docs/README.md) | Sumber produk, PRD fitur, keputusan, risiko dan QA |
| [templates](docs/templates/README.md) | Format PRD, keputusan, bukti dan serah terima |

Jika digabungkan ke repo lama, bandingkan petunjuk agen yang sudah ada sebelum menggabungkan isinya. Pertahankan riwayat keputusan.

## H4 · Kontinuitas sesi

Tab yang disetujui dapat tersambung ulang selama 120 detik. Ketik `stop` di host untuk mencabut izin sambil mempertahankan output. Dari terminal lain dalam sesi Sway yang sama, jalankan `target/debug/deskrelay recover` atau tambahkan `--button` untuk dialog Zenity. Lihat [prosedur H4](docs/qa/continuity.md) dan [hasil uji](docs/qa/runs/2026-12-19-h4.md).

## H4.5 · Aplikasi desktop Linux

Siapkan dependensi H2–H3, Node.js 22.12+, Rust, WebKitGTK 4.1 dan GTK 3 beserta header, libayatana-appindicator3, gdbus, qrencode, Zenity dan OpenSSL. Jalankan sekali dari akar repo.

```sh
bash scripts/desktop-install.sh
```

Pemasang lokal membangun profil pengembangan dan menyalin aplikasi ke direktori data pengguna. Buka **DeskRelay** di menu aplikasi dalam sesi Sway atau GNOME Wayland.

1. Hubungkan host dan HP atau laptop kedua ke jaringan lokal yang sama. Gunakan konten sintetis di lab. DeskRelay memilih IP privat dan membuat sertifikat otomatis. Buka **Jaringan dan sertifikat** hanya untuk mengganti jaringan atau memakai [PEM tepercaya](docs/qa/lan.md).
2. Pilih **Mulai siaran**. Buka alamat yang tampil di Chrome perangkat kedua. Jika Chrome memperingatkan tentang sertifikat, cocokkan SHA-256 sertifikat dengan nilai di **Cek sertifikat** pada host. Jika berbeda atau tidak dapat diperiksa, hentikan koneksi. Masukkan enam angka dalam 90 detik. Untuk HP pribadi, centang **Ingat perangkat ini** sebelum memilih **Hubungkan**. Cocokkan alamat perangkat di laptop lalu pilih **Izinkan dan ingat HP**. Untuk sekali pakai pilih **Izinkan**.
3. Jika koneksi terputus, pertahankan tab yang sama dan pulihkan jaringan dalam 120 detik. Pilih **Hentikan siaran** untuk menutup listener dan menyimpan pasangan. Pada siaran berikutnya, buka alamat yang sama di profil Chrome yang sama, pilih **Hubungkan tanpa kode** lalu **Izinkan** di laptop. **Cabut akses** melupakan HP yang dikenali. Untuk menghapus pasangan saat menunggu, pilih **Lupakan HP**. Hanya satu HP dapat disimpan. Lihat [ADR-16](docs/decisions/ADR-16.md).
4. Di Sway, **Pulihkan jendela** mengembalikan jendela ke monitor awal dan melepas output terverifikasi. Di Sway, menutup aplikasi mempertahankan output agar jendela dapat dipulihkan saat dibuka lagi. Tray tersedia jika ada StatusNotifierWatcher saat peluncuran.

Lihat [bukti dan batas uji desktop](docs/qa/runs/2026-12-19-h45.md).

## H4.6 · GNOME Wayland eksperimental

[Bukti dan batas pengujian GNOME](docs/qa/runs/2026-12-19-h46.md)

Buka **DeskRelay** langsung dari menu GNOME. Periksa label **GNOME · Eksperimental** lalu ikuti langkah LAN di atas. Gunakan GNOME Shell dengan Mutter RecordVirtual, PipeWire, WirePlumber, pw-dump, python3-dbus, python3-gi, gir1.2-gstreamer-1.0 dan gstreamer1.0-pipewire. Versi lab memakai GNOME Shell 50.1. Pengujian lab juga memerlukan GTK 3 untuk pola sintetis.

Saat memilih **Mulai siaran**, GNOME membuat layar virtual 1280 × 720. Pindahkan hanya jendela yang ingin dibagikan ke sana. **Hentikan siaran** mempertahankan layar. **Pulihkan jendela** atau **Keluar** melepas layar. GNOME mengatur penempatan jendela. Jika monitor berubah saat aktif, periksa tata letak sebelum memulai lagi. Fokus jendela dan koneksi dua perangkat belum diverifikasi di GNOME fisik.

## H4.8 dan H5 · HP sebagai layar kedua

Saat **Mulai siaran**, DeskRelay desktop meminta izin Ubuntu bila perlu. Pada sistem dengan systemd dan firewalld aktif, hanya TCP 8443 dari subnet LAN ke IP terpilih yang ditambahkan sementara. **Hentikan siaran** atau **Keluar** menutup listener dan memicu penghapusan aturan. **Cabut akses** tetap menyediakan listener untuk undangan berikutnya. Jika jaringan berubah atau firewalld dimuat ulang, hentikan lalu mulai lagi. Firewall lain belum dikelola otomatis.

Di HP, pilih **Layar penuh** dan posisikan mendatar. Ketuk video untuk mengembalikan tombol. Ketuk **Performa** untuk menampilkan atau menyembunyikan indikator di kiri atas. FPS video mengukur kelancaran decode, RTT jaringan mengukur waktu pulang-pergi dan buffer video mengukur waktu tunggu sebelum decode. Tanda — berarti data belum tersedia. Di laptop, gunakan **Pengaturan video → Performa host** untuk menampilkan FPS masuk, frame dibuang dan RAM video. Pilihan kedua layar disimpan terpisah. Buka **Diagnostik** untuk melihat fps decode, RTT, dan estimasi buffer. **Diagnostik host** menunjukkan data antrean dan memori proses video. Salin JSON lokal bila perlu. Lihat [bukti pengujian](docs/qa/runs/2026-12-19-h48-h5.md).
