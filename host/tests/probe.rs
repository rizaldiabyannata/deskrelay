use std::{fs, os::unix::fs::PermissionsExt, process::Command};
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_deskrelay"))
}
#[test]
fn non_sway_stops_before_ipc() {
    let result = cli().env_remove("SWAYSOCK").arg("probe").output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Sway"));
}
#[test]
fn sway_reads_only_version_and_layout() {
    let dir = std::env::temp_dir().join(format!("deskrelay-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let script = dir.join("swaymsg");
    fs::write(&script,r#"#!/bin/sh
echo "$*" >> calls
case "$*" in
 "-r -t get_version") echo '{"human_readable":"1.10"}';;
 "-r -t get_outputs") echo '[{"name":"eDP-1","active":true,"rect":{"x":0,"y":0,"width":1920,"height":1080},"current_mode":{"width":1920,"height":1080,"refresh":60000},"scale":1,"transform":"normal","serial":"SECRET"}]';;
 *) exit 1;;
esac"#).unwrap();
    fs::set_permissions(script, fs::Permissions::from_mode(0o700)).unwrap();
    let result = cli()
        .current_dir(&dir)
        .env("PATH", format!("{}:/usr/bin", dir.display()))
        .env("SWAYSOCK", "fake")
        .arg("probe")
        .output()
        .unwrap();
    let calls = fs::read_to_string(dir.join("calls")).unwrap_or_default();
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(calls, "-r -t get_version\n-r -t get_outputs\n");
    assert!(result.status.success());
    let report = String::from_utf8(result.stdout).unwrap();
    for key in ["1.10", "eDP-1", "backend", "gpu", "os", "belum diuji"] {
        assert!(report.contains(key));
    }
    assert!(!report.contains("SECRET"));
}
