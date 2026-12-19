# Panduan · Editing dengan preview di PC kedua

[F16](../features/F16.md) · [LD-1605](../BACKLOG.md#ld-1605) · Status: **draf, belum divalidasi di dua PC fisik.**

Kendali Bersama tidak menggabungkan CPU atau GPU dua PC, dan tidak memindahkan preview timeline editor. Pola yang didukung:
- **PC utama (A)** menjalankan editor dan menyimpan proxy atau hasil render ke folder bersama.
- **PC kedua (B)** memutar berkas itu dengan pemutarnya sendiri. Decode-nya memakai CPU dan GPU milik B.
- Satu keyboard dan mouse dipakai untuk keduanya lewat Kendali Bersama.

## 1. Pasangkan dua PC

1. Buka DeskRelay di kedua PC. Keduanya harus berada di LAN privat yang sama.
2. Di A, pilih posisi B (misalnya Kanan) lalu tekan **Tawarkan kode**. Setujui dialog firewall Ubuntu atau UAC Windows.
3. Di B, tekan **Cari PC**, pilih A, lalu masukkan enam angka. Setujui di kedua PC.
4. Di GNOME, setujui dua dialog izin: kendali jarak jauh, lalu tangkap input.
5. Gerakkan kursor melewati tepi yang dipilih. Untuk kembali, lewati tepi sebaliknya. Bila input terasa macet, tekan **Ctrl + Shift + Alt + Super/Win**.

## 2. Siapkan folder bersama

DeskRelay tidak menyinkronkan berkas. Pilih salah satu cara berikut.

### Syncthing (disarankan)

Berkas disalin ke disk B. Pemutaran tidak bergantung pada Wi-Fi selama berkas diputar.
1. Pasang Syncthing di kedua PC dari [syncthing.net](https://syncthing.net/downloads/). Di Ubuntu: `sudo apt install syncthing`, lalu `systemctl --user enable --now syncthing`.
2. Buka `http://127.0.0.1:8384` di kedua PC. Tambahkan perangkat lawan memakai Device ID.
3. Di A, bagikan folder `DeskRelay-preview` sebagai **Send Only**. Di B, terima sebagai **Receive Only**.
4. Di **Settings > Connections** pada kedua PC, matikan **Global Discovery** dan **Enable Relaying**. Lalu lalu lintas tetap di LAN.

Syncthing baru menyalin setelah berkas berhenti berubah, biasanya sekitar 10 detik. Render ke nama sementara lalu ganti nama, atau tunggu sampai ikon folder di B menunjukkan **Up to Date**.

### SMB

Berkas diputar langsung dari disk A lewat jaringan. Cara ini cocok untuk proxy berbitrate rendah lewat Ethernet.

**Menyiapkan share:**
- **A Windows:** Klik kanan folder, pilih **Properties > Sharing > Share**, lalu tambahkan akun pengguna B. Pastikan profil jaringan **Private**.
- **A Ubuntu:**
  1. Jalankan `sudo apt install samba nautilus-share`, lalu `sudo smbpasswd -a $USER`.
  2. Di Files, klik kanan folder, pilih **Local Network Share**, lalu aktifkan **Share this folder**.
  3. Bila firewalld aktif, buka layanan samba hanya untuk subnet LAN: `sudo firewall-cmd --add-rich-rule='rule family=ipv4 source address=192.168.1.0/24 service name=samba accept'`. Ganti subnet sesuai jaringan Anda. Aturan ini hilang saat reboot.

**Membuka share dari B:**
- **B Windows:** `\\<IP A>\<nama share>`.
- **B Ubuntu:** Files > **Other Locations**, lalu `smb://<IP A>/<nama share>`.

Jangan membuka SMB untuk profil Public atau lewat internet.

## 3. Buat proxy

Kdenlive, DaVinci Resolve dan Premiere punya fitur proxy dan render sendiri. Arahkan keluarannya ke `DeskRelay-preview`. Proxy juga bisa dibuat manual:

```sh
ffmpeg -i master.mov -vf scale=-2:720 -c:v libx264 -preset veryfast -crf 23 -c:a aac DeskRelay-preview/klip.mp4
```

H.264 720p atau 1080p bisa di-decode hardware di hampir semua GPU. Bitratenya cukup kecil untuk SMB lewat Wi-Fi.

## 4. Putar di B dengan mpv

Pasang mpv dari [mpv.io](https://mpv.io/installation/). Di Ubuntu: `sudo apt install mpv`.

```sh
mpv --hwdec=auto-safe --loop-file=inf --keep-open=yes --fs DeskRelay-preview/klip.mp4
```

Gerakkan kursor ke B untuk mengatur mpv:
- **Spasi:** jeda atau lanjut.
- **← / →:** lompat 5 detik.
- **, / .:** mundur atau maju satu frame.
- **q:** keluar.

Kembali ke A untuk mengedit. Setelah render baru, tutup mpv dengan `q` lalu jalankan perintah yang sama. mpv tidak memuat ulang berkas yang berubah secara otomatis.

## Batas

- Preview timeline langsung, yaitu frame yang sedang diedit sebelum dirender, tidak bisa tampil di B kecuali editornya punya fitur monitor jarak jauh.
- Audio tidak dialirkan oleh DeskRelay. Pakai speaker atau headset di PC yang memutar.
- Di Windows, mouse dan keyboard tidak bisa masuk ke jendela administrator, layar UAC atau layar kunci.
