//! Logika sesi Kendali Bersama (F16, LD-1602) tanpa adapter OS: pairing dua PC,
//! posisi layar dan rencana firewall. Jam dan kode acak diberikan pemanggil.
use std::net::Ipv4Addr;

#[cfg(feature = "peer")]
pub mod channel;
pub mod discovery;
pub mod flow;
pub mod keymap;

/// Port Kendali Bersama: TCP untuk sesi, UDP untuk penemuan (ADR-19).
pub const PORT: u16 = 8444;

/// Tepi layar lokal tempat PC lain berada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    pub fn opposite(self) -> Self {
        match self {
            Edge::Left => Edge::Right,
            Edge::Right => Edge::Left,
            Edge::Top => Edge::Bottom,
            Edge::Bottom => Edge::Top,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    Busy,
    Limited,
    Expired,
    Wrong,
}

/// Satu pasangan. Input hanya mengalir setelah kedua PC menyetujui.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Link {
    pub edge: Edge,
    local: Option<bool>,
    remote: Option<bool>,
}

impl Link {
    /// Sisi yang mengetik kode menerima tepi dari pemilik kode lalu membaliknya.
    pub fn join(host_edge: Edge) -> Self {
        Self {
            edge: host_edge.opposite(),
            local: None,
            remote: None,
        }
    }
    pub fn decide(&mut self, ok: bool) {
        self.local.get_or_insert(ok);
    }
    pub fn remote(&mut self, ok: bool) {
        self.remote.get_or_insert(ok);
    }
    pub fn input_allowed(&self) -> bool {
        self.local == Some(true) && self.remote == Some(true)
    }
    pub fn remote_decision(&self) -> Option<bool> {
        self.remote
    }
    pub fn denied(&self) -> bool {
        self.local == Some(false) || self.remote == Some(false)
    }
}

/// Sisi pemilik kode. Aturan kode mengikuti ADR-16: enam angka, 90 detik, lima percobaan per menit.
#[derive(Default)]
pub struct Pairing {
    invite: Option<(String, u64)>,
    window: u64,
    attempts: u8,
    pub link: Option<Link>,
}

impl Pairing {
    pub fn offer(&mut self, code: String, now: u64) -> bool {
        if self.link.is_some() || code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        self.invite = Some((code, now + 90));
        true
    }
    /// Satu percobaan pairing: periksa status dan kuota, lalu berikan kode aktif.
    /// Dipakai kanal SPAKE2 yang tidak pernah menerima kode sebagai teks.
    pub fn attempt(&mut self, now: u64) -> Result<String, Refusal> {
        if self.link.is_some() {
            return Err(Refusal::Busy);
        }
        if now >= self.window {
            self.window = now + 60;
            self.attempts = 0;
        }
        if self.attempts >= 5 {
            return Err(Refusal::Limited);
        }
        self.attempts += 1;
        let (code, deadline) = self.invite.as_ref().ok_or(Refusal::Expired)?;
        if now >= *deadline {
            self.invite = None;
            return Err(Refusal::Expired);
        }
        Ok(code.clone())
    }
    /// Kode terbukti cocok: hanguskan kode dan buka pasangan yang masih menunggu persetujuan.
    pub fn matched(&mut self, edge: Edge) {
        self.invite = None;
        self.link = Some(Link {
            edge,
            local: None,
            remote: None,
        });
    }
    pub fn claim(&mut self, code: &str, now: u64, edge: Edge) -> Result<(), Refusal> {
        if self.attempt(now)? != code {
            return Err(Refusal::Wrong);
        }
        self.matched(edge);
        Ok(())
    }
    /// Penolakan di salah satu PC atau putus koneksi menutup pasangan. Kode lama tidak hidup lagi.
    pub fn settle(&mut self) {
        if self.link.is_some_and(|l| l.denied()) {
            self.link = None;
        }
    }
    pub fn close(&mut self) {
        self.link = None;
        self.invite = None;
    }
    pub fn input_allowed(&self) -> bool {
        self.link.is_some_and(|l| l.input_allowed())
    }
}

/// Subnet RFC1918 dari IP dan prefix antarmuka yang dipilih. Selain itu ditolak.
pub fn lan(ip: Ipv4Addr, prefix: u8) -> Option<(Ipv4Addr, u8)> {
    let block = match ip.octets() {
        [10, ..] => 8,
        [172, b, ..] if (16..32).contains(&b) => 12,
        [192, 168, ..] => 16,
        _ => return None,
    };
    if !(block..=30).contains(&prefix) {
        return None;
    }
    let mask = u32::MAX << (32 - prefix);
    Some((Ipv4Addr::from(u32::from(ip) & mask), prefix))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proto {
    Tcp,
    Udp,
}

/// Argumen `netsh` untuk aturan masuk Windows Firewall selama satu sesi.
/// Aturan yang tertinggal karena listrik padam dihapus oleh hook uninstall (awalan `DeskRelay-`).
pub fn windows_rule(
    session: u64,
    ip: Ipv4Addr,
    prefix: u8,
    port: u16,
    proto: Proto,
) -> Option<(Vec<String>, Vec<String>)> {
    let (net, prefix) = lan(ip, prefix)?;
    let (tag, proto) = match proto {
        Proto::Tcp => ("tcp", "TCP"),
        Proto::Udp => ("udp", "UDP"),
    };
    let name = format!("name=DeskRelay-{session}-{tag}");
    let base = ["advfirewall", "firewall"].map(String::from);
    let add = [
        &base[..],
        &[
            "add".into(),
            "rule".into(),
            name.clone(),
            "dir=in".into(),
            "action=allow".into(),
            format!("protocol={proto}"),
            format!("localport={port}"),
            format!("localip={ip}"),
            format!("remoteip={net}/{prefix}"),
            "profile=private".into(),
        ],
    ]
    .concat();
    let remove = [&base[..], &["delete".into(), "rule".into(), name]].concat();
    Some((add, remove))
}

/// Skrip PowerShell untuk satu proses elevated (satu dialog UAC) yang setara unit sementara ADR-15:
/// tambah aturan TCP dan UDP, hapus UDP setelah jendela pairing 90 detik, lalu hapus TCP saat proses
/// sentinel berakhir. Sentinel ikut mati bersama aplikasi, jadi crash tetap membersihkan aturan.
pub fn windows_script(session: u64, ip: Ipv4Addr, prefix: u8, sentinel: u32) -> Option<String> {
    let (add_tcp, del_tcp) = windows_rule(session, ip, prefix, PORT, Proto::Tcp)?;
    let (add_udp, del_udp) = windows_rule(session, ip, prefix, PORT, Proto::Udp)?;
    // Argumen hanya berisi angka, IP dan nama tetap; tetap dikutip agar tidak pernah ditafsirkan.
    let call = |args: &[String]| {
        let quoted: Vec<_> = args.iter().map(|a| format!("'{a}'")).collect();
        format!("& netsh.exe {} | Out-Null", quoted.join(" "))
    };
    Some(
        [
            call(&add_tcp),
            "if ($LASTEXITCODE) { exit 1 }".into(),
            call(&add_udp),
            format!("if ($LASTEXITCODE) {{ {}; exit 1 }}", call(&del_tcp)),
            format!("Wait-Process -Id {sentinel} -Timeout 90 -ErrorAction SilentlyContinue"),
            call(&del_udp),
            format!("Wait-Process -Id {sentinel} -ErrorAction SilentlyContinue"),
            call(&del_tcp),
        ]
        .join("\n"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered() -> Pairing {
        let mut p = Pairing::default();
        assert!(p.offer("012345".into(), 100));
        p
    }

    #[test]
    fn both_sides_must_approve() {
        let mut host = offered();
        assert_eq!(host.claim("012345", 110, Edge::Right), Ok(()));
        let mut peer = Link::join(Edge::Right);
        assert_eq!(peer.edge, Edge::Left);
        assert!(!host.input_allowed());
        host.link.as_mut().unwrap().decide(true);
        assert!(!host.input_allowed());
        host.link.as_mut().unwrap().remote(true);
        peer.remote(true);
        assert!(host.input_allowed() && !peer.input_allowed());
        peer.decide(true);
        assert!(peer.input_allowed());
        assert_eq!(
            host.claim("012345", 111, Edge::Left),
            Err(Refusal::Busy),
            "kode sekali pakai"
        );
    }

    #[test]
    fn wrong_expired_and_denied_never_allow_input() {
        let mut p = offered();
        assert_eq!(p.claim("999999", 101, Edge::Left), Err(Refusal::Wrong));
        assert_eq!(p.claim("012345", 190, Edge::Left), Err(Refusal::Expired));
        assert_eq!(p.claim("012345", 191, Edge::Left), Err(Refusal::Expired));
        assert!(!p.input_allowed());

        for remote_ok in [true, false] {
            let mut p = offered();
            p.claim("012345", 101, Edge::Top).unwrap();
            let link = p.link.as_mut().unwrap();
            link.decide(remote_ok);
            link.remote(!remote_ok);
            link.decide(true); // keputusan pertama yang berlaku
            p.settle();
            assert!(p.link.is_none() && !p.input_allowed());
        }
    }

    #[test]
    fn quota_and_close() {
        let mut p = offered();
        for _ in 0..5 {
            assert_eq!(p.claim("000000", 110, Edge::Left), Err(Refusal::Wrong));
        }
        assert_eq!(p.claim("012345", 120, Edge::Left), Err(Refusal::Limited));
        assert_eq!(p.claim("012345", 170, Edge::Left), Ok(()));
        let link = p.link.as_mut().unwrap();
        link.decide(true);
        link.remote(true);
        assert!(p.input_allowed());
        p.close();
        assert!(!p.input_allowed() && !p.offer("12345".into(), 200));
    }

    #[test]
    fn firewall_only_for_private_lan() {
        assert_eq!(
            lan("192.168.5.11".parse().unwrap(), 24),
            Some(("192.168.5.0".parse().unwrap(), 24))
        );
        for (ip, prefix) in [
            ("8.8.8.8", 24),
            ("172.32.0.1", 16),
            ("10.1.2.3", 7),
            ("192.168.1.2", 31),
        ] {
            assert_eq!(lan(ip.parse().unwrap(), prefix), None, "{ip}/{prefix}");
        }
        let ip = "10.0.0.9".parse().unwrap();
        let (add, remove) = windows_rule(7, ip, 24, PORT, Proto::Tcp).unwrap();
        assert_eq!(
            add.join(" "),
            "advfirewall firewall add rule name=DeskRelay-7-tcp dir=in action=allow protocol=TCP localport=8444 localip=10.0.0.9 remoteip=10.0.0.0/24 profile=private"
        );
        assert_eq!(
            remove.join(" "),
            "advfirewall firewall delete rule name=DeskRelay-7-tcp"
        );
        let (add, remove) = windows_rule(7, ip, 24, PORT, Proto::Udp).unwrap();
        assert!(
            add.contains(&"protocol=UDP".into()) && remove.contains(&"name=DeskRelay-7-udp".into())
        );
        assert!(windows_rule(7, "1.1.1.1".parse().unwrap(), 24, PORT, Proto::Tcp).is_none());
        let script = windows_script(7, ip, 24, 4242).unwrap();
        let lines: Vec<_> = script.lines().collect();
        assert_eq!(lines.len(), 8);
        assert!(lines[0].starts_with(
            "& netsh.exe 'advfirewall' 'firewall' 'add' 'rule' 'name=DeskRelay-7-tcp'"
        ));
        assert!(lines[2].contains("'name=DeskRelay-7-udp'") && lines[2].contains("'protocol=UDP'"));
        assert!(lines[4].contains("-Id 4242 -Timeout 90"));
        assert!(lines[5].contains("'delete' 'rule' 'name=DeskRelay-7-udp'"));
        assert!(lines[7].contains("'delete' 'rule' 'name=DeskRelay-7-tcp'"));
        assert!(windows_script(7, "8.8.8.8".parse().unwrap(), 24, 1).is_none());
    }
}
