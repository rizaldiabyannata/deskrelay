//! Windows tidak punya monitor virtual tanpa driver IDD (LD-1604), jadi panel monitor hanya menerima
//! `status`, dan `stop` untuk tray serta keluar. Kendali Bersama memakai `share.rs`.
use serde_json::{Value, json};

#[derive(Default)]
pub struct Control {
    pub tray: bool,
}

impl Control {
    pub fn run(&mut self, action: &str, _: &Value) -> Result<Value, &'static str> {
        match action {
            "status" | "stop" => Ok(json!({
                "phase": "off",
                "ips": crate::windows::lans().iter().map(|l| l.0.to_string()).collect::<Vec<_>>(),
                "monitors": [],
                "gnome": false,
                "tray": self.tray,
                "platform": "windows",
            })),
            _ => Err("Monitor kedua belum tersedia di Windows."),
        }
    }
}
