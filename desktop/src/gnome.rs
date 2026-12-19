//! Adapter GNOME Wayland untuk Kendali Bersama (LD-1603), dengan ashpd dan reis (MIT).
//! - Tangkap: portal InputCapture dengan barrier di tepi pasangan. Event dibaca lewat libei (`reis`).
//! - Suntik: portal RemoteDesktop `Notify*` dengan keycode evdev.
//! - Clipboard teks: portal Clipboard pada sesi RemoteDesktop.
//! - Kunci layar: sinyal `org.gnome.ScreenSaver.ActiveChanged`.
//!
//! Setiap sesi memunculkan dua dialog izin GNOME. Event dan teks clipboard tidak pernah dicatat.
use crate::input::{Adapter, Local};
use ashpd::desktop::clipboard::{Clipboard, RequestClipboardOptions, SetSelectionOptions};
use ashpd::desktop::input_capture::{
    Barrier, BarrierID, Capabilities, CreateSessionOptions, InputCapture, ReleaseOptions,
};
use ashpd::desktop::remote_desktop::{
    DeviceType, KeyState, NotifyPointerAxisOptions, RemoteDesktop, SelectDevicesOptions,
};
use deskrelay::peer::Edge;
use deskrelay::peer::flow::{CLIP, Event};
use futures_util::StreamExt;
use reis::{ei, event::DeviceCapability, event::EiEvent};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex, mpsc};
use tokio::sync::mpsc as amsc;

const TEXT: &str = "text/plain;charset=utf-8";
const DENIED: &str = "Izin GNOME ditolak atau portal tidak tersedia. Input tetap di PC ini.";

/// Region monitor dari portal: (x, y, lebar, tinggi) dalam piksel logis.
type Region = (i32, i32, u32, u32);

/// Barrier hanya di tepi luar tata letak monitor pada sisi pasangan. Barrier di antara dua
/// monitor ditolak GNOME. Koordinat inklusif seperti spesifikasi portal.
pub fn barriers(regions: &[Region], edge: Edge) -> Vec<(i32, i32, i32, i32)> {
    let ((x0, y0), (x1, y1)) = bounds(regions);
    regions
        .iter()
        .filter_map(|&(x, y, w, h)| {
            let (w, h) = (w as i32, h as i32);
            match edge {
                Edge::Left if x == x0 => Some((x, y, x, y + h - 1)),
                Edge::Right if x + w == x1 => Some((x + w, y, x + w, y + h - 1)),
                Edge::Top if y == y0 => Some((x, y, x + w - 1, y)),
                Edge::Bottom if y + h == y1 => Some((x, y + h, x + w - 1, y + h)),
                _ => None,
            }
        })
        .collect()
}

/// Kotak pembatas semua monitor: (kiri-atas, kanan-bawah eksklusif).
pub fn bounds(regions: &[Region]) -> ((i32, i32), (i32, i32)) {
    let x0 = regions.iter().map(|r| r.0).min().unwrap_or(0);
    let y0 = regions.iter().map(|r| r.1).min().unwrap_or(0);
    let x1 = regions
        .iter()
        .map(|r| r.0 + r.2 as i32)
        .max()
        .unwrap_or(1920);
    let y1 = regions
        .iter()
        .map(|r| r.1 + r.3 as i32)
        .max()
        .unwrap_or(1080);
    ((x0, y0), (x1, y1))
}

/// Posisi kursor lokal saat input kembali: sedikit di dalam tepi pasangan, di baris saat masuk.
pub fn home(regions: &[Region], edge: Edge, at: (f64, f64)) -> (f64, f64) {
    let ((x0, y0), (x1, y1)) = bounds(regions);
    let (x0, y0, x1, y1) = (x0 as f64, y0 as f64, x1 as f64, y1 as f64);
    let (x, y) = (at.0.clamp(x0, x1 - 1.0), at.1.clamp(y0, y1 - 1.0));
    match edge {
        Edge::Left => (x0 + 2.0, y),
        Edge::Right => (x1 - 3.0, y),
        Edge::Top => (x, y0 + 2.0),
        Edge::Bottom => (x, y1 - 3.0),
    }
}

/// Scroll diskret libei bernilai 120 per takik; RemoteDesktop menerima piksel halus.
pub fn detents(discrete: i32) -> f64 {
    f64::from(discrete) / 120.0 * 15.0
}

enum Cmd {
    Capture(bool),
    Inject(Event),
    SetClip(String),
}

pub struct Gnome {
    cmd: amsc::UnboundedSender<Cmd>,
    events: mpsc::Receiver<Local>,
    screen: Arc<Mutex<(f64, f64)>>,
    clip: Arc<Mutex<Option<String>>>,
}

impl Gnome {
    /// Mulai thread portal tanpa memblokir loop sesi. `Local::Ready` atau `Local::Failed` menyusul.
    pub fn open(edge: Edge) -> Box<dyn Adapter> {
        let (cmd, rx) = amsc::unbounded_channel();
        let (tx, events) = mpsc::channel();
        let screen = Arc::new(Mutex::new((1920.0, 1080.0)));
        let clip = Arc::new(Mutex::new(None));
        let (s, c) = (screen.clone(), clip.clone());
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(_) => {
                    let _ = tx.send(Local::Failed(DENIED));
                    return;
                }
            };
            if rt.block_on(run(edge, rx, tx.clone(), s, c)).is_err() {
                let _ = tx.send(Local::Failed(DENIED));
            }
        });
        Box::new(Self {
            cmd,
            events,
            screen,
            clip,
        })
    }
}

impl Adapter for Gnome {
    fn screen(&self) -> (f64, f64) {
        *self.screen.lock().unwrap()
    }
    fn poll(&mut self) -> Vec<Local> {
        self.events.try_iter().collect()
    }
    fn capture(&mut self, on: bool) {
        let _ = self.cmd.send(Cmd::Capture(on));
    }
    fn inject(&mut self, ev: Event) {
        let _ = self.cmd.send(Cmd::Inject(ev));
    }
    fn clipboard(&mut self) -> Option<String> {
        self.clip.lock().unwrap().clone()
    }
    fn set_clipboard(&mut self, text: &str) {
        let _ = self.cmd.send(Cmd::SetClip(text.into()));
    }
}

fn region_list(zones: &ashpd::desktop::input_capture::Zones) -> Vec<Region> {
    zones
        .regions()
        .iter()
        .map(|r| (r.x_offset(), r.y_offset(), r.width(), r.height()))
        .collect()
}

fn read_text(fd: std::os::fd::OwnedFd) -> Option<String> {
    let mut buf = Vec::new();
    std::fs::File::from(fd)
        .take(CLIP as u64 + 1)
        .read_to_end(&mut buf)
        .ok()?;
    (buf.len() <= CLIP)
        .then(|| String::from_utf8(buf).ok())
        .flatten()
}

async fn run(
    edge: Edge,
    mut cmd: amsc::UnboundedReceiver<Cmd>,
    tx: mpsc::Sender<Local>,
    screen: Arc<Mutex<(f64, f64)>>,
    clip: Arc<Mutex<Option<String>>>,
) -> ashpd::Result<()> {
    // Penyuntik dan clipboard: dialog izin pertama.
    let remote = RemoteDesktop::new().await?;
    let rd = remote.create_session(Default::default()).await?;
    remote
        .select_devices(
            &rd,
            SelectDevicesOptions::default().set_devices(DeviceType::KEYBOARD | DeviceType::POINTER),
        )
        .await?
        .response()?;
    let clipboard = Clipboard::new().await?;
    clipboard
        .request(&rd, RequestClipboardOptions::default())
        .await?;
    let started = remote
        .start(&rd, None, Default::default())
        .await?
        .response()?;
    if !started
        .devices()
        .contains(DeviceType::KEYBOARD | DeviceType::POINTER)
    {
        let _ = tx.send(Local::Failed(DENIED));
        return Ok(());
    }

    // Penangkap: dialog izin kedua.
    let capture = InputCapture::new().await?;
    let (ic, _) = capture
        .create_session(
            None,
            CreateSessionOptions::default()
                .set_capabilities(Capabilities::KEYBOARD | Capabilities::POINTER),
        )
        .await?;
    let zones = capture.zones(&ic, Default::default()).await?.response()?;
    let regions = region_list(&zones);
    let ((x0, y0), (x1, y1)) = bounds(&regions);
    *screen.lock().unwrap() = (f64::from(x1 - x0), f64::from(y1 - y0));
    let wanted: Vec<_> = barriers(&regions, edge)
        .into_iter()
        .enumerate()
        .filter_map(|(n, pos)| Some(Barrier::new(BarrierID::new(n as u32 + 1)?, pos)))
        .collect();
    let placed = capture
        .set_pointer_barriers(&ic, &wanted, zones.zone_set(), Default::default())
        .await?
        .response()?;
    if wanted.is_empty() || placed.failed_barriers().len() == wanted.len() {
        let _ = tx.send(Local::Failed(
            "GNOME menolak tepi layar ini. Pilih sisi yang tidak bersebelahan dengan monitor lain.",
        ));
        return Ok(());
    }
    let fd = capture.connect_to_eis(&ic, Default::default()).await?;
    let context = ei::Context::new(std::os::unix::net::UnixStream::from(fd))
        .map_err(|_| ashpd::Error::NoResponse)?;
    let (_conn, mut ei_events) = context
        .handshake_tokio("deskrelay", ei::handshake::ContextType::Receiver)
        .await
        .map_err(|_| ashpd::Error::NoResponse)?;
    capture.enable(&ic, Default::default()).await?;

    let mut activated = Box::pin(capture.receive_activated().await?);
    let mut deactivated = Box::pin(capture.receive_deactivated().await?);
    let mut disabled = Box::pin(capture.receive_disabled().await?);
    let mut owner = Box::pin(
        clipboard
            .receive_selection_owner_changed::<RemoteDesktop>()
            .await?,
    );
    let mut transfer = Box::pin(
        clipboard
            .receive_selection_transfer::<RemoteDesktop>()
            .await?,
    );
    let bus = ashpd::zbus::Connection::session().await?;
    let saver = ashpd::zbus::Proxy::new(
        &bus,
        "org.gnome.ScreenSaver",
        "/org/gnome/ScreenSaver",
        "org.gnome.ScreenSaver",
    )
    .await?;
    let mut lock = Box::pin(saver.receive_signal("ActiveChanged").await?);
    let _ = tx.send(Local::Ready);

    let (mut active, mut ours, mut entry): (Option<u32>, Option<String>, (f64, f64)) =
        (None, None, (0.0, 0.0));
    loop {
        tokio::select! {
            Some(ev) = ei_events.next() => {
                let Ok(ev) = ev else { break };
                let out = match ev {
                    EiEvent::SeatAdded(seat) => {
                        seat.seat.bind_capabilities(
                            DeviceCapability::Pointer
                                | DeviceCapability::Keyboard
                                | DeviceCapability::Scroll
                                | DeviceCapability::Button,
                        );
                        let _ = context.flush();
                        None
                    }
                    _ if active.is_none() => None,
                    EiEvent::PointerMotion(m) => Some(Event::Motion { dx: m.dx.into(), dy: m.dy.into() }),
                    EiEvent::Button(b) => Some(Event::Button {
                        code: b.button,
                        down: b.state == ei::button::ButtonState::Press,
                    }),
                    EiEvent::ScrollDelta(s) => Some(Event::Scroll { dx: s.dx.into(), dy: s.dy.into() }),
                    EiEvent::ScrollDiscrete(s) => Some(Event::Scroll {
                        dx: detents(s.discrete_dx),
                        dy: detents(s.discrete_dy),
                    }),
                    EiEvent::KeyboardKey(k) => Some(Event::Key {
                        code: k.key,
                        down: k.state == ei::keyboard::KeyState::Press,
                    }),
                    EiEvent::Disconnected(_) => break,
                    _ => None,
                };
                if let Some(ev) = out {
                    let _ = tx.send(Local::Input(ev));
                }
            }
            Some(a) = activated.next() => {
                if let Some((x, y)) = a.cursor_position() {
                    entry = (f64::from(x), f64::from(y));
                    active = a.activation_id();
                    let _ = tx.send(Local::Cross { x: entry.0 - f64::from(x0), y: entry.1 - f64::from(y0) });
                }
            }
            Some(_) = deactivated.next() => {
                // GNOME mengakhiri capture sendiri: kunci layar, ganti VT atau dialog sistem.
                if active.take().is_some() {
                    let _ = tx.send(Local::Locked);
                }
            }
            Some(_) = disabled.next() => {
                let _ = tx.send(Local::Locked);
                break;
            }
            Some(msg) = lock.next() => {
                if msg.body().deserialize::<bool>().unwrap_or(true) {
                    let _ = tx.send(Local::Locked);
                }
            }
            Some((_, change)) = owner.next() => {
                if change.session_is_owner() != Some(true)
                    && change.mime_types().iter().any(|m| m == TEXT)
                    && let Ok(fd) = clipboard.selection_read(&rd, TEXT).await
                {
                    let fd = std::os::fd::OwnedFd::from(fd);
                    let text = tokio::task::spawn_blocking(move || read_text(fd)).await.ok().flatten();
                    *clip.lock().unwrap() = text;
                }
            }
            Some((_, mime, serial)) = transfer.next() => {
                let ok = match (&ours, mime == TEXT) {
                    (Some(text), true) => match clipboard.selection_write(&rd, serial).await {
                        Ok(fd) => {
                            let (fd, bytes) = (std::os::fd::OwnedFd::from(fd), text.clone().into_bytes());
                            tokio::task::spawn_blocking(move || std::fs::File::from(fd).write_all(&bytes).is_ok())
                                .await
                                .unwrap_or(false)
                        }
                        Err(_) => false,
                    },
                    _ => false,
                };
                let _ = clipboard.selection_write_done(&rd, serial, ok).await;
            }
            c = cmd.recv() => {
                let Some(c) = c else { break };
                match c {
                    Cmd::Capture(true) => {}
                    Cmd::Capture(false) => {
                        if let Some(id) = active.take() {
                            let (x, y) = home(&regions, edge, entry);
                            let _ = capture
                                .release(&ic, ReleaseOptions::default().set_activation_id(id).set_cursor_position((x, y)))
                                .await;
                        }
                    }
                    Cmd::Inject(ev) => {
                        let _ = match ev {
                            // ponytail: tanpa stream ScreenCast tidak ada gerak absolut; kursor masuk dari posisi terakhirnya.
                            Event::Warp { .. } => Ok(()),
                            Event::Motion { dx, dy } => remote.notify_pointer_motion(&rd, dx, dy, Default::default()).await,
                            Event::Button { code, down } => remote
                                .notify_pointer_button(&rd, code as i32, state(down), Default::default())
                                .await,
                            Event::Scroll { dx, dy } => remote
                                .notify_pointer_axis(&rd, dx, dy, NotifyPointerAxisOptions::default().set_finish(true))
                                .await,
                            Event::Key { code, down } => remote
                                .notify_keyboard_keycode(&rd, code as i32, state(down), Default::default())
                                .await,
                        };
                    }
                    Cmd::SetClip(text) => {
                        ours = Some(text);
                        let _ = clipboard
                            .set_selection(&rd, SetSelectionOptions::default().set_mime_types(&[TEXT]))
                            .await;
                    }
                }
            }
        }
    }
    let _ = tx.send(Local::Failed(
        "Portal GNOME berhenti. Input tetap di PC ini.",
    ));
    Ok(())
}

fn state(down: bool) -> KeyState {
    if down {
        KeyState::Pressed
    } else {
        KeyState::Released
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Dua monitor berdampingan: 1920 × 1080 di kiri, 1280 × 720 di kanan dengan atas sejajar.
    const DUAL: [Region; 2] = [(0, 0, 1920, 1080), (1920, 0, 1280, 720)];

    #[test]
    fn barriers_only_on_outer_edge() {
        assert_eq!(barriers(&DUAL, Edge::Right), [(3200, 0, 3200, 719)]);
        assert_eq!(barriers(&DUAL, Edge::Left), [(0, 0, 0, 1079)]);
        assert_eq!(
            barriers(&DUAL, Edge::Top),
            [(0, 0, 1919, 0), (1920, 0, 3199, 0)]
        );
        assert_eq!(barriers(&DUAL, Edge::Bottom), [(0, 1080, 1919, 1080)]);
        assert_eq!(bounds(&DUAL), ((0, 0), (3200, 1080)));
    }

    #[test]
    fn cursor_returns_inside_facing_edge() {
        assert_eq!(home(&DUAL, Edge::Right, (3200.0, 500.0)), (3197.0, 500.0));
        assert_eq!(home(&DUAL, Edge::Left, (0.0, 2000.0)), (2.0, 1079.0));
        assert_eq!(home(&DUAL, Edge::Bottom, (100.0, 1080.0)), (100.0, 1077.0));
        assert_eq!(detents(120), 15.0);
        assert_eq!(detents(-240), -30.0);
    }
}
