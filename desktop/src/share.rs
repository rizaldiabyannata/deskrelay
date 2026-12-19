//! Kendali Bersama (F16, LD-1602) di panel desktop: penemuan UDP, pairing TLS dengan SPAKE2
//! dan persetujuan kedua PC. Event input belum dialirkan (LD-1603). Tidak ada kode atau isi frame di log.
use crate::input::{Adapter, Local, Null};
use deskrelay::peer::flow::{Applied, Out, Receiver, Sender};
use deskrelay::peer::{Edge, Link, PORT, Pairing, Refusal, channel, discovery};
use serde_json::{Value, json};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};
use std::process::Child;
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type Result<T> = std::result::Result<T, &'static str>;
const APPROVAL: Duration = Duration::from_secs(90);
const SILENCE: Duration = Duration::from_secs(3);

#[derive(Default)]
struct State {
    phase: &'static str,
    code: Option<String>,
    until: u64,
    found: Vec<discovery::Found>,
    peer: Option<String>,
    edge: Option<Edge>,
    local: Option<bool>,
    remote: Option<bool>,
    message: Option<&'static str>,
}

type Shared = Arc<Mutex<State>>;
/// Adapter OS dibuat saat pasangan aktif, sehingga dialog izin muncul setelah kedua PC setuju.
type Factory = Arc<dyn Fn(Edge) -> Box<dyn Adapter> + Send + Sync>;

pub struct Share {
    state: Shared,
    stop: Arc<AtomicBool>,
    port: u16,
    firewall: bool,
    adapter: Factory,
}

impl Default for Share {
    fn default() -> Self {
        let mut share = Self::new(PORT, true);
        #[cfg(target_os = "linux")]
        if crate::control::gnome_mode() {
            share.adapter = Arc::new(crate::gnome::Gnome::open);
        }
        #[cfg(windows)]
        {
            share.adapter = Arc::new(crate::windows::Win::open);
        }
        share
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Pesan sampai adapter siap. GNOME meminta dua dialog portal; Windows tidak meminta izin.
#[cfg(target_os = "linux")]
const PERMISSION: Option<&str> =
    Some("Setujui dua dialog izin GNOME: kendali jarak jauh lalu tangkap input.");
#[cfg(not(target_os = "linux"))]
const PERMISSION: Option<&str> = None;

#[cfg(windows)]
fn hostname() -> String {
    std::env::var("COMPUTERNAME")
        .ok()
        .and_then(|h| discovery::name(&h))
        .unwrap_or_else(|| "PC DeskRelay".into())
}

#[cfg(windows)]
fn lan_of(ip: Ipv4Addr) -> Option<(Ipv4Addr, u8)> {
    let prefix = crate::windows::lans().into_iter().find(|l| l.0 == ip)?.1;
    deskrelay::peer::lan(ip, prefix)
}

/// Satu dialog UAC membuka TCP dan UDP; aturan UDP dihapus setelah 90 detik (`peer::windows_script`).
#[cfg(windows)]
fn open(enabled: bool, ip: Ipv4Addr, _port: u16, _protos: &[&str]) -> Result<Guard> {
    if !enabled {
        return Ok(Guard(None));
    }
    let (_, prefix) = lan_of(ip).ok_or("IP ini bukan LAN privat.")?;
    crate::windows::firewall(ip, prefix).map(|c| Guard(Some(c)))
}

#[cfg(target_os = "linux")]
fn hostname() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .and_then(|h| discovery::name(&h))
        .unwrap_or_else(|| "PC DeskRelay".into())
}

#[cfg(target_os = "linux")]
/// Subnet dari `ip -o -4 addr`, hanya untuk IP yang dipilih di panel.
fn lan_of(ip: Ipv4Addr) -> Option<(Ipv4Addr, u8)> {
    let out = Command::new("ip")
        .args(["-o", "-4", "addr", "show", "up"])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|line| {
            let (addr, prefix) = line.split_whitespace().nth(3)?.split_once('/')?;
            (addr.parse::<Ipv4Addr>().ok()? == ip)
                .then(|| deskrelay::peer::lan(ip, prefix.parse().ok()?))
                .flatten()
        })
}

fn edge(name: &str) -> Option<Edge> {
    [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom]
        .into_iter()
        .find(|e| channel::edge_name(*e) == name)
}

fn refusal(r: Refusal) -> &'static str {
    match r {
        Refusal::Wrong => "Kode salah. Periksa enam angka di PC lain.",
        Refusal::Expired => "Kode kedaluwarsa. Minta kode baru.",
        Refusal::Limited => "Terlalu banyak percobaan. Tunggu satu menit.",
        Refusal::Busy => "PC itu sedang berpasangan dengan PC lain.",
    }
}

/// Aturan firewalld sementara (ADR-15, ADR-19). Sentinel `tail` mati bersama aplikasi atau saat operasi
/// selesai, dan unit sistem menghapus aturan saat sentinel berakhir.
struct Guard(Option<Child>);

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(target_os = "linux")]
fn open(enabled: bool, ip: Ipv4Addr, port: u16, protos: &[&str]) -> Result<Guard> {
    const DENIED: &str =
        "Firewall belum bisa dibuka. Setujui izin Ubuntu untuk port 8444 atau periksa jaringan.";
    if !enabled {
        return Ok(Guard(None));
    }
    let guard = Guard(Some(
        Command::new("tail")
            .args([&format!("--pid={}", std::process::id()), "-f", "/dev/null"])
            .stdin(Stdio::null())
            .spawn()
            .map_err(|_| DENIED)?,
    ));
    let script = crate::control::binary("scripts")?.join("h3/lan_firewall.py");
    let sentinel = guard.0.as_ref().map_or(0, Child::id).to_string();
    for proto in protos {
        let ok = Command::new("python3")
            .arg("-I")
            .arg(&script)
            .args([&ip.to_string(), &sentinel, &port.to_string(), "tail", proto])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            return Err(DENIED);
        }
    }
    Ok(guard)
}

/// Operasi yang baru dibatalkan bisa masih memegang port sampai thread-nya selesai. Coba sampai 2 detik.
fn retry<T>(bind: impl Fn() -> std::io::Result<T>) -> Option<T> {
    for _ in 0..20 {
        match bind() {
            Ok(v) => return Some(v),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                thread::sleep(Duration::from_millis(100))
            }
            Err(_) => return None,
        }
    }
    None
}

fn quiet(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    )
}

impl Share {
    pub fn new(port: u16, firewall: bool) -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                phase: "off",
                ..State::default()
            })),
            stop: Arc::new(AtomicBool::new(false)),
            port,
            firewall,
            // Tes dan desktop selain GNOME tidak boleh memicu dialog izin sungguhan.
            adapter: Arc::new(|_| Box::new(Null)),
        }
    }

    /// Batalkan operasi lama dan mulai yang baru dengan bendera stop sendiri.
    fn begin(&mut self, phase: &'static str) -> Arc<AtomicBool> {
        self.stop.store(true, Ordering::SeqCst);
        self.stop = Arc::new(AtomicBool::new(false));
        *self.state.lock().unwrap() = State {
            phase,
            ..State::default()
        };
        self.stop.clone()
    }

    pub fn run(&mut self, action: &str, args: &Value) -> Result<Value> {
        let ip = || {
            args["ip"]
                .as_str()
                .and_then(|v| v.parse::<Ipv4Addr>().ok())
                .ok_or("Pilih alamat LAN")
        };
        match action {
            "status" => {}
            "offer" => {
                let ip = ip()?;
                let edge = edge(args["edge"].as_str().unwrap_or_default()).ok_or("Pilih posisi")?;
                let lan = lan_of(ip).ok_or("Alamat bukan LAN privat")?;
                let code = channel::code().ok_or("Kode gagal dibuat")?;
                let stop = self.begin("preparing");
                let (state, port, fw) = (self.state.clone(), self.port, self.firewall);
                let make = self.adapter.clone();
                thread::spawn(move || owner(state, stop, ip, lan, edge, code, port, fw, make));
            }
            "search" => {
                let ip = ip()?;
                let lan = lan_of(ip).ok_or("Alamat bukan LAN privat")?;
                let stop = self.begin("searching");
                let (state, port, fw) = (self.state.clone(), self.port, self.firewall);
                thread::spawn(move || search(state, stop, ip, lan, port, fw));
            }
            "join" => {
                let addr: SocketAddrV4 = args["addr"]
                    .as_str()
                    .and_then(|v| v.parse().ok())
                    .ok_or("PC tidak valid")?;
                let code = args["code"]
                    .as_str()
                    .filter(|c| c.len() == 6 && c.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or("Kode harus enam angka")?
                    .to_owned();
                let found = std::mem::take(&mut self.state.lock().unwrap().found);
                let stop = self.begin("joining");
                self.state.lock().unwrap().found = found;
                let (state, make) = (self.state.clone(), self.adapter.clone());
                thread::spawn(move || join(state, stop, addr, code, make));
            }
            "decide" => {
                let ok = args["ok"].as_bool().ok_or("Keputusan tidak valid")?;
                let mut state = self.state.lock().unwrap();
                if state.phase != "approving" {
                    return Err("Tidak ada permintaan pairing");
                }
                state.local.get_or_insert(ok);
            }
            "close" => {
                self.begin("off");
            }
            _ => return Err("Tindakan tidak tersedia"),
        }
        Ok(self.view())
    }

    fn view(&self) -> Value {
        let s = self.state.lock().unwrap();
        let found: Vec<_> = s
            .found
            .iter()
            .map(|f| json!({"name": f.name, "addr": f.addr.to_string()}))
            .collect();
        json!({
            "phase": s.phase,
            "code": s.code.as_ref().filter(|_| s.phase == "offering"),
            "remaining": (s.phase == "offering").then(|| s.until.saturating_sub(now())),
            "found": found,
            "peer": s.peer,
            "edge": s.edge.map(channel::edge_name),
            "local": s.local,
            "remote": s.remote,
            "message": s.message,
        })
    }
}

impl Drop for Share {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn finish(state: &Shared, stop: &AtomicBool, message: &'static str) {
    if !stop.load(Ordering::SeqCst) {
        let mut s = state.lock().unwrap();
        *s = State {
            phase: "off",
            found: std::mem::take(&mut s.found),
            message: Some(message),
            ..State::default()
        };
    }
}

#[allow(clippy::too_many_arguments)]
fn owner(
    state: Shared,
    stop: Arc<AtomicBool>,
    ip: Ipv4Addr,
    lan: (Ipv4Addr, u8),
    edge: Edge,
    code: String,
    port: u16,
    firewall: bool,
    make: Factory,
) {
    let setup = (|| {
        let udp = retry(|| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)))
            .ok_or("Port UDP 8444 dipakai")?;
        let tcp = retry(|| TcpListener::bind((ip, port))).ok_or("Port TCP 8444 dipakai")?;
        let guard = open(firewall, ip, port, &["tcp", "udp"])?;
        udp.set_read_timeout(Some(Duration::from_millis(150)))
            .map_err(|_| "UDP gagal")?;
        tcp.set_nonblocking(true).map_err(|_| "TCP gagal")?;
        let config = channel::server_config().map_err(|_| "TLS gagal")?;
        Ok::<_, &'static str>((udp, tcp, guard, config))
    })();
    let (udp, tcp, _guard, config) = match setup {
        Ok(v) => v,
        Err(e) => return finish(&state, &stop, e),
    };
    let name = hostname();
    let mut responder = discovery::Responder::new(&name, lan);
    let mut pairing = Pairing::default();
    let start = now();
    pairing.offer(code.clone(), start);
    {
        let mut s = state.lock().unwrap();
        if stop.load(Ordering::SeqCst) {
            return;
        }
        s.phase = "offering";
        s.code = Some(code);
        s.until = start + 90;
        s.edge = Some(edge);
    }
    while !stop.load(Ordering::SeqCst) {
        let t = now();
        if t >= start + 90 {
            return finish(&state, &stop, "Kode kedaluwarsa tanpa PC tersambung.");
        }
        if let Some(r) = &mut responder {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64);
            let _ = discovery::serve(&udp, r, ms, true);
        }
        match tcp.accept() {
            Ok((stream, _)) => {
                if stream.set_nonblocking(false).is_err() {
                    continue;
                }
                match channel::accept(stream, config.clone(), &mut pairing, t, &name, edge) {
                    Ok((ch, joiner)) => {
                        // Penemuan selesai: socket UDP ditutup, aturan sesi tetap sampai pasangan berakhir.
                        drop(udp);
                        let link = pairing.link.take().expect("pasangan baru");
                        return session(&state, &stop, ch, link, joiner, &make);
                    }
                    Err(channel::Error::Refused(r)) => {
                        state.lock().unwrap().message = Some(refusal(r));
                    }
                    Err(_) => state.lock().unwrap().message = Some("Koneksi pairing gagal."),
                }
            }
            Err(e) if quiet(&e) => {}
            Err(_) => return finish(&state, &stop, "Listener TCP berhenti."),
        }
    }
}

fn search(
    state: Shared,
    stop: Arc<AtomicBool>,
    ip: Ipv4Addr,
    lan: (Ipv4Addr, u8),
    port: u16,
    firewall: bool,
) {
    let result = (|| {
        let udp =
            UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|_| "Port UDP 8444 dipakai")?;
        let _guard = open(firewall, ip, port, &["udp"])?;
        let nonce = channel::nonce().ok_or("RNG gagal")?;
        let target = SocketAddrV4::new(discovery::broadcast(lan).ip().to_owned(), port);
        discovery::search(&udp, target, &nonce, lan, Duration::from_secs(2))
            .map_err(|_| "Pencarian gagal")
    })();
    if stop.load(Ordering::SeqCst) {
        return;
    }
    let mut s = state.lock().unwrap();
    match result {
        Ok(found) if found.is_empty() => {
            s.phase = "off";
            s.message = Some(
                "Tidak ada PC yang menawarkan kode. Pastikan kode aktif di PC lain, keduanya di Wi-Fi yang sama dan isolasi klien atau Wi-Fi tamu tidak aktif.",
            );
        }
        Ok(found) => {
            s.phase = "found";
            s.found = found;
        }
        Err(e) => {
            s.phase = "off";
            s.message = Some(e);
        }
    }
}

fn join(state: Shared, stop: Arc<AtomicBool>, addr: SocketAddrV4, code: String, make: Factory) {
    let result = TcpStream::connect_timeout(&SocketAddr::V4(addr), Duration::from_secs(5))
        .map_err(|_| channel::Error::Protocol)
        .and_then(|tcp| channel::connect(tcp, channel::client_config()?, &code, &hostname()));
    match result {
        Ok((ch, owner, link)) => session(&state, &stop, ch, link, owner, &make),
        Err(e) => {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let mut s = state.lock().unwrap();
            s.phase = "found";
            s.message = Some(match e {
                channel::Error::Refused(r) => refusal(r),
                _ => "PC tidak bisa dihubungi. Periksa firewall dan jaringan.",
            });
        }
    }
}

/// Menunggu dua persetujuan lalu menjaga pasangan dengan ping. Setelah aktif, kedua PC bisa menjadi
/// pengirim (kursornya menyeberang) dan penerima. Putus, diam 3 detik, penolakan, tanpa keputusan
/// 90 detik, layar terkunci atau hotkey darurat melepas semua tombol dan input tetap di PC lokal.
fn session(
    state: &Shared,
    stop: &AtomicBool,
    mut ch: channel::Channel,
    mut link: Link,
    peer: String,
    make: &Factory,
) {
    {
        let mut s = state.lock().unwrap();
        if stop.load(Ordering::SeqCst) {
            return;
        }
        *s = State {
            phase: "approving",
            peer: Some(peer),
            edge: Some(link.edge),
            ..State::default()
        };
    }
    // ponytail: polling 2 ms menjaga latensi di bawah target 20 ms tanpa thread baca terpisah.
    if ch
        .stream()
        .set_read_timeout(Some(Duration::from_millis(2)))
        .is_err()
    {
        return finish(state, stop, "Koneksi putus.");
    }
    let started = Instant::now();
    let (mut heard, mut pinged, mut sent) = (Instant::now(), Instant::now(), false);
    let mut io: Option<(Box<dyn Adapter>, Sender, Receiver)> = None;
    let reason = 'session: loop {
        if stop.load(Ordering::SeqCst) {
            if let Some((adapter, sender, receiver)) = &mut io {
                release(adapter.as_mut(), sender, receiver, &mut ch);
            }
            let _ = ch.send(&json!({"t": "bye"}));
            return;
        }
        let local = state.lock().unwrap().local;
        if let (Some(ok), false) = (local, sent) {
            link.decide(ok);
            sent = true;
            if ch.send(&json!({"t": "decision", "ok": ok})).is_err() {
                break "Koneksi putus.";
            }
        }
        if pinged.elapsed() >= Duration::from_secs(1) {
            pinged = Instant::now();
            if ch.send(&json!({"t": "ping"})).is_err() {
                break "Koneksi putus.";
            }
        }
        if link.input_allowed() && io.is_none() {
            let adapter = make(link.edge);
            state.lock().unwrap().message = PERMISSION;
            let (w, h) = adapter.screen();
            if ch.send(&json!({"t": "screen", "w": w, "h": h})).is_err() {
                break "Koneksi putus.";
            }
            io = Some((adapter, Sender::new(link.edge, (w, h)), Receiver::default()));
        }
        if let Some((adapter, sender, receiver)) = &mut io {
            for event in adapter.poll() {
                let outs = match event {
                    // Satu arah dalam satu waktu: tepi lokal diabaikan selama PC lain mengendalikan PC ini.
                    Local::Cross { x, y } if !receiver.active() => {
                        let text = adapter.clipboard();
                        sender.cross(x, y, text.as_deref())
                    }
                    // GNOME sudah menangkap kursor di barrier; lepaskan lagi.
                    Local::Cross { .. } => vec![Out::Capture(false)],
                    Local::Notice(text) => {
                        state.lock().unwrap().message = Some(text);
                        vec![]
                    }
                    Local::Ready => {
                        state.lock().unwrap().message = None;
                        vec![]
                    }
                    Local::Failed(why) => {
                        release(adapter.as_mut(), sender, receiver, &mut ch);
                        break 'session why;
                    }
                    Local::Input(ev) => sender.input(ev),
                    Local::Locked => {
                        release(adapter.as_mut(), sender, receiver, &mut ch);
                        break 'session "Layar terkunci. Input kembali ke PC ini.";
                    }
                };
                if apply(adapter.as_mut(), outs, &mut ch).is_err() {
                    break 'session "Koneksi putus.";
                }
            }
        }
        loop {
            let msg = match ch.recv() {
                Ok(msg) => msg,
                Err(channel::Error::Io(e)) if quiet(&e) => break,
                // Penolakan yang baru diterima lebih jelas daripada putus sesudahnya.
                Err(_) if link.denied() => break 'session "Pairing ditolak.",
                Err(_) => break 'session "Koneksi putus.",
            };
            heard = Instant::now();
            match msg["t"].as_str() {
                Some("decision") => match msg["ok"].as_bool() {
                    Some(ok) => link.remote(ok),
                    None => break 'session "Pesan PC lain tidak valid.",
                },
                Some("bye") => break 'session "PC lain menutup pasangan.",
                Some("ping") => {}
                Some("screen") => {
                    if let Some((_, sender, _)) = &mut io {
                        sender.screen(&msg);
                    }
                }
                _ => {
                    let Some((adapter, _, receiver)) = &mut io else {
                        continue;
                    };
                    match receiver.apply(&msg) {
                        Applied::Inject(evs) => evs.into_iter().for_each(|ev| adapter.inject(ev)),
                        Applied::Left(evs) => {
                            evs.into_iter().for_each(|ev| adapter.inject(ev));
                            // Teks yang disalin di PC ini ikut kembali ke PC pengirim.
                            let back = adapter.clipboard();
                            if let Some(msg) = back.as_deref().and_then(deskrelay::peer::flow::clip)
                                && ch.send(&msg).is_err()
                            {
                                break 'session "Koneksi putus.";
                            }
                        }
                        Applied::Clipboard(text) => adapter.set_clipboard(&text),
                        Applied::Ignored => {}
                    }
                }
            }
        }
        if heard.elapsed() > SILENCE {
            break "Koneksi putus. Input tetap di PC ini.";
        }
        if link.denied() {
            break "Pairing ditolak.";
        }
        if !link.input_allowed() && started.elapsed() > APPROVAL {
            break "Persetujuan kedaluwarsa.";
        }
        let mut s = state.lock().unwrap();
        s.remote = link.remote_decision();
        s.phase = if link.input_allowed() {
            "active"
        } else {
            "approving"
        };
    };
    if let Some((adapter, sender, receiver)) = &mut io {
        release(adapter.as_mut(), sender, receiver, &mut ch);
    }
    finish(state, stop, reason);
}

fn apply(
    adapter: &mut dyn Adapter,
    outs: Vec<Out>,
    ch: &mut channel::Channel,
) -> std::result::Result<(), ()> {
    for out in outs {
        match out {
            Out::Send(msg) => ch.send(&msg).map_err(|_| ())?,
            Out::Capture(on) => adapter.capture(on),
        }
    }
    Ok(())
}

/// Lepaskan tombol di kedua arah. Pengiriman boleh gagal karena PC lain melepas sendiri saat putus.
fn release(
    adapter: &mut dyn Adapter,
    sender: &mut Sender,
    receiver: &mut Receiver,
    ch: &mut channel::Channel,
) {
    for out in sender.release() {
        match out {
            Out::Send(msg) => {
                let _ = ch.send(&msg);
            }
            Out::Capture(on) => adapter.capture(on),
        }
    }
    receiver
        .release()
        .into_iter()
        .for_each(|ev| adapter.inject(ev));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Port di bawah rentang ephemeral Linux agar tidak direbut port klien tes lain yang berjalan paralel.
    fn free_port() -> u16 {
        use std::sync::atomic::AtomicU16;
        static NEXT: AtomicU16 = AtomicU16::new(0);
        let base = 20_000 + (std::process::id() % 500) as u16 * 20;
        loop {
            let port = base + NEXT.fetch_add(1, Ordering::SeqCst) % 10_000;
            if TcpListener::bind(("127.0.0.1", port)).is_ok()
                && UdpSocket::bind(("0.0.0.0", port)).is_ok()
            {
                return port;
            }
        }
    }

    fn wait(share: &mut Share, phase: &str) -> Value {
        for _ in 0..100 {
            let v = share.run("status", &Value::Null).unwrap();
            if v["phase"] == phase {
                return v;
            }
            thread::sleep(Duration::from_millis(50));
        }
        panic!(
            "tidak mencapai {phase}: {}",
            share.run("status", &Value::Null).unwrap()
        );
    }

    /// `lan_of` membaca antarmuka nyata; uji panel memakai loopback lewat jalur internal.
    fn offer(share: &mut Share, edge: Edge) {
        let stop = share.begin("preparing");
        let (state, port, make) = (share.state.clone(), share.port, share.adapter.clone());
        let code = "012345".to_string();
        let lo = (Ipv4Addr::LOCALHOST, 32);
        thread::spawn(move || {
            owner(
                state,
                stop,
                Ipv4Addr::LOCALHOST,
                lo,
                edge,
                code,
                port,
                false,
                make,
            )
        });
    }

    fn pair() -> (Share, Share) {
        let port = free_port();
        let mut a = Share::new(port, false);
        offer(&mut a, Edge::Right);
        let v = wait(&mut a, "offering");
        assert_eq!(v["code"], "012345");
        let mut b = Share::new(port, false);
        let addr = format!("127.0.0.1:{port}");
        b.run("join", &json!({"addr": addr, "code": "012345"}))
            .unwrap();
        wait(&mut a, "approving");
        let v = wait(&mut b, "approving");
        assert_eq!(v["edge"], "left");
        (a, b)
    }

    #[test]
    fn approve_on_both_pcs_then_close() {
        let (mut a, mut b) = pair();
        a.run("decide", &json!({"ok": true})).unwrap();
        thread::sleep(Duration::from_millis(500));
        assert_eq!(b.run("status", &Value::Null).unwrap()["phase"], "approving");
        b.run("decide", &json!({"ok": true})).unwrap();
        wait(&mut a, "active");
        wait(&mut b, "active");
        b.run("close", &Value::Null).unwrap();
        let v = wait(&mut a, "off");
        assert_eq!(v["message"], "PC lain menutup pasangan.");
    }

    #[test]
    fn denial_on_either_pc_closes_both() {
        let (mut a, mut b) = pair();
        b.run("decide", &json!({"ok": false})).unwrap();
        assert_eq!(wait(&mut a, "off")["message"], "Pairing ditolak.");
        wait(&mut b, "off");
        assert!(a.run("decide", &json!({"ok": true})).is_err());
    }

    #[test]
    fn wrong_code_keeps_offer_open_and_reports() {
        let port = free_port();
        let mut a = Share::new(port, false);
        offer(&mut a, Edge::Top);
        wait(&mut a, "offering");
        let mut b = Share::new(port, false);
        let addr = format!("127.0.0.1:{port}");
        b.run("join", &json!({"addr": addr, "code": "999999"}))
            .unwrap();
        let v = wait(&mut b, "found");
        assert_eq!(v["message"], refusal(Refusal::Wrong));
        assert_eq!(a.run("status", &Value::Null).unwrap()["phase"], "offering");
        for bad in [
            json!({"addr": addr, "code": "12a456"}),
            json!({"addr": "x", "code": "123456"}),
        ] {
            assert!(b.run("join", &bad).is_err());
        }
    }

    #[test]
    fn app_exit_sends_bye() {
        let (mut a, b) = pair();
        drop(b);
        assert_eq!(wait(&mut a, "off")["message"], "PC lain menutup pasangan.");
    }

    #[test]
    fn silent_peer_drops_session() {
        let port = free_port();
        let mut a = Share::new(port, false);
        offer(&mut a, Edge::Left);
        wait(&mut a, "offering");
        let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let (_held, ..) =
            channel::connect(tcp, channel::client_config().unwrap(), "012345", "diam").unwrap();
        wait(&mut a, "approving");
        let v = wait(&mut a, "off");
        assert_eq!(v["message"], "Koneksi putus. Input tetap di PC ini.");
    }

    #[derive(Default)]
    struct Mock {
        events: std::collections::VecDeque<Local>,
        injected: Vec<Event>,
        captures: Vec<bool>,
        clipboard: Option<String>,
    }
    struct Fake(Arc<Mutex<Mock>>);
    impl Adapter for Fake {
        fn screen(&self) -> (f64, f64) {
            (1920.0, 1080.0)
        }
        fn poll(&mut self) -> Vec<Local> {
            self.0.lock().unwrap().events.drain(..).collect()
        }
        fn capture(&mut self, on: bool) {
            self.0.lock().unwrap().captures.push(on);
        }
        fn inject(&mut self, ev: Event) {
            self.0.lock().unwrap().injected.push(ev);
        }
        fn clipboard(&mut self) -> Option<String> {
            self.0.lock().unwrap().clipboard.clone()
        }
        fn set_clipboard(&mut self, text: &str) {
            self.0.lock().unwrap().clipboard = Some(text.into());
        }
    }
    use deskrelay::peer::flow::Event;

    fn fake(share: &mut Share) -> Arc<Mutex<Mock>> {
        let mock = Arc::new(Mutex::new(Mock::default()));
        let handle = mock.clone();
        share.adapter = Arc::new(move |_| Box::new(Fake(handle.clone())));
        mock
    }

    fn until(mock: &Arc<Mutex<Mock>>, what: &str, ok: impl Fn(&Mock) -> bool) {
        for _ in 0..200 {
            if ok(&mock.lock().unwrap()) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("{what}");
    }

    fn key(code: u32, down: bool) -> Event {
        Event::Key { code, down }
    }

    fn active_pair() -> (Share, Share, Arc<Mutex<Mock>>, Arc<Mutex<Mock>>) {
        let port = free_port();
        let mut a = Share::new(port, false);
        let ma = fake(&mut a);
        offer(&mut a, Edge::Right);
        wait(&mut a, "offering");
        let mut b = Share::new(port, false);
        let mb = fake(&mut b);
        b.run(
            "join",
            &json!({"addr": format!("127.0.0.1:{port}"), "code": "012345"}),
        )
        .unwrap();
        wait(&mut a, "approving");
        wait(&mut b, "approving");
        a.run("decide", &json!({"ok": true})).unwrap();
        b.run("decide", &json!({"ok": true})).unwrap();
        wait(&mut a, "active");
        wait(&mut b, "active");
        (a, b, ma, mb)
    }

    #[test]
    fn mouse_keyboard_and_clipboard_flow_both_ways() {
        let (_a, _b, ma, mb) = active_pair();
        {
            let mut a = ma.lock().unwrap();
            a.clipboard = Some("dari A".into());
            a.events.extend([
                Local::Cross {
                    x: 1919.0,
                    y: 540.0,
                },
                Local::Input(key(30, true)),
                Local::Input(Event::Motion { dx: 10.0, dy: 0.0 }),
            ]);
        }
        until(&mb, "B menerima input", |m| {
            m.injected.contains(&Event::Motion { dx: 10.0, dy: 0.0 })
        });
        {
            let b = mb.lock().unwrap();
            assert!(matches!(b.injected[0], Event::Warp { x, .. } if x == 0.0));
            assert_eq!(b.injected[1], key(30, true));
            assert_eq!(b.clipboard.as_deref(), Some("dari A"));
        }
        assert_eq!(ma.lock().unwrap().captures, [true]);
        mb.lock().unwrap().clipboard = Some("dari B".into());
        ma.lock()
            .unwrap()
            .events
            .push_back(Local::Input(Event::Motion { dx: -50.0, dy: 0.0 }));
        until(&ma, "A kembali dan menerima clipboard B", |m| {
            m.captures == [true, false] && m.clipboard.as_deref() == Some("dari B")
        });
        until(&mb, "B melepas tombol tertahan", |m| {
            m.injected.last() == Some(&key(30, false))
        });
    }

    #[test]
    fn lock_on_receiver_releases_locally() {
        let (_a, mut b, ma, mb) = active_pair();
        ma.lock().unwrap().events.extend([
            Local::Cross { x: 1919.0, y: 1.0 },
            Local::Input(key(42, true)),
        ]);
        until(&mb, "B menerima Shift", |m| {
            m.injected.contains(&key(42, true))
        });
        // Peringatan admin Windows tampil di panel tanpa memutus pasangan.
        mb.lock().unwrap().events.push_back(Local::Notice("admin"));
        let until_notice = Instant::now() + Duration::from_secs(3);
        while b.run("status", &Value::Null).unwrap()["message"] != "admin" {
            assert!(Instant::now() < until_notice, "peringatan tidak tampil");
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(b.run("status", &Value::Null).unwrap()["phase"], "active");
        mb.lock().unwrap().events.push_back(Local::Locked);
        let v = wait(&mut b, "off");
        assert_eq!(v["message"], "Layar terkunci. Input kembali ke PC ini.");
        assert_eq!(mb.lock().unwrap().injected.last(), Some(&key(42, false)));
        until(&ma, "A berhenti menangkap", |m| {
            m.captures.last() == Some(&false)
        });
    }

    #[test]
    fn network_loss_releases_held_keys_on_receiver() {
        let port = free_port();
        let mut b = Share::new(port, false);
        let mb = fake(&mut b);
        offer(&mut b, Edge::Left);
        wait(&mut b, "offering");
        let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let (mut raw, ..) =
            channel::connect(tcp, channel::client_config().unwrap(), "012345", "hilang").unwrap();
        wait(&mut b, "approving");
        b.run("decide", &json!({"ok": true})).unwrap();
        raw.send(&json!({"t": "decision", "ok": true})).unwrap();
        wait(&mut b, "active");
        for msg in [
            Event::Warp { x: 1.0, y: 1.0 },
            key(29, true),
            Event::Button {
                code: 0x110,
                down: true,
            },
        ] {
            raw.send(&msg.to_json()).unwrap();
        }
        until(&mb, "B menerima Ctrl dan klik", |m| m.injected.len() == 3);
        // PC pengirim diam tanpa bye: kabel dicabut atau Wi-Fi hilang.
        let v = wait(&mut b, "off");
        assert_eq!(v["message"], "Koneksi putus. Input tetap di PC ini.");
        let m = mb.lock().unwrap();
        assert_eq!(
            &m.injected[3..],
            [
                Event::Button {
                    code: 0x110,
                    down: false
                },
                key(29, false)
            ]
        );
    }

    #[test]
    fn cancel_then_offer_again_reuses_port() {
        let port = free_port();
        let mut a = Share::new(port, false);
        offer(&mut a, Edge::Right);
        wait(&mut a, "offering");
        a.run("close", &Value::Null).unwrap();
        offer(&mut a, Edge::Left);
        assert_eq!(wait(&mut a, "offering")["edge"], "left");
    }

    #[test]
    fn emergency_hotkey_returns_input() {
        let (_a, _b, ma, mb) = active_pair();
        let mut events = vec![
            Local::Cross { x: 1919.0, y: 9.0 },
            Local::Input(key(30, true)),
        ];
        events.extend(deskrelay::peer::flow::HOTKEY.map(|c| Local::Input(key(c, true))));
        ma.lock().unwrap().events.extend(events);
        until(&ma, "A kembali lokal", |m| m.captures == [true, false]);
        until(&mb, "B melepas semua", |m| {
            [30, 29, 42, 56]
                .iter()
                .all(|c| m.injected.contains(&key(*c, false)))
        });
        assert!(
            !mb.lock().unwrap().injected.contains(&key(125, true)),
            "tombol terakhir hotkey tidak diteruskan"
        );
    }
}
