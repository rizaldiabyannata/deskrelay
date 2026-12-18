# Keputusan terbuka dan pekerjaan lanjutan

| Tiket | Yang perlu diputuskan | Cara menutup |
|---|---|---|
| LD-302 | Versi Sway, backend dan jalur capture | Rekam uji fisik dan tetapkan kombinasi GO |
| LD-402 | Kapasitas antrean dan alokasi pool | Bandingkan kedalaman, drop dan RSS pada beban sama |
| LD-501/502 | Distribusi trust HTTPS, TTL undangan, kuota dan periode pembatasan | Catat konfigurasi, uji batas, replay dan dua OS sebelum aktivasi LAN |
| LD-603 | Ambang frame macet dan deteksi putus | Uji layar diam versus pola bergerak yang terhenti. Rekam ambang dan false positive |
| LD-701 | Batas timer dan suspend | Evaluasi ADR-05 dengan jam simulasi dan resume nyata |
| LD-1101 | Kriteria tren RSS dan kestabilan fps | Tentukan interval, toleransi noise dan cara menilai tren sebelum run. Laporkan seri mentah |
| LD-1301 | Parameter kedua preset | Pilih per codec dari hasil teks dan gerak |

## Kandidat setelah v0.1

- Riset adapter Windows IDD dengan pekerjaan terpisah untuk packaging dan signing.
- Uji kelayakan API display macOS yang dapat didistribusikan. Uji viewer tambahan per OS dan browser sebelum menyatakan dukungan.
- Uji 1080p60 sesudah baseline stabil. Profilkan salinan sebelum mengevaluasi DMA-BUF.

Lingkup yang dikecualikan tetap mengikuti §4 [PRD induk](product/PRD-v0.1.md). Daftar kandidat tidak masuk komitmen tujuh hari.
