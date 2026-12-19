<p align="center">
  <img src="docs/assets/logo.svg" width="128" height="128" alt="Logo DeskRelay">
</p>

<h1 align="center">DeskRelay</h1>

<p align="center">
  Jadikan HP, tablet atau laptop sebagai monitor kedua lewat Wi-Fi rumah, cukup dengan browser.<br>
  <em>Use a phone, tablet or laptop as a second monitor over your LAN, from a browser.</em>
</p>

<p align="center">
  <a href="https://github.com/rizaldiabyannata/deskrelay/actions/workflows/ci.yml"><img src="https://github.com/rizaldiabyannata/deskrelay/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/status-0.1%20alpha-orange" alt="Status 0.1 alpha">
  <a href="LICENSE"><img src="https://img.shields.io/badge/lisensi-MIT-blue" alt="Lisensi MIT"></a>
</p>

> **0.1 alpha.** DeskRelay masih dalam tahap uji dan dibuat untuk lab serta pemakaian pribadi di LAN tepercaya. Beberapa jalur belum diuji di perangkat fisik. Lihat [batas yang diketahui](#batas-yang-diketahui) sebelum memakainya.

## Fitur

- **Monitor kedua lewat browser.** Host Linux membuat layar virtual, lalu mengalirkannya lewat WebRTC ke Chrome atau Chromium di perangkat lain. Penerima tidak perlu memasang aplikasi.
- **Pairing aman.**
  - Kode enam angka berlaku 90 detik.
  - Host harus menyetujui setiap perangkat.
  - Sertifikat sesi dibuat otomatis.
  - Firewall dibuka hanya selama siaran dan hanya untuk subnet LAN.
- **Tahan putus.** Tab yang sama tersambung ulang selama 120 detik. Ada tombol **Pulihkan jendela** untuk mengembalikan jendela ke monitor fisik.
- **Aplikasi desktop.** Panel Tauri dengan tray, QR, diagnostik dan indikator performa.
- **Kendali Bersama (pratinjau).** Satu keyboard, mouse dan clipboard teks untuk dua PC, Linux GNOME ↔ Windows. Tiap PC merender layarnya sendiri. Lihat [F16](docs/features/F16.md).

## Dukungan platform

| Peran | Platform | Status |
|---|---|---|
| Host monitor kedua | Ubuntu dengan Sway | Diuji di lab |
| Host monitor kedua | Ubuntu dengan GNOME Wayland (Mutter, PipeWire) | Eksperimental |
| Penerima | Chrome/Chromium desktop dan Android | Diuji di lab, uji HP fisik masih terbatas |
| Kendali Bersama | Ubuntu GNOME 46+ | Belum diuji di dua PC fisik |
| Kendali Bersama | Windows 10/11 | Dibangun di CI, belum diuji di perangkat |

Monitor kedua di Windows belum tersedia karena membutuhkan driver layar virtual (IDD).

## Pasang

Unduh berkas dari halaman [Releases](https://github.com/rizaldiabyannata/deskrelay/releases) dan cocokkan dengan `SHA256SUMS`.

### Linux (x86_64)

Pasang dependensi runtime. Contoh untuk Ubuntu 24.04 ke atas:

```sh
sudo apt install libwebkit2gtk-4.1-0 libayatana-appindicator3-1 \
  gstreamer1.0-plugins-{base,good,bad,ugly} gstreamer1.0-nice gstreamer1.0-pipewire \
  python3-dbus python3-gi gir1.2-gstreamer-1.0 pipewire-bin openssl qrencode zenity libglib2.0-bin
# Hanya untuk mode Sway:
sudo apt install sway grim
```

Lalu ekstrak dan pasang ke direktori pengguna. Tidak perlu root.

```sh
tar xzf deskrelay-*-linux-x86_64.tar.gz
bash deskrelay-*-linux-x86_64/install.sh
```

Buka **DeskRelay** dari menu aplikasi. Untuk mencopot, hapus `~/.local/share/deskrelay` dan `~/.local/share/applications/id.deskrelay.host.desktop`.

### Windows 10/11

Jalankan `DeskRelay_*_x64-setup.exe`. Installer belum ditandatangani, jadi SmartScreen akan memperingatkan. Versi Windows hanya berisi Kendali Bersama. Saat aplikasi dicopot, aturan firewall `DeskRelay-*` yang tersisa ikut dihapus.

## Cara pakai

### HP sebagai monitor kedua

1. Hubungkan host dan perangkat kedua ke jaringan lokal yang sama.
2. Di DeskRelay, pilih **Mulai siaran**. Setujui izin firewall Ubuntu bila diminta.
3. Buka alamat atau QR yang tampil di Chrome perangkat kedua.
   - Bila Chrome memperingatkan soal sertifikat, cocokkan SHA-256 dengan **Cek sertifikat** di host.
   - Bila nilainya berbeda, hentikan koneksi.
4. Masukkan enam angka dalam 90 detik.
   - Centang **Ingat perangkat ini** untuk HP pribadi.
   - Cocokkan alamat perangkat di host, lalu pilih **Izinkan**.
5. Pindahkan hanya jendela yang ingin dibagikan ke layar virtual.
   - Di HP, pilih **Layar penuh** dan posisikan mendatar.
   - **Hentikan siaran** menutup akses.
   - **Pulihkan jendela** mengembalikan jendela ke monitor fisik.

Di GNOME, layar virtual berukuran 1280 × 720 dan GNOME sendiri yang mengatur penempatan jendela. Panduan lengkap: [pairing dan trust](docs/qa/lan.md), [kontinuitas](docs/qa/continuity.md), [GNOME](docs/qa/runs/2026-12-19-h46.md).

### Kendali Bersama dua PC

1. Di PC pertama, pilih posisi PC lain, lalu pilih **Tawarkan kode**.
2. Di PC kedua, pilih **Cari PC** lalu masukkan kodenya.
3. Setujui di kedua PC.

Kursor pindah di tepi yang dipilih. **Ctrl + Shift + Alt + Super/Win** selalu mengembalikan input ke PC lokal. Lihat [panduan editing dua PC](docs/panduan/editing-dua-pc.md).

## <a id="batas-yang-diketahui"></a>Batas yang diketahui

- Hanya untuk LAN privat. Tidak ada relay internet.
- GNOME masih eksperimental. Fokus jendela dan pemakaian dua perangkat fisik belum diverifikasi.
- Kendali Bersama belum diuji dengan dua PC fisik maupun Windows. Latensi p95 belum diukur.
- Firewall otomatis hanya mendukung firewalld di Linux dan Windows Firewall.
- Penghitung frame dibuang membutuhkan GStreamer 1.28 atau lebih baru. Di versi lebih lama, siaran tetap berjalan dan nilainya tampil sebagai —.

Status tiap fitur ada di [backlog](docs/BACKLOG.md) dan [pertanyaan terbuka](docs/open.md).

## <a id="bangun-dari-sumber"></a>Bangun dari sumber

Butuh Rust stable (edisi 2024), Node.js 22.12+ dan header pengembangan berikut. Contoh untuk Ubuntu:

```sh
sudo apt install build-essential pkg-config libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
  libgstreamer-plugins-bad1.0-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
bash scripts/desktop-install.sh      # build debug lalu pasang ke ~/.local/share/deskrelay
bash scripts/package-linux.sh        # tarball rilis di target/package/
```

Untuk Windows, jalankan `npm ci && npm run build && npx tauri build` di folder `desktop`. Tes, lab terisolasi dan aturan kontribusi ada di [CONTRIBUTING.md](CONTRIBUTING.md).

## Struktur repo

| Lokasi | Isi |
|---|---|
| [host](host/AGENTS.md) | Inti Rust: output virtual, capture, media GStreamer, pairing LAN, sesi dan modul Kendali Bersama |
| `desktop` | Aplikasi Tauri (React) untuk Linux dan Windows |
| [viewer](viewer/AGENTS.md) | Halaman penerima browser dan tes Playwright |
| [fixtures](fixtures/README.md) | Pola sintetis dua layar |
| `scripts` | Build, lab terisolasi, firewall sementara dan pemasang |
| [docs](docs/README.md) | PRD, keputusan (ADR), backlog dan bukti QA |

## Lisensi

[MIT](LICENSE) © 2026 Rizaldi Abyannata.
