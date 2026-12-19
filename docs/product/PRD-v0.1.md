# DeskRelay

**PRD v0.1 · Draf implementasi · Target 7 hari · Open source · Host Rust**

> [!CALLOUT] 💡
>
> **Pembeda DeskRelay: monitor kedua melekat pada sesi kerja, bukan pada koneksi Wi-Fi atau PC penerimanya.** Saat Wi-Fi putus singkat, jendela tidak berhamburan ke layar utama. Saat laptop penerima diganti, layar kerja yang sama bisa dilanjutkan di browser perangkat berikutnya. DeskRelay juga menunjukkan apa yang terukur di jalur video, bukan sekadar memberi label “low latency”.

# 1. Masalah, pengguna, dan hasil yang dituju

Pengguna pertama adalah orang yang sudah punya PC atau laptop lama dan ingin memakainya sebagai monitor kedua di jaringan lokal. Mereka ingin menyeret editor, dokumen, atau panel referensi ke layar tambahan, bukan menyalin tampilan utama. Monitor tambahan ini harus tetap berguna ketika Wi-Fi goyah dan tidak memerlukan instalasi driver di PC penerima.

**Skenario utama:** Rizaldi membuka DeskRelay di laptop Linux, memasangkan browser Windows lewat LAN, lalu memindahkan editor ke layar kedua. Ketika browser terputus sebentar, editor tetap di output virtual. Browser menyambung lagi ke output yang sama. Dalam demo pembeda, host mengalihkan sesi itu ke browser ketiga tanpa memindahkan editor ke monitor utama dan tanpa meninggalkan stream aktif di browser lama.

**Definisi sukses:** sistem operasi host mengenali output independen; browser menampilkan isi output itu; aplikasi bisa diseret ke sana; isi monitor utama tidak ikut terlihat. Rust dipakai untuk host, bukan dijadikan klaim bahwa streaming otomatis lebih cepat. Performa dan penggunaan memori dibuktikan melalui pengukuran.

# 2. Riset pembanding dan klaim yang boleh dibuat

Pembandingan ini berdasarkan fitur yang ditulis oleh proyek atau vendor. Belum ada pengujian langsung terhadap produk pembanding, dan “tidak ditemukan di dokumentasi yang diperiksa” tidak berarti fitur tersebut tidak ada.

- [**spacedesk**](https://manual.spacedesk.net/) mendokumentasikan mode extend, koneksi LAN, dan pengaturan kualitas. Extend nirkabel bukan hal baru. Diferensiasi yang diuji DeskRelay: satu monitor virtual beridentitas tetap dengan aturan reconnect dan alih penerima yang eksplisit, diterapkan pada host Linux yang didukung.

- [**Deskreen**](https://github.com/Deskreen-PC/Deskreen) sudah mengirim tampilan host ke browser. Panduannya membedakan mirror dari extend: untuk extend, host harus sudah menyediakan display tambahan melalui solusi virtual atau adaptor yang sesuai. Di DeskRelay, adapter host membuat dan mengelola output virtual sebagai bagian dari alur pairing pada konfigurasi yang didukung. Browser receiver juga bukan pembeda sendiri.

- [**Weylus**](https://github.com/H-M-H/Weylus) adalah pembanding open source yang dekat karena juga punya ekosistem Rust, browser receiver, dan penggunaan layar kedua pada konfigurasi yang mendukung. Keunggulan yang ingin dibuktikan DeskRelay bukan “pakai Rust”, melainkan perilaku layar saat gangguan koneksi, perpindahan penerima, dan benchmark yang dapat diulang.

- [**Sunshine**](https://docs.lizardbyte.dev/projects/sunshine/latest/) dan [**Moonlight**](https://github.com/moonlight-stream/moonlight-docs/wiki/Frequently-Asked-Questions) adalah tolok ukur pengalaman streaming responsif dan diagnostik. Statistik streaming bukan hal baru. DeskRelay menerapkannya pada alur monitor tambahan via browser, dengan waktu hasil pengukuran fisik dipisah dari statistik WebRTC.

**Posisi produk:** monitor kedua open source tanpa dongle pada host yang diuji, browser untuk menerima, dan output virtual yang dipertahankan saat koneksi berganti. Klaim keunikan harus spesifik pada gabungan perilaku tersebut; jangan memakai “pertama”, “zero latency”, atau “lebih cepat dari spacedesk” tanpa data pembanding.

# 3. Fitur yang diunggulkan

## P0 · Monitor Tetap: jaringan boleh putus, layout jangan ikut hilang

Identitas output virtual terpisah dari koneksi WebRTC. Bila browser terputus, host mempertahankan output, resolusi, posisi, dan jendela selama **120 detik** sebagai default. Viewer menutup gambar terakhir dan menampilkan status “Koneksi terputus” setelah batas deteksi yang ditentukan. Viewer yang sama, dengan sesi pasangan yang masih sah, otomatis mencoba tersambung lagi. Pengguna tidak perlu memasukkan kode baru selama periode ini. Bila waktu habis, keluar dari sesi viewer; host memberi pilihan untuk memakai kembali output atau mengembalikan jendelanya ke monitor utama. Jangan diam-diam menghapus output pada timeout.

**Bukti demo:** matikan Wi-Fi viewer selama 15 detik; editor tetap di monitor virtual; reconnect kembali ke output yang sama dalam ≤5 detik setelah jaringan siap pada konfigurasi referensi. Ini target penerimaan, bukan angka yang sudah terbukti.

**Pengaman usability:** perintah `deskrelay recover` atau tombol host “Kembalikan jendela” menghentikan viewer, menonaktifkan hanya output milik DeskRelay, dan memastikan jendela kembali dapat dijangkau pada monitor fisik di Sway yang diuji. Jika pemulihan otomatis tidak terverifikasi, tampilkan instruksi pemulihan khusus Sway dan jangan menandai operasi berhasil.

## P1 unggulan · Alih Penerima: pindahkan layar, bukan jendelanya

Host menyetujui browser B sebagai pengganti browser A. Isi, posisi, dan resolusi monitor virtual tetap. Otorisasi A dicabut dan transport A ditutup **sebelum** media dikirim ke B. Tidak ada preview isi monitor untuk calon viewer tanpa izin. Satu viewer aktif maksimum; layar kosong sebentar lebih baik daripada dua perangkat melihat isi yang sama. Jika B gagal, output tetap ada dan host boleh memasangkan ulang A lewat persetujuan baru. Tidak mengubah resolusi OS hanya karena viewport B berbeda; browser menskalakan gambar tanpa mengubah layout.

**Bukti demo:** A menampilkan editor di PC lama; host memilih B; editor muncul di B tanpa membuat output baru. Muat ulang di A tidak boleh memulihkan media. Frame yang sudah diterima sebelum pencabutan tidak bisa ditarik, dan produk tidak mencegah pengguna merekam layar.

**Aturan rilis:** fitur ini sasaran unggulan tujuh hari setelah P0 lulus. Jika belum stabil, rilis alpha dengan Monitor Tetap dan tandai Alih Penerima sebagai belum tersedia. Jangan mengganti demo live dengan video yang menyiratkan fitur sudah rilis.

## P0 · Mode Responsif + Panel Bukti

Pilih frame terbaru bila pipeline tertinggal. Antrean raw sebelum encode dibatasi dan mengutamakan frame segar. Jangan membuang frame encoded secara sembarang karena frame berikutnya bisa bergantung pada frame itu. Saat perlu, gunakan mekanisme pipeline untuk pemulihan stream dan keyframe.

Viewer dan host punya panel opsional: resolusi, frame rate hasil decode, frame yang dibuang di host, metode encoder hardware/software, serta statistik browser yang tersedia. Bedakan **RTT**, **estimasi antrean/jitter buffer**, dan **latensi tampilan yang diukur dengan kamera**; jangan mencampurnya menjadi satu angka. [Standar WebRTC Stats](https://www.w3.org/TR/webrtc-stats/) mendefinisikan metrik seperti jitter buffer dan frame decode. Metrik yang tidak tersedia tampil “tidak tersedia”, bukan nol. Ekspor JSON lokal hanya berisi angka, versi, dan profil; tanpa IP lokal, hostname, nama aplikasi, capture, atau token.

**Bukti demo:** saat jaringan buruk sementara, video boleh menurunkan kualitas atau melewatkan frame, tetapi jangan terus menayangkan antrean lama. Jika stream tidak segar dan tidak bisa dipulihkan, viewer menampilkan status gangguan, bukan berpura-pura live.

## P1 opsional · Profil Kerja dan Gerak tanpa menyusun ulang jendela

**Kerja** mengutamakan ketajaman teks saat scroll ringan. **Gerak** mengutamakan kesegaran dan kelancaran dengan resolusi encode lebih rendah bila perlu. Perubahan profil dilakukan pada pipeline encoding, bukan resolusi monitor virtual; jendela tetap di tempat. Mulai dari dua preset manual. Adaptasi otomatis atau encoder ulang yang tidak stabil ditunda; jangan menjanjikan teks tajam jika format dan bitrate aktual tidak lulus uji.

# 4. Cakupan platform dan penggunaan

**Host MVP:** Linux, sesi Sway dan versi backend yang lulus uji satu mesin fisik. [Implementasi `create_output` Sway](https://github.com/swaywm/sway/blob/master/sway/commands/create_output.c) bergantung pada backend; tidak semua sesi Linux atau Wayland otomatis mendukungnya. Capture output virtual harus dibuktikan pada hari pertama tanpa merusak sesi desktop utama. Jalur portal/PipeWire hanya dipakai bila output virtual itu benar-benar dapat dipilih; fallback yang diterima adalah protokol capture compositor yang tersedia di konfigurasi tersebut. Jika tidak ada akses crop/output independen, jangan menggantinya dengan mirroring.

**Viewer MVP:** Chrome/Chromium desktop pada Windows dan Linux, dites pada dua OS, tanpa instalasi driver. macOS, Firefox, Safari, Android, dan iOS adalah kandidat pengujian, bukan dukungan yang sudah diklaim.

**Host setelah MVP:** adapter Windows melalui [Microsoft Indirect Display Driver Model](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/indirect-display-driver-model-overview), termasuk evaluasi packaging dan driver signing sebagai pekerjaan terpisah. macOS: lakukan spike untuk jalur display virtual yang didukung dan dapat didistribusikan; jangan menjanjikan kompatibilitas berdasarkan API privat. UI dan transport boleh sama; adapter monitor dan capture tetap per OS.

**Tidak masuk v0.1:** cast lewat internet, cloud, akses keyboard/mouse dari viewer, audio, sentuhan atau stylus, monitor multi-user, HDR, 4K, dukungan multi-GPU umum, mode Ethernet tanpa konfigurasi khusus sebagai klaim produk, dan optimasi memori lintas semua driver. Host boleh memakai kabel ke router; viewer mendapat layar secara nirkabel.

# 5. Alur dan persyaratan yang wajib lulus

**FR-01 · Preflight dan extend.** Host memeriksa sesi compositor, adapter output, capture, encoder, dan kemampuan signaling lokal. Buat satu output milik DeskRelay dengan resolusi awal 1280×720 dan target 60 fps; jangan mengubah pengaturan monitor fisik. Tampilkan nama output untuk konfigurasi layout. Bila gagal, nyatakan langkah yang gagal dan lakukan rollback hanya untuk resource yang dibuat sendiri.

**FR-02 · Pairing LAN.** Host menunjukkan alamat HTTPS/QR dan meminta persetujuan untuk viewer baru. Gunakan token undangan acak sekali pakai berumur pendek, sesi viewer yang dapat dicabut, dan batas percobaan. Tidak ada token aktif di log; jangan menaruh token jangka panjang di query string. Beri instruksi eksplisit untuk HTTPS yang dipercaya pada viewer uji; jangan menyuruh pengguna mengabaikan peringatan sertifikat. Signaling hanya pada antarmuka LAN yang dipilih; gunakan WebRTC dengan enkripsi transport dan tanpa STUN/TURN publik pada profil LAN-only. LAN bersama tidak otomatis tepercaya. Jika konfigurasi aman belum lulus, distribusikan sebagai prototipe lab, bukan rilis siap pakai.

**FR-03 · Stream output terbatas.** Hanya output virtual terpilih yang dikirim. Tidak ada fallback diam-diam ke desktop fisik atau ke layar lain. Viewer dapat fullscreen lewat tindakan pengguna, menyajikan letterbox jika rasio layar berbeda, dan menampilkan “menghubungkan”, “live”, “terputus”, atau “akses dicabut”. Host terlihat jelas ketika sedang mengirim isi layar.

**FR-04 · Koneksi dan pemulihan.** Siklus sesi: `Idle → Output Ready → Paired → Streaming → Parked → Streaming/Stopped`. `Parked` bukan layar tambahan baru. Reconnect sah memakai identitas output yang sama. Pencabutan atau stop selalu mengakhiri media. Setelah host suspend, hanya resume jika perangkat dan sesi cocok; bila gagal, tunjukkan alasan dan tawarkan pemulihan di host. Bedakan Wi-Fi putus, browser menutup, sesi ditolak, dan encoder gagal.

**FR-05 · Umur resource.** Penghentian stream membatalkan tugas capture dan encode serta melepaskan buffer dan pipeline. Putus-sambung berulang tidak boleh menambah output virtual. Jika host crash, startup berikutnya mendeteksi sisa resource yang bisa diidentifikasi dengan aman; jangan menghapus display yang asalnya tak dikenal. Catat ukuran antrean maksimal dan penggunaan memori host selama benchmark.

**FR-06 · Handoff bila P1 dipilih.** Pemindahan memerlukan persetujuan host, pemutusan viewer lama, lalu koneksi viewer pengganti ke output yang sama. Pakai generasi sesi atau mekanisme invalidasi setara agar reconnect viewer lama tidak membatalkan perpindahan.

# 6. Rancangan implementasi

```text
Host Rust
  DisplayBackend: buat / lihat / nonaktifkan output
  CaptureBackend: ambil frame hanya dari output milik aplikasi
  SessionManager: pairing / reconnect / park / recover / handoff
  Media pipeline: capture → bounded queue → encoder → WebRTC
  Metrics: antrean, drop, encoding, penggunaan memori
Browser viewer
  HTTPS signaling → WebRTC video → fullscreen → diagnostik lokal
```

- Pakai [binding GStreamer untuk Rust](https://github.com/GStreamer/gstreamer-rs) dan [webrtcbin](https://gstreamer.freedesktop.org/documentation/webrtc/) untuk prototipe. Jangan menulis decoder atau transport dari nol. Satu codec yang berhasil pada dua konfigurasi viewer sudah cukup. Uji H.264 interoperabel bila encoder/browser tersedia; gunakan VP8 sebagai fallback untuk membuktikan alur bila H.264 gagal, dengan hasil performa dilabeli berbeda.

- Ukur alokasi dan penyalinan sebelum optimasi. Frame raw BGRA 1920×1080×60 sekitar **498 MB/detik untuk satu lintasan salinan**, bukan bandwidth video di jaringan. Gunakan buffer pool. [GStreamer DMA-BUF](https://gstreamer.freedesktop.org/documentation/additional/design/dmabuf.html) merupakan jalur cadangan optimasi jika capture, konversi, dan encoder dapat berbagi buffer; jangan klaim zero-copy hanya dari nama plugin.

- Prioritaskan mode real-time encoder dan pipeline dengan antrean bounded. Tuning jitter buffer browser mungkin tidak sepenuhnya tersedia; ukur dampaknya alih-alih menjanjikan eksekusi identik di setiap OS.

- Komponen repo yang disarankan: `host/`, `viewer/`, `fixtures/`, dan `bench/`. Pilihan lisensi kode sendiri: Apache-2.0, dengan audit lisensi binding, plugin, dan codec sebelum membundel binary. Untuk alpha, pakai dependensi sistem yang dicatat dan jangan mengasumsikan hak distribusi codec.

# 7. Target kinerja dan metode uji

Angka di bawah adalah **target**, bukan hasil. Catat versi OS, compositor, GPU/encoder, browser, refresh panel, codec, bitrate, dan konfigurasi jaringan.

- **Referensi:** host ke router via Ethernet, viewer via Wi-Fi 5 GHz, satu ruangan, koneksi lokal; baseline 720p60. Uji kedua perangkat Wi-Fi sebagai skenario terpisah. Naik ke 1080p60 setelah 720p60 stabil. Bandingkan profil yang setara, tidak mencampur angka kabel dan Wi-Fi.

- **Latensi tampilan:** target tambahan vs layar fisik host **p50 ≤50 ms, p95 ≤80 ms**, pada profil referensi. Tampilkan pola perubahan yang sama pada output fisik dan output virtual melalui renderer uji, tanpa mengubah mode produk menjadi mirror. Rekam dua panel dalam frame yang sama dengan kamera 120/240 fps jika tersedia, ukur ≥60 transisi dan laporkan resolusi pengukuran serta potensi bias refresh panel. Jika kamera tak tersedia, laporkan statistik pipeline saja sebagai proksi; jangan mengisi p50/p95 sensorik dari ping atau RTT.

- **Ketahanan:** 30 menit pada baseline, lalu 10 siklus reconnect; laporkan median/p95 frame rate aktual, frame drop, RSS host, dan penggunaan GPU bila bisa diamati. Target sempit: tidak ada pertumbuhan RSS yang terus naik pada 15 menit terakhir, dan tidak ada output/pipeline tertinggal setelah stop. GPU memory dilaporkan terpisah, bukan dianggap tercakup RSS.

- **Kualitas kerja:** bandingkan screenshot viewer dan host untuk kode atau teks kecil, serta scroll cepat. Catat ukuran font, skala, dan resolusi; jangan menyamakan puncak 60 fps dengan pengalaman teks yang nyaman.

- **Di luar kondisi ideal:** catat reconnect Wi-Fi, guest Wi-Fi yang memblokir peer, dan satu skenario bandwidth terbatas. Jika koneksi LAN memang diblokir, produk harus menjelaskan kegagalan, bukan mencoba route lewat internet.

# 8. Tes penerimaan

1. **Extend nyata:** buka aplikasi berbeda pada monitor utama dan output virtual. Hanya aplikasi yang diseret ke output virtual muncul di viewer. Verifikasi dua output dalam OS host.

2. **Dua OS viewer:** browser Windows dan Linux masing-masing berhasil pairing, fullscreen, dan memutar stream melalui LAN. Instalasi browser viewer tambahan tidak diperlukan di luar konfigurasi HTTPS yang didokumentasikan.

3. **Park dan pulih:** matikan jaringan viewer 15 detik. Jendela tidak berpindah; viewer memberi status terputus, lalu membuka output yang sama. Timeout tidak membiarkan jendela terperangkap: tombol recovery memulihkannya.

4. **Privasi:** viewer baru yang belum diterima tidak mendapat frame. Kode yang dipakai ulang ditolak. Setelah revoke, reload viewer lama tidak memberi akses kembali. Handoff P1 diuji A→B dengan otorisasi A dicabut sebelum frame pertama ke B.

5. **Antrean:** ketika pipeline sengaja diperlambat pada lingkungan uji, penggunaan memori antrean tetap terbatas, frame lama dilepas, dan pipeline kembali menampilkan frame segar setelah pembatas dicabut.

6. **Pengukuran jujur:** tabel memisahkan RTT, statistik browser, dan pengukuran tampilan. Jika target latensi tidak tercapai, tulis hasil dan sumbatan yang terukur, bukan mengubah label rilis menjadi “ultra-low latency”.

7. **Bersih saat berhenti:** setelah 10 siklus putus-sambung dan stop, tidak ada display duplikat, viewer lama, atau pipeline aktif yang tersisa. Jendela pada output virtual bisa dijangkau lagi.

# 9. Rencana tujuh hari: build atau berhenti

- **H1 · Spike go/no-go.** Rizaldi uji di mesin host yang benar: buat output independen, pindahkan jendela, tangkap hanya output itu, dan pulihkan jendela tanpa reboot. Agent menyiapkan probe dan demo sintetis. Bila gagal, dokumentasikan batas backend dan pindah ke konfigurasi Sway yang memang mendukung; jangan menyebut screen share sebagai extend.

- **H2 · Jalur media.** Agent hubungkan capture, encoder, dan browser lokal. Rizaldi cek decode nyata dan ketajaman teks pada dua perangkat yang tersedia.

- **H3 · Pairing dan extend.** Agent rapikan state output dan session approval. Uji tidak ada frame sebelum approval serta media tidak pindah ke monitor utama saat capture gagal.

- **H4 · Monitor Tetap.** Implementasikan park, reconnect, stop, dan recover. Buat tes state otomatis. Uji satu putus jaringan sungguhan.

- **H4.5 · [Host desktop](../features/F15.md).** Buka dari menu Sway dan kelola siaran, izin dan pemulihan tanpa terminal. Viewer tetap di browser.
- **H4.6 · [Native GNOME Host](../features/F15.md).** Uji layar virtual di sesi GNOME Wayland sesuai [ADR-13](../decisions/ADR-13.md). Dukungan eksperimental ini tidak mengubah gerbang perangkat MVP.

- **H5 · Kinerja.** Tambah panel diagnostik dan benchmark terulang. Profilkan bottleneck sebelum memilih optimasi. Jika 720p60 belum nyaman, fokus ke penyebabnya; jangan menambah 1080p.

- **H6 · Fitur unggulan.** Jika P0 sudah lulus, buat Alih Penerima dengan satu viewer aktif. Jika P0 belum lulus, perbaiki recover, pairing, atau frame drop terlebih dahulu. Profil Kerja/Gerak hanya jika tersisa waktu.

- **H7 · Alpha.** Uji instalasi pada konfigurasi yang tercatat, publikasikan matriks platform dan hasil benchmark, rekam demo, dan dokumentasikan keterbatasan. Tuntaskan tes P0 sebelum menyebut fitur siap dicoba publik.

**Batas keputusan akhir:** MVP lulus jika pengguna dapat menghasilkan workspace kedua, memakai browser lintas OS pada pasangan yang diuji, dan kehilangan Wi-Fi singkat tanpa kehilangan layout. Alih Penerima adalah demo yang membuat orang ingin mencoba, tetapi hanya diiklankan bila lulus uji privasi serta pemulihan.
