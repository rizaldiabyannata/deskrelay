use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    net::Ipv4Addr,
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

type Result<T> = std::result::Result<T, &'static str>;
const LOST: &str = "Host berhenti. Periksa sertifikat, port 8443 dan jurnal output.";
pub(crate) fn binary(name: &str) -> Result<PathBuf> {
    Ok(env::current_exe().map_err(|_| LOST)?.with_file_name(name))
}
fn addresses() -> Vec<Ipv4Addr> {
    let Ok(out) = Command::new("ip")
        .args(["-o", "-4", "addr", "show", "up"])
        .output()
    else {
        return vec![];
    };
    let mut ips: Vec<_> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|s| s.split_whitespace().nth(3)?.split('/').next()?.parse().ok())
        .filter(Ipv4Addr::is_private)
        .collect();
    // Hanya membaca tabel rute lokal. Utamakan LAN di atas bridge kontainer.
    if let Ok(route) = Command::new("ip")
        .args(["-4", "route", "get", "192.0.2.1"])
        .output()
    {
        let route = String::from_utf8_lossy(&route.stdout);
        if let Some(src) = route
            .split_whitespace()
            .skip_while(|v| *v != "src")
            .nth(1)
            .and_then(|v| v.parse::<Ipv4Addr>().ok())
        {
            ips.sort_by_key(|ip| *ip != src);
        }
    }
    ips
}
const GNOME_ERROR: &str =
    "Layar virtual GNOME gagal atau terputus. Periksa Mutter, PipeWire dan tata letak monitor.";
pub(crate) fn gnome_mode() -> bool {
    use std::{os::unix::fs::FileTypeExt, sync::OnceLock};
    // systemd --user dapat mewarisi SWAYSOCK dari sesi sebelumnya.
    // Bekukan pilihan agar hilangnya socket tidak mengubah jalur pemulihan.
    static GNOME: OnceLock<bool> = OnceLock::new();
    *GNOME.get_or_init(|| {
        env::var_os("SWAYSOCK")
            .and_then(|path| std::fs::metadata(path).ok())
            .is_none_or(|meta| !meta.file_type().is_socket())
    })
}
fn adapter() -> Result<Command> {
    let mut cmd = Command::new("python3");
    cmd.arg(binary("scripts")?.join("h3/gnome.py"))
        .stderr(Stdio::null());
    Ok(cmd)
}
struct GnomeOutput {
    child: Child,
    info: Value,
}
impl GnomeOutput {
    fn create() -> Result<Self> {
        let (local, remote) = UnixStream::pair().map_err(|_| GNOME_ERROR)?;
        local
            .set_read_timeout(Some(Duration::from_secs(35)))
            .map_err(|_| GNOME_ERROR)?;
        let child = adapter()?
            .arg("serve")
            .stdin(Stdio::piped())
            .stdout(Stdio::from(OwnedFd::from(remote)))
            .spawn()
            .map_err(|_| GNOME_ERROR)?;
        let mut output = Self {
            child,
            info: Value::Null,
        };
        let mut line = String::new();
        BufReader::new(local)
            .read_line(&mut line)
            .map_err(|_| GNOME_ERROR)?;
        output.info = serde_json::from_str(&line).map_err(|_| GNOME_ERROR)?;
        Ok(output)
    }
    fn release(&mut self) -> Result<()> {
        if self.child.stdin.take().is_none() {
            return Ok(());
        }
        for _ in 0..100 {
            if let Ok(Some(status)) = self.child.try_wait() {
                return status.success().then_some(()).ok_or(GNOME_ERROR);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        Err(GNOME_ERROR)
    }
}
impl Drop for GnomeOutput {
    fn drop(&mut self) {
        let _ = self.release();
    }
}
fn monitors() -> Vec<Value> {
    if gnome_mode() {
        return adapter()
            .ok()
            .and_then(|mut cmd| cmd.arg("probe").output().ok())
            .filter(|out| out.status.success())
            .and_then(|out| serde_json::from_slice(&out.stdout).ok())
            .unwrap_or_default();
    }
    let Ok(out) = Command::new("swaymsg")
        .args(["-r", "-t", "get_outputs"])
        .output()
    else {
        return vec![];
    };
    serde_json::from_slice::<Vec<Value>>(&out.stdout)
        .unwrap_or_default()
        .iter()
        .filter(|m| m["active"] == true)
        .map(|m| json!({"name":m["name"],"width":m["rect"]["width"],"height":m["rect"]["height"]}))
        .collect()
}
fn journal() -> Option<Value> {
    let file = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join("deskrelay-output.json");
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}
pub const TLS_ERROR: &str = "Sertifikat otomatis gagal dibuat. Periksa OpenSSL dan direktori sesi.";
struct LocalTls(PathBuf);
impl Drop for LocalTls {
    fn drop(&mut self) {
        for name in ["cert.pem", "key.pem"] {
            let _ = std::fs::remove_file(self.0.join(name));
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}
impl LocalTls {
    fn generate(ip: Ipv4Addr, runtime: &std::path::Path) -> Result<Self> {
        use std::io::Read;
        use std::os::unix::fs::DirBuilderExt;
        let mut random = [0u8; 16];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut random))
            .map_err(|_| TLS_ERROR)?;
        let dir = runtime.join(format!(
            "deskrelay-tls-{:032x}",
            u128::from_ne_bytes(random)
        ));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .map_err(|_| TLS_ERROR)?;
        let tls = Self(dir);
        let ok = Command::new("openssl")
            .current_dir(&tls.0)
            .args([
                "req",
                "-x509",
                "-newkey",
                "ec",
                "-pkeyopt",
                "ec_paramgen_curve:prime256v1",
                "-nodes",
                "-days",
                "1",
                "-subj",
                "/CN=DeskRelay",
                "-addext",
                "basicConstraints=critical,CA:FALSE",
                "-addext",
                "extendedKeyUsage=serverAuth",
                "-addext",
                &format!("subjectAltName=IP:{ip}"),
                "-keyout",
                "key.pem",
                "-out",
                "cert.pem",
            ])
            .output()
            .is_ok_and(|o| o.status.success());
        ok.then_some(tls).ok_or(TLS_ERROR)
    }
}
struct Session {
    child: Child,
    channel: BufReader<UnixStream>,
    url: String,
    qr: Option<String>,
    fingerprint: Option<String>,
    tls: Option<LocalTls>,
}
impl Session {
    fn start(
        ip: Ipv4Addr,
        cert: &str,
        key: &str,
        output: &mut Option<GnomeOutput>,
    ) -> Result<Self> {
        if !ip.is_private() || !addresses().contains(&ip) || monitors().is_empty() {
            return Err("Pilih IPv4 privat dan periksa sesi Wayland.");
        }
        let automatic = cert.is_empty() && key.is_empty();
        let paths = if automatic {
            let runtime = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").ok_or(TLS_ERROR)?);
            let tls = LocalTls::generate(ip, &runtime)?;
            Some((tls.0.join("cert.pem"), tls.0.join("key.pem"), tls))
        } else {
            None
        };
        let (cert, key) = match &paths {
            Some((c, k, _)) => (c.to_str().ok_or(TLS_ERROR)?, k.to_str().ok_or(TLS_ERROR)?),
            None => (cert, key),
        };
        if ![cert, key]
            .iter()
            .all(|p| std::path::Path::new(p).is_file())
        {
            return Err("Pilih sertifikat dan kunci privat PEM.");
        }
        let ip = ip.to_string();
        // Uji SAN dan masa berlaku lokal. Trust CA tetap diverifikasi viewer.
        if !Command::new("openssl")
            .args([
                "verify",
                "-partial_chain",
                "-trusted",
                cert,
                "-purpose",
                "sslserver",
                "-verify_ip",
                &ip,
                cert,
            ])
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return Err("Periksa masa berlaku dan SAN IP sertifikat.");
        }
        let fingerprint = if automatic {
            let out = Command::new("openssl")
                .args(["x509", "-in", cert, "-noout", "-fingerprint", "-sha256"])
                .output()
                .map_err(|_| TLS_ERROR)?;
            let value = String::from_utf8_lossy(&out.stdout);
            let (_, hash) = value.trim().split_once('=').ok_or(TLS_ERROR)?;
            Some(hash.to_owned())
        } else {
            None
        };
        let url = format!("https://{ip}:8443");
        let qr = Command::new("qrencode")
            .args(["-t", "PNG", "-o", "-", &url])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| format!("data:image/png;base64,{}", STANDARD.encode(o.stdout)));
        let (local, remote) = UnixStream::pair().map_err(|_| LOST)?;
        local
            .set_read_timeout(Some(Duration::from_secs(12)))
            .map_err(|_| LOST)?;
        let mut cmd = Command::new(binary("deskrelay-lan")?);
        cmd.args(["--desktop", &ip, cert, key]);
        if gnome_mode() {
            if output.is_none() {
                *output = Some(GnomeOutput::create()?);
            }
            let socket = output
                .as_ref()
                .and_then(|o| o.info["socket"].as_str())
                .ok_or(GNOME_ERROR)?;
            cmd.args(["--gnome", socket]);
        }
        let child = cmd
            .stdin(Stdio::from(OwnedFd::from(remote)))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| LOST)?;
        let mut session = Self {
            child,
            channel: BufReader::new(local),
            url,
            qr,
            fingerprint,
            tls: paths.map(|(_, _, tls)| tls),
        };
        // Pastikan bind berhasil sebelum meminta izin. TTL undangan dimulai setelahnya.
        session.request("status")?;
        if !Command::new("python3")
            .arg("-I")
            .arg(binary("scripts")?.join("h3/lan_firewall.py"))
            .args([ip, session.child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
        {
            return Err(
                "Firewall belum bisa dibuka. Periksa jaringan dan setujui izin Ubuntu saat memulai siaran.",
            );
        }
        Ok(session)
    }
    fn request(&mut self, line: &str) -> Result<Value> {
        writeln!(self.channel.get_mut(), "{line}").map_err(|_| LOST)?;
        let mut reply = String::new();
        self.channel.read_line(&mut reply).map_err(|_| LOST)?;
        let mut state: Value = serde_json::from_str(&reply).map_err(|_| LOST)?;
        // Listener telah memuat kunci ke rustls sebelum membalas.
        self.tls.take();
        state["fingerprint"] = json!(self.fingerprint);
        state["url"] = json!(self.url);
        if state["code"].is_string() {
            state["qr"] = json!(self.qr);
        }
        Ok(state)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.channel.get_mut().shutdown(std::net::Shutdown::Both);
        let _ = self.child.wait();
    }
}

#[derive(Default)]
pub struct Control {
    session: Option<Session>,
    output: Option<GnomeOutput>,
    pub tray: bool,
}
impl Control {
    pub fn run(&mut self, action: &str, args: &Value) -> Result<Value> {
        if let Some(output) = &mut self.output
            && !matches!(output.child.try_wait(), Ok(None))
        {
            self.session.take();
            self.output.take();
            return Err(GNOME_ERROR);
        }
        let creating = action == "start" && self.output.is_none();
        let line = match action {
            "start" if self.session.is_none() => {
                let started = Session::start(
                    args["ip"]
                        .as_str()
                        .and_then(|v| v.parse().ok())
                        .ok_or("Alamat tidak valid")?,
                    args["cert"].as_str().unwrap_or_default(),
                    args["key"].as_str().unwrap_or_default(),
                    &mut self.output,
                );
                if creating && started.is_err() {
                    self.output.take();
                }
                self.session = Some(started?);
                "undang".to_owned()
            }
            "status" | "lupakan" | "cabut" | "undang" => action.to_owned(),
            "izinkan" | "simpan" | "tolak" => format!(
                "{action} {}",
                args["serial"].as_u64().ok_or("Permintaan tidak valid")?
            ),
            "stop" | "recover" => {
                self.session.take();
                if action == "recover" && gnome_mode() {
                    if let Some(mut output) = self.output.take() {
                        output.release()?;
                    }
                } else if action == "recover"
                    && !Command::new(binary("deskrelay")?)
                        .arg("recover")
                        .status()
                        .is_ok_and(|s| s.success())
                {
                    return Err(
                        "Pemulihan belum terverifikasi. Periksa output dan jurnal sebelum mencoba lagi.",
                    );
                }
                "status".to_owned()
            }
            _ => return Err("Tindakan tidak tersedia"),
        };
        let mut view = if let Some(session) = &mut self.session {
            match session.request(&line) {
                Ok(v) => v,
                Err(e) => {
                    self.session.take();
                    if creating {
                        self.output.take();
                    }
                    return Err(e);
                }
            }
        } else {
            json!({"phase":"off","ips":addresses()})
        };
        view["gnome"] = json!(gnome_mode());
        if let Some(output) = &self.output {
            view["monitors"] = output.info["monitors"].clone();
            view["output"] = output.info["name"].clone();
        } else {
            view["monitors"] = json!(monitors());
            if !gnome_mode() {
                view["output"] = journal().map(|r| r["name"].clone()).unwrap_or(Value::Null);
            }
        }
        view["tray"] = json!(self.tray);
        Ok(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_tls_is_private_and_temporary() {
        use std::os::unix::fs::PermissionsExt;
        let tls = LocalTls::generate(Ipv4Addr::new(10, 42, 0, 1), &env::temp_dir()).unwrap();
        let dir = tls.0.clone();
        assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o077, 0);
        for (ip, ok) in [("10.42.0.1", true), ("10.42.0.2", false)] {
            assert_eq!(
                Command::new("openssl")
                    .current_dir(&dir)
                    .args([
                        "verify",
                        "-trusted",
                        "cert.pem",
                        "-purpose",
                        "sslserver",
                        "-verify_ip",
                        ip,
                        "cert.pem"
                    ])
                    .output()
                    .unwrap()
                    .status
                    .success(),
                ok
            );
        }
        drop(tls);
        assert!(!dir.exists());
    }

    #[test]
    fn only_private_ipv4_can_start() {
        for ip in ["0.0.0.0", "127.0.0.1", "203.0.113.1", "::1", ""] {
            let mut control = Control::default();
            assert!(control.run("start", &json!({"ip":ip})).is_err());
            assert!(control.session.is_none());
        }
    }

    #[test]
    fn reject_unstructured_commands_and_missing_ticket() {
        let mut control = Control::default();
        for action in ["izinkan", "tolak", "izinkan 1", "status\nundang", "keluar"] {
            assert!(control.run(action, &Value::Null).is_err());
        }
        assert!(
            control
                .run("izinkan", &json!({"serial":"1\nstop"}))
                .is_err()
        );
    }
}
