# ADR-19 · Penemuan PC lewat UDP selama pairing

19 Desember 2026 · Diterima · [F16](../features/F16.md) · LD-1602 · Memperluas [ADR-15](ADR-15.md) dan [ADR-18](ADR-18.md)

## Konteks

AC-16.2 mewajibkan pairing tanpa mengetik IP atau berkas. PC yang mengetik kode (B) harus menemukan PC pemilik kode (A) di LAN. ADR-15 hanya membuka TCP untuk siaran dan tidak membuka UDP. Firewall stateful tidak mencocokkan balasan unicast dengan permintaan broadcast, misalnya conntrack Linux tanpa helper. Jadi kedua sisi butuh aturan masuk.

## Keputusan

- **Port:** Kendali Bersama memakai **8444** untuk semuanya: TCP 8444 untuk kanal sesi TLS dan UDP 8444 untuk penemuan. Port 8443 tetap milik siaran F15.
- **Waktu buka:** UDP hanya terbuka selama jendela pairing, paling lama 90 detik. Di A jendela ini adalah masa berlaku kode. Di B jendela ini adalah layar "Cari PC". Socket berhenti menjawab saat pasangan terbentuk, kode kedaluwarsa atau layar ditutup. Di Linux, aturan dihapus oleh unit sementara ADR-15 setelah `timeout 90` atau saat proses berakhir, mana yang lebih dulu. Di Windows, aturan `DeskRelay-<sesi>-udp` dihapus aplikasi dengan `netsh`.
- **Cakupan:** sumber hanya satu subnet RFC1918 dari antarmuka terpilih, dengan prefix 8–30 (`peer::lan`). Di Windows aturan hanya untuk profil Private. Jika jaringan berprofil Public, UI menjelaskan cara mengubahnya dan tidak membuka port.
- **Alur:** B mengirim broadcast subnet `{"v":"deskrelay-peer/1","q":<nonce 16 byte>}` dari UDP 8444. A hanya membalas bila kodenya aktif. Balasannya unicast ke B: `{"v","q","name","port":8444}`. Nama berasal dari hostname, maksimal 32 karakter yang dapat dicetak.
- **Batas paket:** maksimal 512 byte. A membalas paling banyak 10 paket per detik. Paket dari luar subnet, versi asing atau JSON rusak diabaikan tanpa log isi.
- **Kepercayaan:** hasil penemuan hanya petunjuk alamat. Autentikasi terjadi di TCP 8444. Kode 6 angka dipakai sebagai kata sandi SPAKE2 (crate `spake2`, MIT/Apache-2.0, RustCrypto) yang diikat ke TLS exporter. Kode tidak pernah dikirim di UDP maupun sebagai teks di TLS. Pasangan aktif tetap membutuhkan persetujuan di kedua PC (`peer::Link`).

## Alternatif

| Opsi | Alasan ditolak |
|---|---|
| mDNS/DNS-SD (5353) | Bentrok kepemilikan port dengan avahi dan stack mDNS Windows. Parser DNS lebih besar. Aturan multicast tetap dibutuhkan di dua OS |
| Beacon terus-menerus dari A | Mengumumkan keberadaan di luar jendela pairing, dan B tetap butuh port masuk |
| Kirim kode lewat UDP atau TLS polos | Penyerang di LAN dapat memalsukan balasan lalu meneruskan kode ke A dalam 90 detik. Dengan SPAKE2, pemalsu hanya mendapat satu tebakan online |
| Ketik IP atau pindai QR | Melanggar AC-16.2. Tetap disimpan sebagai jalur cadangan diagnostik, bukan alur utama |

## Konsekuensi

- Diimplementasikan di `host/src/peer/discovery.rs`, `peer::windows_rule(.., Proto::Udp)` dan `scripts/h3/lan_firewall.py` dengan argumen `udp`.
- Di Linux, aturan UDP bisa bertahan sampai 90 detik setelah pasangan terbentuk, walaupun socket sudah tidak menjawab. Hal ini diterima agar penutupan tidak membutuhkan izin polkit kedua.
- Hostname terlihat oleh perangkat di subnet yang sama selama jendela pairing.
- Wi-Fi tamu atau AP dengan isolasi klien memblokir broadcast. UI harus menyebut penyebab ini, bukan sekadar "tidak ditemukan".
- Kanal diimplementasikan di `host/src/peer/channel.rs` di balik fitur Cargo `peer`. Kanal memakai TLS 1.3 rustls dengan provider ring, sertifikat sementara per proses dari `rcgen` (MIT/Apache-2.0, tanpa openssl CLI), `spake2` 0.4.0 stabil (bukan 0.5.0-pre.0) dan HMAC-SHA256 ring untuk konfirmasi. Frame JSON dibatasi 4096 byte. Setiap koneksi menghabiskan satu percobaan kuota.
- Provider ring belum memakai pertukaran kunci pasca-kuantum. aws-lc-rs ditunda karena butuh toolchain C/cmake di Windows.
- Uji dua PC dan Windows belum dijalankan. Keputusan ini tidak berarti GO.
