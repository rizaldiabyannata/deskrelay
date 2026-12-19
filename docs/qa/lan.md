# Uji pairing H3

Prototipe lab untuk konten sintetis. Uji otomatis berjalan dari Ubuntu dan tidak memerlukan login ke Sway. Uji perangkat terpisah memerlukan host dalam sesi Sway yang terkontrol.

## Jalankan uji otomatis

Gunakan prasyarat [media H2](../../README.md), OpenSSL, libnss3-tools, util-linux, iproute2, kompiler C, libwayland-dev dan libwayland-bin. qrencode bersifat opsional. Dari akar repo jalankan perintah berikut.

```sh
npm ci --prefix viewer
bash scripts/h3-build.sh
python3 -B -m unittest discover scripts/h3
bash scripts/h3-test.sh
```

Skrip membuat namespace jaringan dengan lo dan satu antarmuka dummy. Profil Chrome, trust NSS, kunci sementara, output Sway headless dan jurnal dibatasi ke direktori sementara. Jangan menonaktifkan isolasi bila kernel menolak user namespace. Tes menyeret jendela menggunakan protokol wlr-virtual-pointer-unstable-v1 dari wlr-protocols dengan pemberitahuan lisensi di XML.

## Trust pada dua perangkat uji

1. Pilih IPv4 privat pada antarmuka LAN host dan tetapkan alamat yang sama di sertifikat server lewat SAN bertipe IP. Pakai sertifikat berumur pendek untuk serverAuth yang diterbitkan CA lab. Simpan rantai PEM dan kunci privat di luar repo. Batasi kunci hanya untuk akun host. Jangan menyalin kunci privat ke viewer.
2. Dapatkan sertifikat publik CA melalui kanal tepercaya. Bandingkan sidik jari SHA-256 dari `openssl x509 -in ca.pem -noout -fingerprint -sha256` dengan nilai yang dibacakan langsung oleh operator CA. Verifikasi sertifikat server menggunakan `openssl verify -CAfile ca.pem -verify_ip "$IP" cert.pem`. Periksa juga masa berlaku.
3. Linux dengan akun uji khusus menggunakan basis NSS Chrome yang aktif, misalnya `$HOME/.local/share/pki/nssdb` atau `$HOME/.pki/nssdb`. Tutup Chrome. Tetapkan DB ke direktori NSS akun uji. Impor dengan `certutil -A -d "sql:$DB" -n DeskRelayLab -t 'C,,' -i ca.pem`. Windows menggunakan akun uji terpisah. Buka certmgr.msc dan impor CA terverifikasi ke Trusted Root Certification Authorities milik pengguna tersebut. Trust ini berlaku luas untuk akun uji. Hapus CA setelah pengujian lewat pengelola sertifikat Windows atau `certutil -D -d "sql:$DB" -n DeskRelayLab` di Linux.
4. Pada kedua OS, buka ulang Chrome dan cocokkan alamat, penerbit, SAN serta sidik jari sertifikat dengan host. Hentikan uji pada peringatan sertifikat. Verifikasi negatif memakai IP lain pada pemeriksaan sertifikat harus gagal. Jangan melewati peringatan atau mematikan validasi TLS.

## Uji dua perangkat

Dari terminal Sway khusus uji, pastikan tidak ada perubahan layout paralel, hotplug, aplikasi pribadi atau rekaman terminal. Siapkan IP, CERT dan KEY sesuai langkah trust. Jika memakai paket lokal mesin pengembangan, gunakan dua ekspor pertama.

```sh
export PATH="$PWD/target/h2/usr/bin:$PATH"
export GST_PLUGIN_PATH="$PWD/target/h2/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0"
target/debug/deskrelay-lan "$IP" "$CERT" "$KEY"
```

1. Cocokkan nama dan posisi output baru dengan inventaris. Host memakai TCP 8443 untuk HTTPS dan WSS serta port ICE dinamis untuk media langsung. Batasi jaringan uji ke kedua perangkat. Jangan membuka port ke internet.
2. Buka alamat HTTPS atau QR di viewer. Ketik `undang` pada host. Berikan kode hanya kepada penguji melalui kanal privat. Pada viewer masukkan kode. Periksa bahwa video masih kosong. Cocokkan alamat calon viewer di terminal, lalu ketik `izinkan NOMOR` dengan nomor permintaan aktual atau `tolak`.
3. Periksa indikator siaran, seret editor berisi teks sintetis, periksa keterbacaan Il1 dan O0, lalu masuk dan keluar fullscreen. Ketik `cabut` atau `stop`. Pastikan gambar hilang dan reload dengan kode lama gagal. Ulangi dengan undangan baru di OS kedua. Rekam hasil tanpa IP, kode atau isi layar.
4. Stop mempertahankan output. Jalankan [pemulihan H4](continuity.md) dari terminal lain. Perintah `keluar` hanya menutup host. Untuk menonaktifkannya ikuti [pemulihan Sway](sway.md). Bila restart menemukan jurnal ambigu di `$XDG_RUNTIME_DIR/deskrelay-output.json`, hentikan mutasi. Bandingkan inventaris, ID dan sesi compositor. Arsipkan jurnal lama hanya setelah memastikan sumber lama sudah tidak aktif dan semua jendela telah dipulihkan. Hindari menghapus output berdasarkan nama.
