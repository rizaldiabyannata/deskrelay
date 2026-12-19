mod gate;
mod transport;
use axum::{
    Router,
    extract::{ConnectInfo, State, ws::WebSocketUpgrade},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use axum_server::tls_rustls::RustlsConfig;
use gate::{Gate, Phase};
use std::{
    fs,
    io::{IsTerminal, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener},
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
// Waktu sejak boot Linux mencakup suspend.
fn boot_ms() -> u64 {
    std::fs::read_to_string("/proc/uptime")
        .expect("Jam boot Linux")
        .split_whitespace()
        .next()
        .unwrap()
        .parse::<f64>()
        .map(|s| (s * 1000.).round() as u64)
        .expect("Jam boot tidak valid")
}
struct Host {
    gate: Mutex<Gate>,
    addr: SocketAddr,
    record: String,
    desktop: bool,
}
impl Host {
    fn now(&self) -> u64 {
        boot_ms() / 1000
    }
    fn command(&self, line: &str) -> Result<()> {
        let mut gate = self.gate.lock().unwrap();
        match line {
            "undang" => {
                if let Some(code) = gate.invite(self.now()) {
                    if !self.desktop {
                        writeln!(
                            fs::OpenOptions::new().write(true).open("/dev/tty")?,
                            "Kode sekali pakai (90 detik) {code}"
                        )?;
                    }
                } else {
                    println!("Selesaikan sesi sebelumnya");
                }
            }
            "lupakan" if self.desktop && !gate.busy() && !gate.known() => gate.forget(),
            "cabut" | "stop" => {
                if line == "cabut" && gate.known() {
                    gate.forget();
                }
                gate.decide(Phase::Revoked);
                println!("Akses dicabut · output dipertahankan · undang atau recover");
            }
            s if self.desktop && s.starts_with("simpan ") => {
                gate.remember(s[7..].parse().unwrap_or(0))
            }
            "tolak" => gate.decide(Phase::Denied),
            s if s.starts_with("izinkan ") || s.starts_with("tolak ") => {
                let (action, id) = s.split_once(' ').unwrap();
                gate.review(
                    id.parse().unwrap_or(0),
                    if action == "izinkan" {
                        Phase::Approved
                    } else {
                        Phase::Denied
                    },
                );
            }
            _ => println!("Perintah tidak sesuai"),
        }
        Ok(())
    }
}
async fn upgrade(
    State(host): State<Arc<Host>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let origin = format!("https://{}", host.addr);
    if headers.get("origin").and_then(|v| v.to_str().ok()) != Some(&origin)
        || !matches!(peer.ip(),std::net::IpAddr::V4(ip) if ip.is_private())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.max_message_size(32768)
        .max_frame_size(32768)
        .on_upgrade(move |socket| transport::session(host, socket, peer))
}
fn app(host: Arc<Host>) -> Router {
    const JS: [(&str, &str); 3] = [
        ("/player.js", include_str!("../../../../viewer/player.js")),
        (
            "/connection.js",
            include_str!("../../../../viewer/connection.js"),
        ),
        ("/lan.js", include_str!("../../../../viewer/lan.js")),
    ];
    let mut app = Router::new()
        .route(
            "/",
            get(|State(host): State<Arc<Host>>| async move {
                let page = include_str!("../../../../viewer/lan.html");
                Html(if host.desktop {
                    page.to_owned()
                } else {
                    page.replace(" data-desktop", "")
                })
            }),
        )
        .route("/signal", get(upgrade));
    for (path, source) in JS {
        app = app.route(
            path,
            get(move || async move { ([("content-type", "text/javascript")], source) }),
        );
    }
    app.with_state(host)
}
#[tokio::main]
async fn main() -> Result<()> {
    use std::os::fd::AsFd;
    let mut args = std::env::args().skip(1).peekable();
    // Kanal privat dupleks dari induk. Jangan pernah menulis kode ke stdout.
    let mut channel = if args.next_if(|a| a == "--desktop").is_some() {
        let socket =
            std::os::unix::net::UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned()?);
        socket.peer_addr()?;
        socket.set_write_timeout(Some(Duration::from_secs(2)))?;
        Some(socket)
    } else {
        None
    };
    let args: Vec<_> = args.collect();
    let (ip, cert, key, gnome) = match args.as_slice() {
        [ip, cert, key] => (ip, cert, key, None),
        [ip, cert, key, flag, path] if channel.is_some() && flag == "--gnome" => {
            (ip, cert, key, Some(path))
        }
        _ => return Err("Gunakan deskrelay-lan IP_PRIVAT CERT_PEM KEY_PEM".into()),
    };
    let ip: Ipv4Addr = ip.parse()?;
    if !ip.is_private() || (channel.is_none() && !std::io::stdin().is_terminal()) {
        return Err("Gunakan IP privat dan terminal host".into());
    }
    let addr = SocketAddr::from((ip, 8443));
    let tls = RustlsConfig::from_pem_file(cert, key).await?;
    let listener = TcpListener::bind(addr)?;
    listener.set_nonblocking(true)?;
    let runtime = PathBuf::from(std::env::var("XDG_RUNTIME_DIR")?);
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(runtime.join("deskrelay.lock"))?;
    lock.try_lock()?;
    let control = runtime.join("deskrelay-control.sock");
    if control.exists() {
        use std::os::unix::fs::FileTypeExt;
        if !control.symlink_metadata()?.file_type().is_socket() {
            return Err("Jalur kontrol terpakai".into());
        }
        fs::remove_file(&control)?;
    }
    let local = tokio::net::UnixListener::bind(&control)?;
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&control, fs::Permissions::from_mode(0o600))?;
    let record = if let Some(socket) = gnome {
        format!("gnome:{socket}")
    } else {
        let journal = runtime.join("deskrelay-output.json");
        let status = Command::new("python3")
            .arg(deskrelay::scripts().join("h3/output.py"))
            .arg("prepare")
            .arg(&journal)
            .status()?;
        if !status.success() {
            return Err("Periksa inventaris dan jurnal output".into());
        }
        fs::read_to_string(journal)?
    };
    let host = Arc::new(Host {
        addr,
        desktop: channel.is_some(),
        record,
        gate: Mutex::new(if channel.is_some() {
            Gate::desktop()
        } else {
            Gate::default()
        }),
    });
    let server = axum_server::from_tcp_rustls(listener, tls)?
        .serve(app(host.clone()).into_make_service_with_connect_info::<SocketAddr>());
    let url = format!("https://{addr}");
    if channel.is_none() {
        println!("{url}");
        let _ = Command::new("qrencode")
            .args(["-t", "ANSIUTF8", &url])
            .status();
        println!(
            "Siap · undang | izinkan NOMOR | tolak | stop | cabut | keluar · pulihkan lewat deskrelay recover [--button]"
        );
    }
    let (tx, mut lines) = tokio::sync::mpsc::channel(8);
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(std::result::Result::ok) {
            if tx.blocking_send(line).is_err() {
                break;
            }
        }
    });
    let mut recovery = None;
    tokio::pin!(server);
    let mut clock = tokio::time::interval(Duration::from_millis(200));
    loop {
        tokio::select! {
            _=clock.tick()=>{host.gate.lock().unwrap().expire(boot_ms());},
            result=&mut server=>{result?;break;}
            incoming=local.accept()=>{
                let (mut stream,_) = incoming?;
                let mut request = [0;8];
                if matches!(tokio::time::timeout(Duration::from_secs(1),stream.read_exact(&mut request)).await,Ok(Ok(_))) && &request == b"recover\n" {
                    recovery = Some(stream);
                    break;
                }
            }
            line=lines.recv()=>match line {
                Some(s) if s!="keluar"=>{
                    if s!="status" {host.command(&s)?;}
                    if let Some(socket)=channel.as_mut(){
                        let state=host.gate.lock().unwrap().snapshot(boot_ms());
                        if writeln!(socket,"{state}").is_err(){break;}
                    }
                },
                _=>break,
            }
        }
    }
    host.command("stop")?;
    tokio::time::timeout(Duration::from_secs(7), async {
        while host.gate.lock().unwrap().busy() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await?;
    fs::remove_file(control)?;
    if let Some(mut stream) = recovery {
        stream.write_all(b"ok").await?;
    }
    Ok(())
}
