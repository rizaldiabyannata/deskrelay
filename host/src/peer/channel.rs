//! Kanal sesi Kendali Bersama di TCP 8444 (ADR-19): TLS 1.3 dengan sertifikat sementara,
//! lalu SPAKE2 memakai kode 6 angka yang diikat ke TLS exporter. Kode tidak pernah dikirim,
//! sehingga perantara di LAN tidak bisa meneruskannya dan hanya mendapat satu tebakan online.
//! Isi frame tidak pernah dicatat.
use super::{Edge, Link, Pairing, Refusal, discovery};
use ring::hmac;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
#[allow(deprecated)]
use rustls::crypto::{CryptoProvider, ring::default_provider, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, ServerConfig, ServerConnection,
};
use rustls::{SignatureScheme, StreamOwned};
use serde_json::{Value, json};
use spake2::{Ed25519Group, Identity, Password, Spake2};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

const MAX: usize = 4096;
/// Batas frame sesi. Teks clipboard dibatasi di `flow`, sehingga frame tetap di bawah u16.
pub const BIG: usize = u16::MAX as usize;
const LABEL: &[u8] = b"EXPORTER-deskrelay-peer/1";
const JOINER: &[u8] = b"deskrelay-peer/1 joiner";
const OWNER: &[u8] = b"deskrelay-peer/1 owner";
/// Batas tiap langkah jabat tangan. Menunggu persetujuan pengguna diatur pemanggil lewat `stream()`.
pub const HANDSHAKE: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Tls(rustls::Error),
    Refused(Refusal),
    Protocol,
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}
impl From<rustls::Error> for Error {
    fn from(e: rustls::Error) -> Self {
        Error::Tls(e)
    }
}

trait Io: Read + Write + Send {}
impl<T: Read + Write + Send> Io for T {}

/// Stream TLS milik kanal, beserta socket yang benar-benar dibacanya.
trait Tls: Io {
    fn sock(&self) -> &TcpStream;
}
impl<C> Tls for StreamOwned<C, TcpStream>
where
    Self: Io,
{
    fn sock(&self) -> &TcpStream {
        &self.sock
    }
}

/// Kanal terautentikasi. Frame JSON dengan panjang u16, maksimal 4096 byte.
pub struct Channel {
    io: Box<dyn Tls>,
    buf: Vec<u8>,
}

impl Channel {
    pub fn send(&mut self, msg: &Value) -> Result<(), Error> {
        write_sized(&mut self.io, msg, BIG)
    }
    /// Frame sesi bisa melebihi satu rekaman TLS. Byte yang sudah dibaca disimpan di buffer,
    /// sehingga batas waktu baca (`WouldBlock`) tidak memotong frame.
    pub fn recv(&mut self) -> Result<Value, Error> {
        loop {
            if let [a, b, ..] = self.buf[..] {
                let end = 2 + usize::from(u16::from_be_bytes([a, b]));
                if self.buf.len() >= end {
                    let body: Vec<u8> = self.buf.drain(..end).skip(2).collect();
                    return parse(&body);
                }
            }
            let mut chunk = [0u8; 16384];
            let n = self.io.read(&mut chunk)?;
            if n == 0 {
                return Err(Error::Io(io::ErrorKind::UnexpectedEof.into()));
            }
            self.buf.extend_from_slice(&chunk[..n]);
        }
    }
    /// Socket yang dibaca TLS. Di Windows, opsi seperti batas waktu baca tidak berlaku bersama
    /// untuk salinan `try_clone`, jadi batas waktu harus dipasang di socket ini sendiri.
    pub fn stream(&self) -> &TcpStream {
        self.io.sock()
    }
}

fn write_frame(io: &mut dyn Io, msg: &Value) -> Result<(), Error> {
    write_sized(io, msg, MAX)
}

fn write_sized(io: &mut dyn Io, msg: &Value, max: usize) -> Result<(), Error> {
    let body = msg.to_string().into_bytes();
    let len = u16::try_from(body.len())
        .ok()
        .filter(|n| usize::from(*n) <= max)
        .ok_or(Error::Protocol)?;
    // Satu tulisan per frame. Frame kecil masuk satu rekaman TLS; frame besar dirakit oleh `Channel::recv`.
    io.write_all(&[&len.to_be_bytes()[..], &body].concat())?;
    Ok(io.flush()?)
}

/// Nonce penemuan dari RNG sistem.
pub fn nonce() -> Option<[u8; 16]> {
    use ring::rand::{SecureRandom, SystemRandom};
    let mut bytes = [0u8; 16];
    SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

/// Kode pairing enam angka dari RNG sistem, termasuk nol di depan dan tanpa bias modulo.
pub fn code() -> Option<String> {
    use ring::rand::{SecureRandom, SystemRandom};
    let rng = SystemRandom::new();
    loop {
        let mut bytes = [0u8; 4];
        rng.fill(&mut bytes).ok()?;
        let n = u32::from_le_bytes(bytes);
        if n < 4_294_000_000 {
            return Some(format!("{:06}", n % 1_000_000));
        }
    }
}

fn read_frame(io: &mut dyn Io) -> Result<Value, Error> {
    let mut len = [0u8; 2];
    io.read_exact(&mut len)?;
    let len = usize::from(u16::from_be_bytes(len));
    if len > MAX {
        return Err(Error::Protocol);
    }
    let mut body = vec![0u8; len];
    io.read_exact(&mut body)?;
    parse(&body)
}

fn parse(body: &[u8]) -> Result<Value, Error> {
    let msg: Value = serde_json::from_slice(body).map_err(|_| Error::Protocol)?;
    if msg.is_object() {
        Ok(msg)
    } else {
        Err(Error::Protocol)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || text.len() > 256 {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

fn field<'a>(msg: &'a Value, kind: &str, key: &str) -> Result<&'a str, Error> {
    if msg["t"] == "refused" {
        return Err(Error::Refused(refusal(msg["why"].as_str())));
    }
    (msg["t"] == kind)
        .then(|| msg[key].as_str())
        .flatten()
        .ok_or(Error::Protocol)
}

fn bytes(msg: &Value, kind: &str, key: &str) -> Result<Vec<u8>, Error> {
    unhex(field(msg, kind, key)?).ok_or(Error::Protocol)
}

fn refusal(why: Option<&str>) -> Refusal {
    match why {
        Some("busy") => Refusal::Busy,
        Some("limited") => Refusal::Limited,
        Some("expired") => Refusal::Expired,
        _ => Refusal::Wrong,
    }
}

fn why(r: Refusal) -> &'static str {
    match r {
        Refusal::Busy => "busy",
        Refusal::Limited => "limited",
        Refusal::Expired => "expired",
        Refusal::Wrong => "wrong",
    }
}

pub fn edge_name(edge: Edge) -> &'static str {
    match edge {
        Edge::Left => "left",
        Edge::Right => "right",
        Edge::Top => "top",
        Edge::Bottom => "bottom",
    }
}

fn edge(name: &str) -> Option<Edge> {
    [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom]
        .into_iter()
        .find(|e| edge_name(*e) == name)
}

fn mac(key: &[u8], role: &[u8], exporter: &[u8]) -> hmac::Tag {
    hmac::sign(
        &hmac::Key::new(hmac::HMAC_SHA256, key),
        &[role, exporter].concat(),
    )
}

fn proof(key: &[u8], role: &[u8], exporter: &[u8], sent: &[u8]) -> bool {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hmac::verify(&key, &[role, exporter].concat(), sent).is_ok()
}

fn peer_name(msg: &Value, kind: &str) -> Result<String, Error> {
    let raw = field(msg, kind, "name")?;
    discovery::name(raw)
        .filter(|n| n == raw)
        .ok_or(Error::Protocol)
}

// ponytail: ring tanpa pertukaran kunci pasca-kuantum. aws-lc-rs butuh toolchain C/cmake di Windows; ganti bila tersedia di CI.
#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(default_provider())
}

/// Konfigurasi pemilik kode dengan sertifikat sementara per proses. Tanpa berkas dan tanpa openssl.
pub fn server_config() -> Result<Arc<ServerConfig>, Error> {
    let cert = rcgen::generate_simple_self_signed(vec!["deskrelay-peer".into()])
        .map_err(|_| Error::Protocol)?;
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der()));
    Ok(Arc::new(
        ServerConfig::builder_with_provider(provider())
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_no_client_auth()
            .with_single_cert(vec![cert.cert.der().clone()], key)?,
    ))
}

/// Sertifikat tidak dipercaya; identitas dibuktikan oleh SPAKE2 yang terikat ke exporter.
/// Tanda tangan jabat tangan tetap diverifikasi supaya exporter milik pemegang kunci sertifikat.
#[derive(Debug)]
struct Bound(Arc<CryptoProvider>);

impl ServerCertVerifier for Bound {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::PeerIncompatible(
            rustls::PeerIncompatible::Tls12NotOffered,
        ))
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

pub fn client_config() -> Result<Arc<ClientConfig>, Error> {
    let provider = provider();
    Ok(Arc::new(
        ClientConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Bound(provider)))
            .with_no_client_auth(),
    ))
}

/// Sisi pemilik kode. Setiap koneksi menghabiskan satu percobaan kuota `Pairing`.
/// Berhasil berarti kode cocok dan `pairing.link` menunggu persetujuan kedua PC.
pub fn accept(
    tcp: TcpStream,
    config: Arc<ServerConfig>,
    pairing: &mut Pairing,
    now: u64,
    name: &str,
    edge: Edge,
) -> Result<(Channel, String), Error> {
    let name = discovery::name(name).ok_or(Error::Protocol)?;
    tcp.set_read_timeout(Some(HANDSHAKE))?;
    tcp.set_write_timeout(Some(HANDSHAKE))?;
    let mut tls = StreamOwned::new(ServerConnection::new(config)?, tcp);
    while tls.conn.is_handshaking() {
        tls.conn.complete_io(&mut tls.sock)?;
    }
    let exporter = tls.conn.export_keying_material([0u8; 32], LABEL, None)?;
    let theirs = bytes(&read_frame(&mut tls)?, "spake", "m")?;
    let code = match pairing.attempt(now) {
        Ok(code) => code,
        Err(r) => {
            write_frame(&mut tls, &json!({"t": "refused", "why": why(r)}))?;
            return Err(Error::Refused(r));
        }
    };
    let (state, ours) = Spake2::<Ed25519Group>::start_b(
        &Password::new(code.as_bytes()),
        &Identity::new(JOINER),
        &Identity::new(OWNER),
    );
    write_frame(&mut tls, &json!({"t": "spake", "m": hex(&ours)}))?;
    let key = state.finish(&theirs).map_err(|_| Error::Protocol)?;
    let sent = bytes(&read_frame(&mut tls)?, "confirm", "mac")?;
    if !proof(&key, JOINER, &exporter, &sent) {
        write_frame(&mut tls, &json!({"t": "refused", "why": "wrong"}))?;
        return Err(Error::Refused(Refusal::Wrong));
    }
    pairing.matched(edge);
    let tag = mac(&key, OWNER, &exporter);
    write_frame(
        &mut tls,
        &json!({"t": "confirm", "mac": hex(tag.as_ref()), "name": name, "edge": edge_name(edge)}),
    )?;
    let joiner = peer_name(&read_frame(&mut tls)?, "hello");
    if joiner.is_err() {
        pairing.close();
    }
    Ok((
        Channel {
            io: Box::new(tls),
            buf: Vec::new(),
        },
        joiner?,
    ))
}

/// Sisi yang mengetik kode. Mengembalikan nama pemilik dan `Link` dengan tepi berlawanan.
pub fn connect(
    tcp: TcpStream,
    config: Arc<ClientConfig>,
    code: &str,
    name: &str,
) -> Result<(Channel, String, Link), Error> {
    let name = discovery::name(name).ok_or(Error::Protocol)?;
    tcp.set_read_timeout(Some(HANDSHAKE))?;
    tcp.set_write_timeout(Some(HANDSHAKE))?;
    let server = ServerName::try_from("deskrelay-peer").map_err(|_| Error::Protocol)?;
    let mut tls = StreamOwned::new(ClientConnection::new(config, server)?, tcp);
    while tls.conn.is_handshaking() {
        tls.conn.complete_io(&mut tls.sock)?;
    }
    let exporter = tls.conn.export_keying_material([0u8; 32], LABEL, None)?;
    let (state, ours) = Spake2::<Ed25519Group>::start_a(
        &Password::new(code.as_bytes()),
        &Identity::new(JOINER),
        &Identity::new(OWNER),
    );
    write_frame(&mut tls, &json!({"t": "spake", "m": hex(&ours)}))?;
    let theirs = bytes(&read_frame(&mut tls)?, "spake", "m")?;
    let key = state.finish(&theirs).map_err(|_| Error::Protocol)?;
    let tag = mac(&key, JOINER, &exporter);
    write_frame(&mut tls, &json!({"t": "confirm", "mac": hex(tag.as_ref())}))?;
    let reply = read_frame(&mut tls)?;
    if !proof(&key, OWNER, &exporter, &bytes(&reply, "confirm", "mac")?) {
        return Err(Error::Refused(Refusal::Wrong));
    }
    let owner = peer_name(&reply, "confirm")?;
    let host_edge = edge(field(&reply, "confirm", "edge")?).ok_or(Error::Protocol)?;
    write_frame(&mut tls, &json!({"t": "hello", "name": name}))?;
    Ok((
        Channel {
            io: Box::new(tls),
            buf: Vec::new(),
        },
        owner,
        Link::join(host_edge),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    type Owner = (Result<(Channel, String), Error>, Pairing);

    fn owner(code: &str, now: u64) -> (u16, thread::JoinHandle<Owner>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut pairing = Pairing::default();
        assert!(pairing.offer(code.into(), 100));
        let config = server_config().unwrap();
        let worker = thread::spawn(move || {
            let (tcp, _) = listener.accept().unwrap();
            let out = accept(tcp, config, &mut pairing, now, "studio-a", Edge::Right);
            (out, pairing)
        });
        (port, worker)
    }

    fn join(port: u16, code: &str) -> Result<(Channel, String, Link), Error> {
        let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        connect(tcp, client_config().unwrap(), code, "render-b")
    }

    #[test]
    fn matching_code_pairs_and_still_needs_both_approvals() {
        let (port, worker) = owner("012345", 110);
        let (mut b, owner_name, mut link) = join(port, "012345").unwrap();
        let (a, mut pairing) = worker.join().unwrap();
        let (mut a, joiner_name) = a.unwrap();
        assert_eq!(
            (owner_name.as_str(), joiner_name.as_str()),
            ("studio-a", "render-b")
        );
        assert_eq!(link.edge, Edge::Left);
        assert!(!pairing.input_allowed() && !link.input_allowed());

        b.send(&json!({"t": "decision", "ok": true})).unwrap();
        a.send(&json!({"t": "decision", "ok": true})).unwrap();
        let theirs = a.recv().unwrap()["ok"].as_bool().unwrap();
        let ours = pairing.link.as_mut().unwrap();
        ours.remote(theirs);
        ours.decide(true);
        link.decide(true);
        link.remote(b.recv().unwrap()["ok"].as_bool().unwrap());
        assert!(pairing.input_allowed() && link.input_allowed());

        // Frame sesi lebih besar dari satu rekaman TLS tetap utuh walaupun dibaca dengan batas waktu 1 ms.
        let text = "ä".repeat(30_000);
        b.send(&json!({"t": "clip", "text": text})).unwrap();
        a.stream()
            .set_read_timeout(Some(Duration::from_millis(1)))
            .unwrap();
        let got = loop {
            match a.recv() {
                Ok(v) => break v,
                Err(Error::Io(e))
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) => {}
                Err(e) => panic!("{e:?}"),
            }
        };
        assert_eq!(got["text"].as_str().map(str::len), Some(60_000));
        assert!(matches!(
            a.send(&json!({"t": "x", "pad": "a".repeat(BIG)})),
            Err(Error::Protocol)
        ));
    }

    #[test]
    fn wrong_code_is_refused_on_both_sides_and_counted() {
        for attempt in 0..6 {
            let (port, worker) = owner("012345", 110);
            let joined = join(port, "999999");
            let (owned, pairing) = worker.join().unwrap();
            assert!(
                matches!(joined, Err(Error::Refused(Refusal::Wrong))),
                "{attempt}"
            );
            assert!(matches!(owned, Err(Error::Refused(Refusal::Wrong))));
            assert!(pairing.link.is_none() && !pairing.input_allowed());
        }
    }

    #[test]
    fn quota_expiry_and_busy_are_reported_before_spake() {
        let (port, worker) = owner("012345", 200);
        assert!(matches!(
            join(port, "012345"),
            Err(Error::Refused(Refusal::Expired))
        ));
        assert!(worker.join().unwrap().1.link.is_none());

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let config = server_config().unwrap();
        let worker = thread::spawn(move || {
            let mut pairing = Pairing::default();
            pairing.offer("012345".into(), 100);
            let mut last = None;
            for _ in 0..6 {
                let (tcp, _) = listener.accept().unwrap();
                last = Some(accept(
                    tcp,
                    config.clone(),
                    &mut pairing,
                    110,
                    "a",
                    Edge::Top,
                ));
            }
            last.unwrap().err()
        });
        for _ in 0..5 {
            assert!(matches!(
                join(port, "000000"),
                Err(Error::Refused(Refusal::Wrong))
            ));
        }
        assert!(matches!(
            join(port, "012345"),
            Err(Error::Refused(Refusal::Limited))
        ));
        assert!(matches!(
            worker.join().unwrap(),
            Some(Error::Refused(Refusal::Limited))
        ));
    }

    /// Perantara yang menutup TLS di kedua arah dan meneruskan frame apa adanya, termasuk kode yang benar.
    #[test]
    fn relay_without_code_cannot_pair() {
        let (owner_port, worker) = owner("012345", 110);
        let front = TcpListener::bind("127.0.0.1:0").unwrap();
        let front_port = front.local_addr().unwrap().port();
        let relay = thread::spawn(move || {
            let (tcp, _) = front.accept().unwrap();
            let mut victim = StreamOwned::new(
                ServerConnection::new(server_config().unwrap()).unwrap(),
                tcp,
            );
            let tcp = TcpStream::connect(("127.0.0.1", owner_port)).unwrap();
            let name = ServerName::try_from("deskrelay-peer").unwrap();
            let mut target = StreamOwned::new(
                ClientConnection::new(client_config().unwrap(), name).unwrap(),
                tcp,
            );
            for _ in 0..2 {
                let msg = read_frame(&mut victim).unwrap();
                write_frame(&mut target, &msg).unwrap();
                let msg = read_frame(&mut target).unwrap();
                write_frame(&mut victim, &msg).unwrap();
            }
        });
        let joined = join(front_port, "012345");
        let (owned, pairing) = worker.join().unwrap();
        relay.join().unwrap();
        assert!(matches!(joined, Err(Error::Refused(Refusal::Wrong))));
        assert!(matches!(owned, Err(Error::Refused(Refusal::Wrong))));
        assert!(pairing.link.is_none());
    }

    #[test]
    fn frames_are_bounded_and_typed() {
        struct Pipe(io::Cursor<Vec<u8>>);
        impl Read for Pipe {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.0.read(buf)
            }
        }
        impl Write for Pipe {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let frame = |body: &[u8]| {
            let mut v = (body.len() as u16).to_be_bytes().to_vec();
            v.extend_from_slice(body);
            Pipe(io::Cursor::new(v))
        };
        assert!(matches!(
            read_frame(&mut frame(&[b' '; MAX + 1])),
            Err(Error::Protocol)
        ));
        assert!(matches!(
            read_frame(&mut frame(b"[1]")),
            Err(Error::Protocol)
        ));
        assert!(matches!(read_frame(&mut frame(b"{")), Err(Error::Protocol)));
        assert!(read_frame(&mut frame(br#"{"t":"x"}"#)).is_ok());
        let big = json!({"t": "x", "pad": "a".repeat(MAX)});
        assert!(matches!(
            write_frame(&mut frame(b""), &big),
            Err(Error::Protocol)
        ));
        assert_eq!(unhex("0aff"), Some(vec![10, 255]));
        let codes: Vec<_> = (0..50).map(|_| code().unwrap()).collect();
        assert!(
            codes
                .iter()
                .all(|c| c.len() == 6 && c.bytes().all(|b| b.is_ascii_digit()))
        );
        assert!(codes.iter().any(|c| c != &codes[0]));
        assert!(unhex("0").is_none() && unhex("zz").is_none() && unhex("é0").is_none());
    }
}
