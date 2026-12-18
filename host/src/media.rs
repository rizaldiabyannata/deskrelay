use std::net::TcpListener;
pub fn inspect(name: &str) -> bool {
    std::process::Command::new("timeout")
        .args(["5", "gst-inspect-1.0", "--exists", name])
        .output()
        .is_ok_and(|o| o.status.success())
}
pub fn check(has: impl Fn(&str) -> bool, port: u16) -> Result<String, String> {
    if !has("pipewiresrc") {
        return Err("capture: Pasang pipewiresrc. Berhenti tanpa socket.".into());
    }
    let codec = if has("x264enc") {
        "H.264"
    } else if has("vp8enc") {
        "VP8"
    } else {
        return Err("encoder: Pasang x264enc atau vp8enc. Berhenti tanpa socket.".into());
    };
    if !has("webrtcbin") {
        return Err("signaling: Pasang webrtcbin. Berhenti tanpa socket.".into());
    }
    let socket = TcpListener::bind(("127.0.0.1", port))
        .map_err(|_| "bind: Pilih port loopback yang tersedia. Berhenti tanpa socket.")?;
    drop(socket);
    Ok(format!(
        "Plugin pipewiresrc, {codec}, webrtcbin tersedia. Socket loopback dilepas. Sumber dan LAN belum diuji."
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_plugins_report_stage_and_cleanup() {
        for (missing, stage) in [
            ("src", "capture"),
            ("enc", "encoder"),
            ("webrtcbin", "signaling"),
        ] {
            let error = check(|name| !name.contains(missing), 0).unwrap_err();
            assert!(
                error.contains(stage) && error.contains("Pasang") && error.contains("tanpa socket")
            );
        }
    }
    #[test]
    fn occupied_port_and_release() {
        let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = held.local_addr().unwrap().port();
        assert!(check(|_| true, port).unwrap_err().contains("bind"));
        drop(held);
        assert!(check(|_| true, port).unwrap().contains("H.264"));
        TcpListener::bind(("127.0.0.1", port)).unwrap();
    }
    #[test]
    fn fallback_vp8() {
        assert!(check(|name| name != "x264enc", 0).unwrap().contains("VP8"));
    }
}
