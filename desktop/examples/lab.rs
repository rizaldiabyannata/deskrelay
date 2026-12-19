// Hanya untuk Playwright di namespace lab.
#[path = "../src/control.rs"]
mod control;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
fn main() {
    assert_eq!(std::env::var("WLR_BACKENDS").as_deref(), Ok("headless"));
    assert!(
        std::path::Path::new("/sys/class/net/drtest").exists()
            || std::path::Path::new("/proc/sys/net/ipv4/conf/drtest").exists()
    );
    let mut host = control::Control::default();
    let path =
        std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap()).join("lab.sock");
    let mut pipe = std::os::unix::net::UnixStream::connect(path).unwrap();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let req: Value = serde_json::from_str(&line).unwrap();
        let reply = match host.run(req["action"].as_str().unwrap(), &req["args"]) {
            Ok(state) => json!({"state":state}),
            Err(error) => json!({"error":error}),
        };
        writeln!(pipe, "{reply}").unwrap();
    }
}
