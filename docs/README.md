# Peta dokumentasi DeskRelay

[PRD induk](product/PRD-v0.1.md) · [Backlog](BACKLOG.md) · [Arsitektur](architecture.md) · [Keputusan](decisions/README.md) · [Pengujian](qa/README.md) · [Pertanyaan terbuka](open.md)

[Handoff F16](handoff/F16.md) menyimpan catatan serah terima eksekusi F16.

[Panduan editing dua PC](panduan/editing-dua-pc.md) menjelaskan pola preview di PC kedua untuk F16.

[Arsip PRD v0.1](product/PRD-v0.1-arsip.md) menyimpan naskah asli sebelum perubahan nama. ID tiket tetap memakai awalan `LD-`.

| PRD | Prioritas | Acuan | Area | Keputusan |
|---|---|---|---|---|
| [F01 · Preflight host](features/F01.md) | P0 | FR-01 | host | [ADR-01](decisions/ADR-01.md) |
| [F02 · Output virtual dan extend](features/F02.md) | P0 | FR-01 | host | [ADR-01](decisions/ADR-01.md) · [ADR-02](decisions/ADR-02.md) · [ADR-10](decisions/ADR-10.md) |
| [F03 · Capture terisolasi](features/F03.md) | P0 | FR-03 | host | [ADR-01](decisions/ADR-01.md) · [ADR-03](decisions/ADR-03.md) · [ADR-10](decisions/ADR-10.md) |
| [F04 · Pipeline video responsif](features/F04.md) | P0 | FR-03, FR-05 | host | [ADR-03](decisions/ADR-03.md) |
| [F05 · Pairing dan otorisasi LAN](features/F05.md) | P0 | FR-02 | host,viewer | [ADR-04](decisions/ADR-04.md) · [ADR-10](decisions/ADR-10.md) · [ADR-11](decisions/ADR-11.md) · [ADR-16](decisions/ADR-16.md) |
| [F06 · Viewer browser dan status siaran](features/F06.md) | P0 | FR-03 | viewer,fixtures,host | [ADR-04](decisions/ADR-04.md) · [ADR-05](decisions/ADR-05.md) · [ADR-10](decisions/ADR-10.md) · [ADR-11](decisions/ADR-11.md) |
| [F07 · Monitor Tetap dan reconnect](features/F07.md) | P0 | FR-04 | host,viewer | [ADR-02](decisions/ADR-02.md) · [ADR-05](decisions/ADR-05.md) · [ADR-11](decisions/ADR-11.md) |
| [F08 · Stop dan pengembalian jendela](features/F08.md) | P0 | FR-04, FR-05 | host | [ADR-02](decisions/ADR-02.md) · [ADR-05](decisions/ADR-05.md) · [ADR-11](decisions/ADR-11.md) |
| [F09 · Siklus hidup resource dan crash](features/F09.md) | P0 | FR-05 | host | [ADR-02](decisions/ADR-02.md) · [ADR-03](decisions/ADR-03.md) · [ADR-10](decisions/ADR-10.md) · [ADR-11](decisions/ADR-11.md) |
| [F10 · Panel Bukti dan ekspor lokal](features/F10.md) | P0 | FR-03, FR-05 | host,viewer | [ADR-06](decisions/ADR-06.md) · [ADR-17](decisions/ADR-17.md) |
| [F11 · Benchmark dan kelayakan alpha](features/F11.md) | P0 | QA §8 | bench,fixtures | [ADR-06](decisions/ADR-06.md) · [ADR-07](decisions/ADR-07.md) |
| [F12 · Alih Penerima](features/F12.md) | P1 | FR-06 | host,viewer | [ADR-02](decisions/ADR-02.md) · [ADR-04](decisions/ADR-04.md) · [ADR-05](decisions/ADR-05.md) |
| [F15 · Host Linux desktop](features/F15.md) | P0 | H4.5–H4.8 | host,desktop | [ADR-12](decisions/ADR-12.md) · [ADR-13](decisions/ADR-13.md) · [ADR-14](decisions/ADR-14.md) · [ADR-15](decisions/ADR-15.md) |
| [F13 · Profil Kerja dan Gerak](features/F13.md) | P1 opsional | P1 §3 | host,viewer,bench | [ADR-03](decisions/ADR-03.md) · [ADR-06](decisions/ADR-06.md) |
| [F16 · Kendali Bersama dua PC](features/F16.md) | P2 | Setelah v0.1 | desktop,host | [ADR-18](decisions/ADR-18.md) |
