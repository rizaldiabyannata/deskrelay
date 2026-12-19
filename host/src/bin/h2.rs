use gst::prelude::*;
const SOURCE: &str = "appsrc name=raw is-live=true format=time do-timestamp=true max-buffers=2 max-bytes=0 leaky-type=downstream";
/// GStreamer 1.28 menambah `silent` dan `dropped` di appsrc. Versi lama (Ubuntu 24.04: 1.24) tetap
/// menyiarkan, hanya tanpa penghitung drop.
fn source() -> String {
    let silent = gst::ElementFactory::make("appsrc")
        .build()
        .is_ok_and(|e| e.has_property("silent"));
    if silent {
        format!("{SOURCE} silent=false")
    } else {
        SOURCE.into()
    }
}
fn dropped(src: &gst_app::AppSrc) -> Option<u64> {
    src.has_property("dropped")
        .then(|| src.property::<u64>("dropped"))
}
const VIDEO: &str = "videoconvert ! video/x-raw,format=I420 ! x264enc name=enc tune=zerolatency speed-preset=ultrafast bitrate=3000 key-int-max=120 bframes=0 ! video/x-h264,profile=constrained-baseline ! h264parse ! rtph264pay config-interval=-1 pt=96 aggregate-mode=zero-latency";
use gst_webrtc::{WebRTCSDPType, WebRTCSessionDescription as Description};
use std::{
    io::{self, BufRead, Read},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const SIZE: usize = 1280 * 720 * 3;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn offer(rtc: &gst::Element) -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let promise = gst::Promise::with_change_func(move |reply| {
        let offer = reply
            .ok()
            .flatten()
            .and_then(|r| r.get::<Description>("offer").ok());
        let _ = tx.send(offer);
    });
    rtc.emit_by_name::<()>("create-offer", &[&None::<gst::Structure>, &promise]);
    let desc = rx
        .recv_timeout(Duration::from_secs(4))?
        .ok_or("Offer gagal")?;
    rtc.emit_by_name::<()>("set-local-description", &[&desc, &None::<gst::Promise>]);
    for _ in 0..100 {
        if rtc.property::<gst_webrtc::WebRTCICEGatheringState>("ice-gathering-state")
            == gst_webrtc::WebRTCICEGatheringState::Complete
        {
            let local = rtc.property::<Description>("local-description");
            let sdp = local.sdp().as_text()?;
            if !sdp.contains("a=candidate:") {
                return Err("ICE lokal kosong".into());
            }
            println!("{}", serde_json::json!({"offer":sdp}));
            return Ok(());
        }
        thread::sleep(Duration::from_millis(40));
    }
    Err("Timeout ICE".into())
}

fn fail_at(stage: &str) -> Result<()> {
    if cfg!(debug_assertions) && std::env::var("DESKRELAY_TEST_FAIL").as_deref() == Ok(stage) {
        return Err(format!("injeksi {stage}").into());
    }
    Ok(())
}

fn stream(p: &gst::Pipeline, lan: Option<(String, String)>) -> Result<()> {
    let rtc = p.by_name("rtc").ok_or("webrtcbin")?;
    let ice = rtc.property::<gst::glib::Object>("ice-agent");
    let is_lan = lan.is_some();
    let address = lan.as_ref().map_or("127.0.0.1", |(ip, _)| ip.as_str());
    if !ice.emit_by_name::<bool>("add-local-ip-address", &[&address]) {
        return Err("ICE lokal gagal".into());
    }
    let src = p
        .by_name("raw")
        .unwrap()
        .downcast::<gst_app::AppSrc>()
        .unwrap();
    let (mut frames, mut child): (Box<dyn Read>, _) =
        if let Some(path) = lan.as_ref().and_then(|(_, r)| r.strip_prefix("gnome:")) {
            let socket = std::os::unix::net::UnixStream::connect(path)?;
            socket.set_read_timeout(Some(Duration::from_secs(3)))?;
            (Box::new(socket), None)
        } else {
            let mut capture = Command::new("python3");
            let scripts = deskrelay::scripts();
            if let Some((_, record)) = lan {
                capture
                    .arg(scripts.join("h3/output.py"))
                    .arg("capture")
                    .arg(record);
            } else {
                capture.arg(scripts.join("h2-capture.py"));
            }
            let mut child = capture
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()?;
            let frames = child.stdout.take().unwrap();
            (Box::new(frames), Some(child))
        };
    let result = (|| -> Result<()> {
        fail_at("capture")?;
        let pool = gst::BufferPool::new();
        let mut cfg = pool.config();
        cfg.set_params(None, SIZE as u32, 3, 6);
        pool.set_config(cfg)?;
        pool.set_active(true)?;
        fail_at("buffer")?;
        let (tx, rx) = mpsc::sync_channel(8);
        thread::spawn(move || {
            for line in io::stdin()
                .lock()
                .lines()
                .map_while(std::result::Result::ok)
            {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let bus = p.bus().unwrap();
        p.set_state(gst::State::Playing)?;
        let mut paused = false;
        let mut answered = false;
        let mut connected = false;
        let start = Instant::now();
        let mut n = 0u64;
        let mut max = 0;
        let mut sample = (start, 0);
        loop {
            let mut buf = pool.acquire_buffer(None)?;
            {
                let raw = buf.get_mut().unwrap();
                raw.set_offset(n);
                if let Err(e) = frames.read_exact(raw.map_writable()?.as_mut_slice()) {
                    if is_lan {
                        println!("source-lost");
                    }
                    return Err(e.into());
                }
            }
            while let Some(msg) = bus.pop() {
                if let gst::MessageView::Error(_) = msg.view() {
                    return Err("Pipeline media gagal".into());
                }
            }
            if !answered && start.elapsed() > Duration::from_secs(15) {
                return Err("Timeout jawaban".into());
            }
            match rx.try_recv() {
                Ok(line) if !answered => {
                    let sdp = serde_json::from_str::<String>(&line)?;
                    let answer = Description::new(
                        WebRTCSDPType::Answer,
                        gst_sdp::SDPMessage::parse_buffer(sdp.as_bytes())?,
                    );
                    rtc.emit_by_name::<()>(
                        "set-remote-description",
                        &[&answer, &None::<gst::Promise>],
                    );
                    answered = true;
                }
                Ok(line) if line == "stall" => paused = true,
                Ok(line) if line == "keyframe" => {
                    paused = false;
                    let event = gst_video::UpstreamForceKeyUnitEvent::builder()
                        .all_headers(true)
                        .build();
                    if !p
                        .by_name("enc")
                        .unwrap()
                        .static_pad("src")
                        .unwrap()
                        .send_event(event)
                    {
                        return Err("Permintaan keyframe gagal".into());
                    }
                    eprintln!("Permintaan keyframe diterima encoder");
                }
                Err(mpsc::TryRecvError::Disconnected) => break,
                Err(mpsc::TryRecvError::Empty) => (),
                _ => return Err("Kontrol tidak valid".into()),
            }
            if answered && is_lan {
                use gst_webrtc::WebRTCPeerConnectionState as State;
                match rtc.property::<State>("connection-state") {
                    State::Connected if !connected => {
                        connected = true;
                        println!("live");
                    }
                    State::Disconnected | State::Failed | State::Closed => {
                        println!("disconnected");
                        break;
                    }
                    _ => (),
                }
            }
            if paused {
                continue;
            }
            src.push_buffer(buf)?;
            fail_at("encoder")?;
            n += 1;
            if is_lan && sample.0.elapsed() >= Duration::from_secs(1) {
                let now = Instant::now();
                let fps = (n - sample.1) as f64 / (now - sample.0).as_secs_f64();
                let rss = std::fs::read_to_string("/proc/self/status")
                    .ok()
                    .and_then(|status| {
                        status.lines().find_map(|line| {
                            line.strip_prefix("VmRSS:")?
                                .split_whitespace()
                                .next()?
                                .parse::<u64>()
                                .ok()
                        })
                    });
                println!(
                    "sample {fps:.1} {} {max} {}",
                    dropped(&src).map_or("-".into(), |d| d.to_string()),
                    rss.unwrap_or_default()
                );
                sample = (now, n);
            }
            max = max.max(src.property::<u64>("current-level-buffers"));
            if n == 3 {
                offer(&rtc)?;
                fail_at("transport")?;
            }
        }
        eprintln!(
            "x264enc H.264 software 720p target=60 frame={n} maks={max} drop={}",
            dropped(&src).map_or("-".into(), |d| d.to_string())
        );
        Ok(())
    })();
    drop(frames);
    if let Some(child) = child.as_mut() {
        child.wait()?;
    }
    result
}
fn pipeline(video: &str) -> Result<gst::Pipeline> {
    let graph = format!(
        "{} ! video/x-raw,format=RGB,width=1280,height=720,framerate=60/1 ! \
         {video} ! application/x-rtp,media=video,encoding-name=H264,payload=96,clock-rate=90000 ! \
         webrtcbin name=rtc bundle-policy=max-bundle",
        source()
    );
    gst::parse::launch(&graph)?
        .downcast::<gst::Pipeline>()
        .map_err(|_| "Pipeline H2 tidak tersedia".into())
}

fn run() -> Result<()> {
    let lan = match (
        std::env::var("DESKRELAY_LAN"),
        std::env::var("DESKRELAY_OUTPUT"),
    ) {
        (Ok(ip), Ok(record)) if ip.parse::<std::net::Ipv4Addr>()?.is_private() => {
            Some((ip, record))
        }
        (Err(std::env::VarError::NotPresent), Err(std::env::VarError::NotPresent)) => None,
        _ => return Err("Konfigurasi sumber LAN tidak lengkap".into()),
    };
    let interfaces = std::fs::read_to_string("/proc/net/dev")?;
    if lan.is_none()
        && interfaces
            .lines()
            .skip(2)
            .any(|line| !line.trim_start().starts_with("lo:"))
    {
        return Err("H2 memerlukan jaringan khusus loopback".into());
    }
    gst::init()?;
    let pipeline = pipeline(VIDEO)?;
    let result = stream(&pipeline, lan);
    pipeline.set_state(gst::State::Null)?;
    result
}
fn main() -> std::process::ExitCode {
    use std::os::unix::fs::FileTypeExt;
    if !std::fs::metadata("/proc/self/fd/1").is_ok_and(|m| {
        m.file_type().is_socket()
            || (std::env::var_os("DESKRELAY_LAN").is_some() && m.file_type().is_fifo())
    }) {
        eprintln!("Jalankan melalui viewer lokal.");
        return std::process::ExitCode::FAILURE;
    }
    if let Err(e) = run() {
        eprintln!("Media: {e}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_queue_keeps_latest() {
        gst::init().unwrap();
        let src = gst::parse::launch(&source())
            .unwrap()
            .downcast::<gst_app::AppSrc>()
            .unwrap();
        for seq in 0..7u64 {
            let mut b = gst::Buffer::new();
            b.get_mut().unwrap().set_offset(seq);
            src.push_buffer(b).unwrap();
            assert!(src.property::<u64>("current-level-buffers") <= 2)
        }
        // Antrean leaky tetap diuji lewat current-level-buffers di semua versi.
        if let Some(n) = dropped(&src) {
            assert_eq!(n, 5);
        }
        let pipeline = gst::Pipeline::new();
        let sink = gst_app::AppSink::builder().sync(false).build();
        pipeline
            .add_many([src.upcast_ref::<gst::Element>(), sink.upcast_ref()])
            .unwrap();
        src.link(&sink).unwrap();
        pipeline.set_state(gst::State::Playing).unwrap();
        let actual: Vec<_> = (0..2)
            .map(|_| {
                sink.try_pull_sample(gst::ClockTime::SECOND)
                    .unwrap()
                    .buffer()
                    .unwrap()
                    .offset()
            })
            .collect();
        pipeline.set_state(gst::State::Null).unwrap();
        assert_eq!(actual, [5, 6]);
    }
    #[test]
    fn missing_encoder_fails_initialization() {
        gst::init().unwrap();
        assert!(pipeline(&VIDEO.replace("x264enc", "missingdeskrelayencoder")).is_err());
    }
    #[test]
    fn h264_profile() {
        gst::init().unwrap();
        let graph = format!(
            "videotestsrc num-buffers=3 ! video/x-raw,format=RGB,width=1280,height=720,framerate=60/1 ! \
             {VIDEO} ! appsink name=sink sync=false"
        );
        let p = gst::parse::launch(&graph)
            .unwrap()
            .downcast::<gst::Pipeline>()
            .unwrap();
        let sink = p
            .by_name("sink")
            .unwrap()
            .downcast::<gst_app::AppSink>()
            .unwrap();
        p.set_state(gst::State::Playing).unwrap();
        let sample = sink.try_pull_sample(gst::ClockTime::from_seconds(5));
        p.set_state(gst::State::Null).unwrap();
        let sample = sample.unwrap();
        let caps = sample.caps().unwrap().structure(0).unwrap();
        assert_eq!(caps.name().as_str(), "application/x-rtp");
        assert_eq!(caps.get::<String>("encoding-name").unwrap(), "H264");
    }
}
