pub mod audit;
use serde_json::{Value, json};
use std::{env, fs, process::Command};

fn query(kind: &str) -> Result<Value, String> {
    let reply = Command::new("timeout")
        .args(["4", "swaymsg", "-r", "-t", kind])
        .output()
        .map_err(|_| "Periksa instalasi timeout dan swaymsg")?;
    if !reply.status.success() {
        return Err(format!("Sway {kind} gagal. Periksa sesi dan IPC."));
    }
    serde_json::from_slice(&reply.stdout).map_err(|_| format!("Respons Sway {kind} tidak valid"))
}

fn gpu_ids() -> Vec<String> {
    let mut ids = Vec::new();
    for card in fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = card.file_name();
        if !name
            .to_string_lossy()
            .strip_prefix("card")
            .is_some_and(|n| n.parse::<u32>().is_ok())
        {
            continue;
        }
        let read = |field: &str| fs::read_to_string(card.path().join("device").join(field)).ok();
        if let (Some(v), Some(d)) = (read("vendor"), read("device")) {
            ids.push(format!("{}:{}", v.trim(), d.trim()));
        }
    }
    ids.sort();
    ids
}
pub fn probe() -> Result<Value, String> {
    if env::var_os("SWAYSOCK").is_none_or(|v| v.is_empty()) {
        return Err("Sesi Sway tidak terdeteksi. Jalankan dari terminal Sway.".into());
    }
    let version = query("get_version")?;
    let sway = version["human_readable"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Versi Sway tidak tersedia")?;
    let raw = query("get_outputs")?;
    let mut outputs = serde_json::Map::new();
    for item in raw.as_array().ok_or("Inventaris Sway tidak valid")? {
        let name = item["name"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Output tanpa nama")?;
        let layout = json!({"active":item["active"],"rect":item["rect"],"mode":item["current_mode"],"scale":item["scale"],"transform":item["transform"]});
        if outputs.insert(name.into(), layout).is_some() {
            return Err("Nama output ganda".into());
        }
    }
    if !outputs.values().any(|o| o["active"] == true) {
        return Err("Tidak ada output aktif".into());
    }
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let os = release
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .unwrap_or("tidak diketahui")
        .trim_matches('"');
    let report = json!({
        "os": os,
        "sway": sway,
        "gpu_pci": gpu_ids(),
        "backend": "wlroots (driver belum diverifikasi)",
        "create_output": "belum diuji",
        "outputs": outputs
    });
    audit::outputs(&report)?;
    Ok(report)
}
