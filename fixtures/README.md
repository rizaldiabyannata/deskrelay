# Pola A/B · LD-601

Buka [index.html](index.html) di Chrome/Chromium desktop. Gunakan seed 42, izinkan pop-up lokal dan klik **Buka B dan mulai ulang**. Tempatkan A (biru) di panel fisik dan B (merah tua) di output virtual yang sudah diverifikasi. Pastikan keduanya terlihat. Jangan menaruh konten pribadi di area uji.

Periksa huruf, nomor frame, kode dan teks 10–16 px. Pakai ukuran kanvas asli 1280×720 dan zoom 100% untuk membandingkan teks. Centang **Ukur transisi** agar kedua kotak berganti hitam/putih setiap detik. Tutup B untuk berhenti. Setelah mengubah seed, mulai ulang.

Kedua kanvas memakai satu callback dan waktu relatif yang sama pada host. Nomor nominal 60 fps dapat melompat saat browser terlambat. Seed dan waktu yang sama menghasilkan kode yang sama. Waktu tampilan aktual tiap panel perlu [pengukuran kamera](../docs/qa/README.md). Pola ini tidak mengirim gambar atau mengukur latensi sendiri.

Dari akar repo, jalankan `node --test fixtures/pattern.test.cjs` untuk menguji jam sintetis dan perintah gambar.
