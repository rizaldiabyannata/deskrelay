#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg_attr(windows, path = "control_win.rs")]
mod control;
#[cfg(target_os = "linux")]
mod gnome;
mod input;
mod share;
#[cfg(windows)]
mod windows;
use control::Control;
use serde_json::Value;
use share::Share;
use std::{process::Command, sync::Mutex};
use tauri::{
    Manager,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

type Host = Mutex<Control>;
type Peer = Mutex<Share>;
/// Kendali Bersama (F16). Thread kerja milik Share, jadi perintah ini tidak menunggu jaringan.
#[tauri::command]
fn share(app: tauri::AppHandle, action: String, args: Value) -> Result<Value, &'static str> {
    app.state::<Peer>().lock().unwrap().run(&action, &args)
}
#[tauri::command]
async fn control(
    app: tauri::AppHandle,
    action: String,
    args: Value,
) -> Result<Value, &'static str> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Host>().lock().unwrap().run(&action, &args)
    })
    .await
    .map_err(|_| "Kendali host gagal")?
}
#[tauri::command]
async fn pilih() -> Result<String, &'static str> {
    tauri::async_runtime::spawn_blocking(|| {
        let out = Command::new("zenity")
            .args(["--file-selection", "--title=Pilih berkas PEM"])
            .output()
            .map_err(|_| "Zenity tidak tersedia. Isi jalur berkas secara manual.")?;
        Ok(if out.status.success() {
            String::from_utf8_lossy(&out.stdout).trim_end().to_owned()
        } else {
            String::new()
        })
    })
    .await
    .map_err(|_| "Dialog gagal")?
}
#[tauri::command]
fn keluar(app: tauri::AppHandle) {
    app.exit(0);
}
fn tray(app: &tauri::App) -> tauri::Result<bool> {
    // Windows selalu punya area notifikasi; Linux butuh StatusNotifierWatcher.
    let supported = cfg!(windows)
        || Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.freedesktop.DBus",
                "--object-path",
                "/org/freedesktop/DBus",
                "--method",
                "org.freedesktop.DBus.NameHasOwner",
                "org.kde.StatusNotifierWatcher",
            ])
            .output()
            .is_ok_and(|r| r.stdout.starts_with(b"(true,"));
    if !supported {
        return Ok(false);
    }
    let open = MenuItem::with_id(app, "open", "Buka DeskRelay", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "Hentikan siaran", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &stop, &quit])?;
    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.unminimize();
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            }
            "stop" => {
                let _ = app
                    .state::<Host>()
                    .lock()
                    .unwrap()
                    .run("stop", &Value::Null);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(true)
}
// Di Windows `Control` hanya berisi `tray`; di Linux ada field privat sesi.
#[cfg_attr(windows, allow(clippy::field_reassign_with_default))]
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let mut host = Control::default();
            host.tray = tray(app).unwrap_or(false);
            app.manage(Mutex::new(host));
            app.manage(Mutex::new(Share::default()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![control, share, pilih, keluar])
        .build(tauri::generate_context!())
        .expect("DeskRelay gagal dibuka")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                let _ = app
                    .state::<Peer>()
                    .lock()
                    .unwrap()
                    .run("close", &Value::Null);
                let _ = app
                    .state::<Host>()
                    .lock()
                    .unwrap()
                    .run("stop", &Value::Null);
            }
        });
}
