//! Penemuan PC lewat UDP 8444 selama jendela pairing (ADR-19). Hasilnya hanya petunjuk alamat;
//! autentikasi terjadi di kanal TCP 8444. Isi paket tidak pernah dicatat.
use super::PORT;
use serde_json::{Map, Value, json};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

pub const VERSION: &str = "deskrelay-peer/1";
const MAX: usize = 512;
const NAME: usize = 32;
const PER_SECOND: u8 = 10;

/// Subnet dari `peer::lan`.
pub type Lan = (Ipv4Addr, u8);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Found {
    pub name: String,
    pub addr: SocketAddrV4,
}

fn mask(prefix: u8) -> u32 {
    u32::MAX.checked_shl(32 - u32::from(prefix)).unwrap_or(0)
}

fn inside(from: SocketAddr, (net, prefix): Lan) -> Option<Ipv4Addr> {
    let SocketAddr::V4(from) = from else {
        return None;
    };
    (u32::from(*from.ip()) & mask(prefix) == u32::from(net)).then_some(*from.ip())
}

/// Alamat broadcast subnet pada port penemuan.
pub fn broadcast((net, prefix): Lan) -> SocketAddrV4 {
    SocketAddrV4::new(Ipv4Addr::from(u32::from(net) | !mask(prefix)), PORT)
}

fn hex(nonce: &[u8; 16]) -> String {
    nonce.iter().map(|b| format!("{b:02x}")).collect()
}

fn parse(packet: &[u8]) -> Option<Map<String, Value>> {
    if packet.len() > MAX {
        return None;
    }
    let Value::Object(obj) = serde_json::from_slice(packet).ok()? else {
        return None;
    };
    (obj.get("v")?.as_str()? == VERSION).then_some(obj)
}

/// Nama tampilan dari hostname: tanpa karakter kontrol, maksimal 32 karakter.
pub fn name(raw: &str) -> Option<String> {
    let clean: String = raw.chars().filter(|c| !c.is_control()).take(NAME).collect();
    let clean = clean.trim();
    (!clean.is_empty()).then(|| clean.to_string())
}

pub fn query(nonce: &[u8; 16]) -> Vec<u8> {
    json!({"v": VERSION, "q": hex(nonce)})
        .to_string()
        .into_bytes()
}

/// Sisi pemilik kode. Hanya menjawab saat kode aktif, dari subnet terpilih, maksimal 10 balasan per detik.
pub struct Responder {
    name: String,
    lan: Lan,
    second: u64,
    sent: u8,
}

impl Responder {
    pub fn new(hostname: &str, lan: Lan) -> Option<Self> {
        Some(Self {
            name: name(hostname)?,
            lan,
            second: 0,
            sent: 0,
        })
    }

    pub fn answer(
        &mut self,
        packet: &[u8],
        from: SocketAddr,
        now_ms: u64,
        active: bool,
    ) -> Option<Vec<u8>> {
        if !active {
            return None;
        }
        inside(from, self.lan)?;
        let obj = parse(packet)?;
        let q = obj.get("q")?.as_str()?;
        // Hanya query murni: balasan PC lain tidak dijawab agar tidak terjadi pantulan.
        if obj.len() != 2 || q.len() != 32 || !q.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let second = now_ms / 1000;
        if second != self.second {
            self.second = second;
            self.sent = 0;
        }
        if self.sent >= PER_SECOND {
            return None;
        }
        self.sent += 1;
        Some(
            json!({"v": VERSION, "q": q, "name": self.name, "port": PORT})
                .to_string()
                .into_bytes(),
        )
    }
}

/// Sisi pencari: terima balasan hanya untuk nonce sendiri dan dari subnet terpilih.
pub fn found(packet: &[u8], from: SocketAddr, nonce: &[u8; 16], lan: Lan) -> Option<Found> {
    let ip = inside(from, lan)?;
    let obj = parse(packet)?;
    if obj.get("q")?.as_str()? != hex(nonce) {
        return None;
    }
    let raw = obj.get("name")?.as_str()?;
    let port = u16::try_from(obj.get("port")?.as_u64()?).ok()?;
    if name(raw).as_deref() != Some(raw) || port < 1024 {
        return None;
    }
    Some(Found {
        name: raw.into(),
        addr: SocketAddrV4::new(ip, port),
    })
}

fn quiet(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

/// Adapter pencari: kirim satu query lalu kumpulkan balasan sampai `wait` habis.
pub fn search(
    socket: &UdpSocket,
    target: SocketAddrV4,
    nonce: &[u8; 16],
    lan: Lan,
    wait: Duration,
) -> io::Result<Vec<Found>> {
    socket.set_broadcast(true)?;
    socket.send_to(&query(nonce), target)?;
    let end = Instant::now() + wait;
    let mut out = Vec::new();
    let mut buf = [0u8; MAX + 1];
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(out);
        }
        socket.set_read_timeout(Some(left))?;
        match socket.recv_from(&mut buf) {
            Ok((n, from)) => {
                if let Some(f) = found(&buf[..n], from, nonce, lan).filter(|f| !out.contains(f)) {
                    out.push(f);
                }
            }
            Err(e) if quiet(&e) => return Ok(out),
            Err(e) => return Err(e),
        }
    }
}

/// Adapter pemilik kode: tangani satu paket. Batas tunggu diatur pemanggil lewat `set_read_timeout`.
pub fn serve(
    socket: &UdpSocket,
    responder: &mut Responder,
    now_ms: u64,
    active: bool,
) -> io::Result<()> {
    let mut buf = [0u8; MAX + 1];
    match socket.recv_from(&mut buf) {
        Ok((n, from)) => {
            if let Some(reply) = responder.answer(&buf[..n], from, now_ms, active) {
                socket.send_to(&reply, from)?;
            }
            Ok(())
        }
        Err(e) if quiet(&e) => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAN: Lan = (Ipv4Addr::new(192, 168, 5, 0), 24);
    const NONCE: [u8; 16] = [7; 16];

    fn from(ip: &str) -> SocketAddr {
        SocketAddr::new(ip.parse().unwrap(), PORT)
    }

    fn responder() -> Responder {
        Responder::new("studio-a", LAN).unwrap()
    }

    #[test]
    fn query_answer_found() {
        let reply = responder()
            .answer(&query(&NONCE), from("192.168.5.20"), 0, true)
            .unwrap();
        assert_eq!(
            found(&reply, from("192.168.5.11"), &NONCE, LAN),
            Some(Found {
                name: "studio-a".into(),
                addr: "192.168.5.11:8444".parse().unwrap()
            })
        );
        assert_eq!(broadcast(LAN), "192.168.5.255:8444".parse().unwrap());
        assert_eq!(
            broadcast((Ipv4Addr::new(10, 0, 0, 0), 8)),
            "10.255.255.255:8444".parse().unwrap()
        );
    }

    #[test]
    fn responder_stays_silent() {
        let q = query(&NONCE);
        let mut r = responder();
        assert!(
            r.answer(&q, from("192.168.5.20"), 0, false).is_none(),
            "kode tidak aktif"
        );
        assert!(
            r.answer(&q, from("192.168.6.20"), 0, true).is_none(),
            "luar subnet"
        );
        assert!(r.answer(&q, from("::1"), 0, true).is_none(), "IPv6");
        let reply = r.answer(&q, from("192.168.5.20"), 0, true).unwrap();
        for bad in [
            reply,
            br#"{"v":"deskrelay-peer/2","q":"07070707070707070707070707070707"}"#.to_vec(),
            br#"{"v":"deskrelay-peer/1","q":"zz"}"#.to_vec(),
            br#"["deskrelay-peer/1"]"#.to_vec(),
            b"\xff\xfe".to_vec(),
            [b' '; MAX + 1].to_vec(),
        ] {
            assert!(r.answer(&bad, from("192.168.5.20"), 0, true).is_none());
        }
    }

    #[test]
    fn ten_replies_per_second() {
        let (q, mut r) = (query(&NONCE), responder());
        let sent = (0..15)
            .filter(|_| r.answer(&q, from("192.168.5.20"), 1500, true).is_some())
            .count();
        assert_eq!(sent, 10);
        assert!(r.answer(&q, from("192.168.5.20"), 2000, true).is_some());
    }

    #[test]
    fn searcher_rejects_foreign_replies() {
        let ok = |name: &str, port: u64, q: &str| {
            json!({"v": VERSION, "q": q, "name": name, "port": port})
                .to_string()
                .into_bytes()
        };
        let q = hex(&NONCE);
        let peer = from("192.168.5.11");
        assert!(found(&ok("a", 8444, &q), peer, &NONCE, LAN).is_some());
        assert!(
            found(&ok("a", 8444, &hex(&[1; 16])), peer, &NONCE, LAN).is_none(),
            "nonce lain"
        );
        assert!(
            found(&ok("a", 8444, &q), from("10.0.0.2"), &NONCE, LAN).is_none(),
            "luar subnet"
        );
        assert!(
            found(&ok("a\u{1b}[2J", 8444, &q), peer, &NONCE, LAN).is_none(),
            "kontrol"
        );
        assert!(
            found(&ok(&"x".repeat(33), 8444, &q), peer, &NONCE, LAN).is_none(),
            "panjang"
        );
        for port in [0, 80, 70000] {
            assert!(
                found(&ok("a", port, &q), peer, &NONCE, LAN).is_none(),
                "port {port}"
            );
        }
        assert!(
            found(&query(&NONCE), peer, &NONCE, LAN).is_none(),
            "gema query sendiri"
        );
    }

    #[test]
    fn hostname_is_sanitized() {
        assert_eq!(name(" PC\n-Rizaldi "), Some("PC-Rizaldi".into()));
        assert_eq!(name(&"é".repeat(40)).unwrap().chars().count(), 32);
        assert!(name("\n\t ").is_none() && Responder::new("", LAN).is_none());
    }

    #[test]
    fn loopback_round_trip() {
        let lo: Lan = (Ipv4Addr::LOCALHOST, 32);
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        let SocketAddr::V4(target) = server.local_addr().unwrap() else {
            unreachable!()
        };
        let worker = std::thread::spawn(move || {
            let mut r = Responder::new("studio-a", lo).unwrap();
            for _ in 0..20 {
                serve(&server, &mut r, 0, true).unwrap();
            }
        });
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let hits = search(&client, target, &NONCE, lo, Duration::from_millis(300)).unwrap();
        worker.join().unwrap();
        assert_eq!(
            hits,
            [Found {
                name: "studio-a".into(),
                addr: "127.0.0.1:8444".parse().unwrap()
            }]
        );
    }
}
