use super::*;
use axum::extract::ws::{Message, WebSocket};
use std::{process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt, sync::watch, time::timeout};

async fn send(ws: &mut WebSocket, value: &str) -> bool {
    matches!(
        timeout(Duration::from_secs(2), ws.send(Message::Text(value.into()))).await,
        Ok(Ok(()))
    )
}
// Kunci privat hanya hidup dalam tab yang disetujui. Setiap socket mendapat nonce baru.
async fn identify(ws: &mut WebSocket) -> Option<(String, Vec<u8>, Option<Vec<u8>>)> {
    use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};
    let mut nonce = [0u8; 32];
    getrandom::fill(&mut nonce).ok()?;
    if !send(ws, &serde_json::json!({"challenge":nonce}).to_string()).await {
        return None;
    }
    let Message::Text(msg) = timeout(Duration::from_secs(10), ws.recv())
        .await
        .ok()??
        .ok()?
    else {
        return None;
    };
    type Proof = (Vec<u8>, Vec<u8>);
    let (code, key, signature, device): (String, Vec<u8>, Vec<u8>, Option<Proof>) =
        serde_json::from_str(&msg).ok()?;
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &key)
        .verify(&nonce, &signature)
        .ok()?;
    // Bukti perangkat terikat ke kunci tab dan tantangan socket ini.
    let device = if let Some((public, sig)) = device {
        let payload = [nonce.as_slice(), key.as_slice()].concat();
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &public)
            .verify(&payload, &sig)
            .ok()?;
        Some(public)
    } else {
        None
    };
    Some((code, key, device))
}

pub async fn session(host: Arc<Host>, mut ws: WebSocket, peer: SocketAddr) {
    let Some((code, key, device)) = identify(&mut ws).await else {
        return;
    };
    let resume = code.is_empty();
    let (ticket, serial, busy) = {
        let mut gate = host.gate.lock().unwrap();
        let ticket = if resume {
            gate.resume(&key, boot_ms())
        } else {
            gate.request(&code, host.now(), device.filter(|_| host.desktop))
        };
        if ticket.is_some() {
            gate.peer = Some(peer);
        }
        if !resume && ticket.is_some() {
            println!("Permintaan {} dari {peer}", gate.serial);
        }
        (ticket, gate.serial, gate.busy())
    };
    let Some(mut phase) = ticket else {
        send(
            &mut ws,
            match (resume, busy) {
                (true, true) => "busy",
                (true, false) => "expired",
                _ => "invalid",
            },
        )
        .await;
        return;
    };
    let decision = if resume {
        Phase::Approved
    } else if send(&mut ws, "waiting").await {
        tokio::select! {
            _=phase.changed()=>*phase.borrow_and_update(),
            _=ws.recv()=>Phase::Denied,
            _=tokio::time::sleep(Duration::from_secs(60))=>Phase::Denied
        }
    } else {
        Phase::Denied
    };
    let status = match decision {
        Phase::Approved => {
            let known = {
                let mut gate = host.gate.lock().unwrap();
                gate.bind(key);
                gate.known()
            };
            if known && !resume {
                send(&mut ws, "remembered").await;
            }
            stream(&host, &mut ws, &mut phase, peer, serial).await
        }
        Phase::Revoked => "revoked",
        _ => "denied",
    };
    send(&mut ws, status).await;
    let parked = host
        .gate
        .lock()
        .unwrap()
        .finish(serial, status == "disconnected", boot_ms());
    println!("Pengiriman berhenti · {status}");
    if parked {
        println!("Parked · gangguan koneksi · output dipertahankan · stop atau recover");
    } else if matches!(status, "failed" | "lost") {
        println!("Gangguan media · periksa sumber dan encoder · undang atau recover");
    }
}

// ICE hanya menuju alamat privat viewer yang membuka kanal HTTPS.
// Kandidat mDNS tidak diteruskan. Chrome masih dapat memulai cek ICE.
fn answer(sdp: &str, peer: SocketAddr) -> Option<String> {
    if !sdp.contains("UDP/TLS/RTP/SAVPF") || !sdp.contains("a=fingerprint:") {
        return None;
    }
    let ip = peer.ip().to_string();
    let lines: Vec<_> = sdp
        .lines()
        .filter(|line| {
            if line.starts_with("a=candidate:") {
                let fields: Vec<_> = line.split_ascii_whitespace().collect();
                return fields.get(4) == Some(&ip.as_str()) && fields.get(7) == Some(&"host");
            }
            !line.starts_with("a=remote-candidates:")
        })
        .collect();
    Some(lines.join("\r\n") + "\r\n")
}
async fn stream(
    host: &Host,
    ws: &mut WebSocket,
    phase: &mut watch::Receiver<Phase>,
    peer: SocketAddr,
    serial: u64,
) -> &'static str {
    if !send(ws, "connecting").await || *phase.borrow() != Phase::Approved {
        return "revoked";
    }
    let Ok(exe) = std::env::current_exe() else {
        return "failed";
    };
    let Ok(mut media) = tokio::process::Command::new(exe.with_file_name("deskrelay-h2"))
        .env("DESKRELAY_LAN", host.addr.ip().to_string())
        .env("DESKRELAY_OUTPUT", &host.record)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
    else {
        return "failed";
    };
    let mut input = media.stdin.take().unwrap();
    let mut output = BufReader::new(media.stdout.take().unwrap()).lines();
    let mut answered = false;
    let mut live = false;
    let deadline = tokio::time::sleep(Duration::from_secs(25));
    tokio::pin!(deadline);
    let mut pulse = tokio::time::interval(Duration::from_secs(2));
    let mut last = boot_ms();
    let outcome = loop {
        tokio::select! {
            biased;
            _=phase.changed()=>break "revoked",
            _=&mut deadline,if !live=>break "disconnected",
            _=pulse.tick()=>{
                let gap = boot_ms().saturating_sub(last);
                if gap >= 120_000 {
                    host.gate.lock().unwrap().decide(Phase::Revoked);
                    println!("Waktu habis · output dipertahankan · undang atau deskrelay recover");
                    break "expired";
                }
                if gap > 6500 ||
                   !matches!(timeout(Duration::from_secs(1),ws.send(Message::Ping(Default::default()))).await,Ok(Ok(()))) {
                    break "disconnected";
                }
            },
            line=output.next_line()=>match line {
                Ok(Some(msg)) if msg=="disconnected"=>break "disconnected",
                Ok(Some(msg)) if msg=="live"=>{if !host.gate.lock().unwrap().live(serial,boot_ms()){break "revoked";}
                    live=true;println!("Siaran aktif");}
                Ok(Some(msg)) if msg.starts_with("sample ")=>{
                    let mut fields = msg[7..].split_whitespace();
                    // Drop "-" berarti GStreamer < 1.28 tanpa penghitung; sampel lain tetap dipakai.
                    if let (Some(fps),Some(dropped),Some(depth),Some(rss))=(
                        fields.next().and_then(|n| n.parse().ok()), fields.next().map(|n| n.parse().ok()),
                        fields.next().and_then(|n| n.parse().ok()), fields.next().and_then(|n| n.parse().ok())) {
                        host.gate.lock().unwrap().sample(serial,boot_ms(),fps,dropped,depth,rss);
                    }
                }
                Ok(Some(msg)) if msg=="source-lost"=>break "lost",
                Ok(Some(msg))=>if !send(ws,&msg).await{break "disconnected"},
                _=>break "failed",
            },
            incoming=ws.recv()=>{
                if matches!(incoming,Some(Ok(Message::Pong(_)))){last=boot_ms();continue;}
                let Some(Ok(Message::Text(msg)))=incoming else{break "disconnected"};
                let data=if !answered {
                    let Some(sdp)=answer(&msg,peer) else{break "failed"};
                    answered=true;
                    serde_json::Value::String(sdp).to_string()
                } else if msg=="keyframe" {String::from("keyframe")} else {break "failed"};
                if !matches!(timeout(Duration::from_secs(1),input.write_all(format!("{data}\n").as_bytes())).await,Ok(Ok(()))){break "failed";}
            }
        }
    };
    let _ = media.kill().await;
    outcome
}
