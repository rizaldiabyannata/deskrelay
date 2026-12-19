# Keputusan terbuka dan pekerjaan lanjutan

| Tiket | Yang perlu diputuskan | Cara menutup |
|---|---|---|
| LD-1502 | Validasi GNOME fisik setelah [lab](qa/runs/2026-12-19-h46.md) | Uji drag, isolasi, skala, pemulihan dan fokus editor pada dua perangkat dengan konten sintetis |
| LD-602/604 | Ketajaman teks pada dua perangkat | Tinjau pola di dua perangkat setelah pairing tersedia |
| LD-402/1101 | Evaluasi antrean dua frame dan pool 3–6 buffer | Bandingkan kedalaman, drop dan RSS pada beban sama |
| LD-501/502/604 | Evaluasi trust CA lab, kode 90 detik dan lima percobaan per menit | Ulangi [uji pairing](qa/lan.md) pada dua perangkat sebelum distribusi |
| LD-603 | Ambang frame macet dan deteksi putus | LD-605 menguji permintaan setelah 600 ms dan penutupan setelah 1,8 detik tanpa frame. Periksa kedipan saat desktop diam di Chrome Android fisik. |
| LD-701 | Batas timer dan suspend | Ulangi [uji H4](qa/continuity.md) dengan suspend nyata setelah uji jam simulasi |
| LD-1101 | Kriteria tren RSS dan kestabilan fps | Tentukan interval, toleransi noise dan cara menilai tren sebelum run. Laporkan seri mentah |
| LD-1301 | Parameter kedua preset | Pilih per codec dari hasil teks dan gerak |
| LD-1601 | Uji fisik Kendali Bersama ([F16](features/F16.md)) | Diputuskan 19 Des 2026: F16 tetap setelah v0.1, backend adapter sendiri MIT ([ADR-18](decisions/ADR-18.md)). Masih perlu: dialog portal sebelum dan sesudah reboot di GNOME fisik, serta UIPI, layar kunci dan kursor tanpa mouse di Windows ([spike](qa/runs/2026-12-19-ld1601.md)) |

## Kandidat setelah v0.1

- Riset adapter Windows IDD dengan pekerjaan terpisah untuk packaging dan signing.
- Uji kelayakan API display macOS yang dapat didistribusikan. Uji viewer tambahan per OS dan browser sebelum menyatakan dukungan.
- Uji 1080p60 sesudah baseline stabil. Profilkan salinan sebelum mengevaluasi DMA-BUF.

Lingkup yang dikecualikan tetap mengikuti §4 [PRD induk](product/PRD-v0.1.md). Daftar kandidat tidak masuk komitmen tujuh hari.
