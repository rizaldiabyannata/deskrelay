# Panduan kontribusi

Terima kasih sudah mau membantu DeskRelay. Dokumentasi dan diskusi memakai bahasa Indonesia, sedangkan nama API di kode tetap memakai istilah aslinya. Issue dan PR berbahasa Inggris tetap diterima.

*English speakers: issues and pull requests in English are welcome. Project docs are in Indonesian.*

## Sebelum mulai

1. Cari issue yang sudah ada, atau buka issue baru untuk perubahan besar sebelum menulis kode.
2. Baca [AGENTS.md](AGENTS.md), yang berisi aturan kerja untuk manusia maupun agen, lalu [peta dokumen](docs/README.md).
3. Pilih tiket di [backlog](docs/BACKLOG.md). Baca PRD fitur, ADR yang ditautkan, [kontrak arsitektur](docs/architecture.md) dan [pertanyaan terbuka](docs/open.md).

## Aturan keselamatan

Aturan ini tidak bisa ditawar. PR yang melanggarnya tidak akan digabung.

- Jangan pernah mencatat keystroke, token, kode pairing atau isi layar ke log, tes, maupun bukti QA. Pakai data sintetis.
- Jangan mengubah monitor fisik pengguna, mengirim sumber layar selain yang dipilih, atau membuka relay publik.
- Firewall hanya boleh dibuka selama sesi dan hanya untuk subnet LAN terpilih.
- Bila kepemilikan output tidak jelas, hentikan mutasi.
- Saat koneksi putus atau layar terkunci, semua tombol yang tertahan harus dilepas.
- Jangan menambahkan dependensi berlisensi GPL. DeskRelay berlisensi MIT.

## Menyiapkan lingkungan

Ikuti [Bangun dari sumber](README.md#bangun-dari-sumber). Untuk tes lab, tambahkan juga:
- Chrome (`/usr/bin/google-chrome` atau `CHROME_BIN`), Sway, foot dan grim.
- OpenSSL, libnss3-tools, util-linux dengan user namespace aktif, iproute2.
- libwayland-dev dan libwayland-bin.

## Pemeriksaan sebelum PR

CI menjalankan perintah yang sama. Jalankan yang relevan dengan area yang Anda ubah.

```sh
# Dokumen dan skrip
python3 scripts/check_docs.py
python3 -B -m unittest discover scripts/h3
python3 -B -m unittest discover scripts/f16
node --test fixtures/pattern.test.cjs

# Host Rust (akar repo)
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features

# Aplikasi desktop
cd desktop && npm ci && npm run build
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --bins

# Cek tipe Windows dari Linux (opsional, tidak menghasilkan build rilis)
bash scripts/desktop-windows-check.sh
```

Lab terisolasi menjalankan Sway headless dan Chrome di namespace jaringan sementara, tanpa menyentuh desktop Anda:

```sh
npm ci --prefix viewer
bash scripts/h3-build.sh
bash scripts/h3-test.sh                 # pairing dan siaran H3
H4=desktop bash scripts/h3-test.sh      # aplikasi desktop
```

Prosedur uji perangkat ada di [docs/qa](docs/qa/README.md).

## Dokumen dan bukti

- Gunakan ID permanen: `Fnn` untuk fitur, `LD-nnn` untuk tiket, `ADR-nn` untuk keputusan.
- Ubah status tiket di [BACKLOG.md](docs/BACKLOG.md) **dan** [backlog.csv](docs/backlog.csv) sekaligus.
- Hasil uji disimpan sebagai berkas baru di `docs/qa/runs/` dengan [format bukti](docs/templates/bukti.md).
  - Pisahkan Lulus, Gagal, Terblokir, Belum diukur dan Belum dijalankan.
  - Uji mock atau sintetis tidak boleh disimpulkan sebagai GO untuk perangkat fisik.
- Perubahan lintas modul membutuhkan ADR baru, berisi alternatif dan konsekuensinya.

## Gaya kode

- Rust edisi 2024 diformat dengan `rustfmt`, tanpa peringatan clippy. TypeScript dan React mengikuti gaya file sekitarnya.
- Pisahkan adapter OS dari logika sesi agar jam dan event bisa disimulasikan dalam tes.
- Tulis tes untuk jalur sukses dan jalur gagal.
- Buat perubahan sekecil mungkin dan fokus pada satu tiket.

## Commit dan pull request

- Tulis pesan commit dalam kalimat perintah yang menjelaskan alasannya, misalnya `Lepas tombol tertahan saat layar terkunci`.
- Setiap PR menyebut ID tiket, perintah yang dijalankan beserta hasilnya, dan uji perangkat yang belum dijalankan.
- Dengan mengirim kontribusi, Anda setuju kontribusi itu dilisensikan di bawah [MIT](LICENSE).

## Melaporkan celah keamanan

Jangan membuka issue publik untuk celah keamanan. Gunakan **Security → Report a vulnerability** di GitHub. Sertakan langkah reproduksi dengan data sintetis.
