//! Batas adapter OS untuk Kendali Bersama (LD-1603). Logika fokus dan tombol tertahan ada di
//! `deskrelay::peer::flow`; adapter hanya menangkap, menyuntik dan membaca clipboard.
use deskrelay::peer::flow::Event;

/// Kejadian dari PC lokal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Local {
    /// Kursor lokal menyentuh tepi pasangan pada koordinat logis ini.
    Cross { x: f64, y: f64 },
    /// Event fisik yang tertangkap selama capture aktif.
    Input(Event),
    /// Layar terkunci atau sesi pengguna tidak aktif: input harus kembali dan tombol dilepas.
    Locked,
    /// Peringatan untuk panel tanpa menutup pasangan, misalnya jendela admin di Windows.
    #[cfg_attr(not(windows), allow(dead_code))]
    Notice(&'static str),
    /// Izin OS diberikan dan adapter siap.
    Ready,
    /// Adapter tidak bisa dipakai. Pasangan ditutup dengan pesan ini.
    Failed(&'static str),
}

pub trait Adapter: Send {
    /// Ukuran layar lokal dalam piksel logis.
    fn screen(&self) -> (f64, f64);
    /// Kejadian sejak panggilan terakhir. Tidak boleh memblokir.
    fn poll(&mut self) -> Vec<Local>;
    fn capture(&mut self, on: bool);
    fn inject(&mut self, ev: Event);
    fn clipboard(&mut self) -> Option<String>;
    fn set_clipboard(&mut self, text: &str);
}

/// Adapter kosong untuk desktop selain GNOME. Pasangan aktif tidak mengalirkan apa pun; panel menyebutnya.
/// ponytail: Sway dan KDE belum didukung F16; adapter Windows ada di `windows.rs`.
pub struct Null;

impl Adapter for Null {
    fn screen(&self) -> (f64, f64) {
        (1920.0, 1080.0)
    }
    fn poll(&mut self) -> Vec<Local> {
        vec![]
    }
    fn capture(&mut self, _: bool) {}
    fn inject(&mut self, _: Event) {}
    fn clipboard(&mut self) -> Option<String> {
        None
    }
    fn set_clipboard(&mut self, _: &str) {}
}
