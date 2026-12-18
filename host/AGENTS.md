# Aturan host

Ikuti [panduan akar](../AGENTS.md).

Rencanakan src/display, capture, session, media, signaling dan metrics di bawah host. Hanya pengelola sesi yang memutuskan akses. Adapter melaporkan kegagalan ke pengelola. Batalkan semua task milik generasi lama. Uji kegagalan tiap langkah create dan stop.
 
Setelah Cargo.toml tersedia, jalankan dari host/ perintah `cargo fmt --check`, `cargo test` dan `cargo clippy --all-targets -- -D warnings`. Pisahkan bukti Sway dari tes Rust.
