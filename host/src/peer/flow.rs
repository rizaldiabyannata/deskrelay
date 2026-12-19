//! Alur input Kendali Bersama (F16, LD-1603) tanpa adapter OS. Adapter capture memberi event
//! dari perangkat fisik ke `Sender`; adapter emulasi menjalankan event dari `Receiver`.
//! Kode tombol memakai keycode evdev Linux sebagai format kabel. Isi event tidak pernah dicatat.
use super::Edge;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Teks clipboard maksimal (byte UTF-8) agar satu frame tetap di bawah `channel::BIG`.
pub const CLIP: usize = 60_000;
/// Hotkey darurat: Ctrl + Shift + Alt + Super kiri ditekan bersamaan, seperti Lan Mouse.
pub const HOTKEY: [u32; 4] = [29, 42, 56, 125];
const CODES: u32 = 0x300;
const DELTA: f64 = 10_000.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// Posisi absolut di layar penerima, hanya saat kursor masuk.
    Warp {
        x: f64,
        y: f64,
    },
    Motion {
        dx: f64,
        dy: f64,
    },
    Button {
        code: u32,
        down: bool,
    },
    Scroll {
        dx: f64,
        dy: f64,
    },
    Key {
        code: u32,
        down: bool,
    },
}

impl Event {
    pub fn to_json(self) -> Value {
        match self {
            Event::Warp { x, y } => json!({"t": "warp", "x": x, "y": y}),
            Event::Motion { dx, dy } => json!({"t": "move", "dx": dx, "dy": dy}),
            Event::Button { code, down } => json!({"t": "button", "code": code, "down": down}),
            Event::Scroll { dx, dy } => json!({"t": "scroll", "dx": dx, "dy": dy}),
            Event::Key { code, down } => json!({"t": "key", "code": code, "down": down}),
        }
    }

    /// Validasi di batas kepercayaan: kode di bawah 0x300, delta terbatas dan berhingga.
    pub fn from_json(msg: &Value) -> Option<Self> {
        let num = |k: &str| {
            msg[k]
                .as_f64()
                .filter(|v| v.is_finite() && v.abs() <= DELTA)
        };
        let code = || {
            msg["code"]
                .as_u64()
                .and_then(|c| u32::try_from(c).ok())
                .filter(|c| *c < CODES)
        };
        Some(match msg["t"].as_str()? {
            "warp" => Event::Warp {
                x: num("x").filter(|v| *v >= 0.0)?,
                y: num("y").filter(|v| *v >= 0.0)?,
            },
            "move" => Event::Motion {
                dx: num("dx")?,
                dy: num("dy")?,
            },
            "scroll" => Event::Scroll {
                dx: num("dx")?,
                dy: num("dy")?,
            },
            "button" => Event::Button {
                code: code()?,
                down: msg["down"].as_bool()?,
            },
            "key" => Event::Key {
                code: code()?,
                down: msg["down"].as_bool()?,
            },
            _ => return None,
        })
    }
}

/// Tombol dan klik yang sedang tertahan, untuk dilepas saat input kembali ke PC lokal.
#[derive(Default, Debug)]
pub struct Held {
    keys: BTreeSet<u32>,
    buttons: BTreeSet<u32>,
}

impl Held {
    fn track(&mut self, ev: Event) {
        match ev {
            Event::Key { code, down } => set(&mut self.keys, code, down),
            Event::Button { code, down } => set(&mut self.buttons, code, down),
            _ => {}
        }
    }
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.buttons.is_empty()
    }
    /// Event lepas untuk semua yang tertahan. Setelah ini `Held` kosong.
    pub fn release(&mut self) -> Vec<Event> {
        let keys = std::mem::take(&mut self.keys).into_iter();
        let buttons = std::mem::take(&mut self.buttons).into_iter();
        buttons
            .map(|code| Event::Button { code, down: false })
            .chain(keys.map(|code| Event::Key { code, down: false }))
            .collect()
    }
}

fn set(held: &mut BTreeSet<u32>, code: u32, down: bool) {
    if down {
        held.insert(code);
    } else {
        held.remove(&code);
    }
}

pub fn clip(text: &str) -> Option<Value> {
    (text.len() <= CLIP && !text.contains('\0')).then(|| json!({"t": "clip", "text": text}))
}

pub fn clip_text(msg: &Value) -> Option<&str> {
    (msg["t"] == "clip")
        .then(|| msg["text"].as_str())
        .flatten()
        .filter(|t| t.len() <= CLIP && !t.contains('\0'))
}

/// Yang harus dilakukan pemanggil setelah satu langkah `Sender`.
#[derive(Clone, PartialEq, Debug)]
pub enum Out {
    Send(Value),
    /// `true`: tangkap input lokal dan sembunyikan kursor. `false`: kembalikan input ke PC lokal.
    Capture(bool),
}

/// PC dengan mouse dan keyboard fisik.
pub struct Sender {
    edge: Edge,
    local: (f64, f64),
    remote: (f64, f64),
    pos: Option<(f64, f64)>,
    held: Held,
    combo: BTreeSet<u32>,
}

impl Sender {
    /// `edge`: sisi layar lokal tempat PC lain berada. Ukuran layar dalam piksel logis.
    pub fn new(edge: Edge, local: (f64, f64)) -> Self {
        Self {
            edge,
            local,
            remote: (1920.0, 1080.0),
            pos: None,
            held: Held::default(),
            combo: BTreeSet::new(),
        }
    }

    pub fn remote(&self) -> bool {
        self.pos.is_some()
    }

    /// Ukuran layar penerima dari pesan `screen`.
    pub fn screen(&mut self, msg: &Value) {
        let num = |k: &str| msg[k].as_f64().filter(|v| (1.0..=DELTA).contains(v));
        if let (Some(w), Some(h)) = (num("w"), num("h")) {
            self.remote = (w, h);
        }
    }

    /// Kursor lokal menyentuh tepi pasangan di (x, y). Teks clipboard lokal ikut terkirim.
    pub fn cross(&mut self, x: f64, y: f64, clipboard: Option<&str>) -> Vec<Out> {
        if self.pos.is_some() {
            return vec![];
        }
        let (lw, lh) = self.local;
        let (rw, rh) = self.remote;
        let fy = (y / lh).clamp(0.0, 1.0) * (rh - 1.0);
        let fx = (x / lw).clamp(0.0, 1.0) * (rw - 1.0);
        let pos = match self.edge {
            Edge::Right => (0.0, fy),
            Edge::Left => (rw - 1.0, fy),
            Edge::Bottom => (fx, 0.0),
            Edge::Top => (fx, rh - 1.0),
        };
        self.pos = Some(pos);
        let mut out = vec![Out::Capture(true)];
        out.extend(clipboard.and_then(clip).map(Out::Send));
        out.push(Out::Send(Event::Warp { x: pos.0, y: pos.1 }.to_json()));
        out
    }

    /// Event dari perangkat fisik selama input berada di PC lain.
    pub fn input(&mut self, ev: Event) -> Vec<Out> {
        let Some((x, y)) = self.pos else {
            return vec![];
        };
        if let Event::Key { code, down } = ev
            && HOTKEY.contains(&code)
        {
            set(&mut self.combo, code, down);
            if self.combo.len() == HOTKEY.len() {
                self.held.track(ev);
                return self.release();
            }
        }
        self.held.track(ev);
        let mut out = vec![Out::Send(ev.to_json())];
        if let Event::Motion { dx, dy } = ev {
            let (rw, rh) = self.remote;
            let (nx, ny) = (x + dx, y + dy);
            // Kembali hanya lewat tepi yang menghadap PC lokal, dan tidak saat menyeret.
            let back = match self.edge {
                Edge::Right => nx < 0.0,
                Edge::Left => nx > rw - 1.0,
                Edge::Bottom => ny < 0.0,
                Edge::Top => ny > rh - 1.0,
            };
            if back && self.held.buttons.is_empty() {
                out.pop();
                return self.release();
            }
            self.pos = Some((nx.clamp(0.0, rw - 1.0), ny.clamp(0.0, rh - 1.0)));
        }
        out
    }

    /// Putus, layar terkunci, hotkey darurat atau tepi balik: lepaskan semua dan kembalikan input.
    pub fn release(&mut self) -> Vec<Out> {
        self.combo.clear();
        if self.pos.take().is_none() {
            return vec![];
        }
        let mut out: Vec<_> = self
            .held
            .release()
            .into_iter()
            .map(|ev| Out::Send(ev.to_json()))
            .collect();
        out.push(Out::Send(json!({"t": "leave"})));
        out.push(Out::Capture(false));
        out
    }
}

/// PC yang menjalankan event dari PC lain.
#[derive(Default)]
pub struct Receiver {
    active: bool,
    held: Held,
}

/// Hasil satu pesan untuk `Receiver`.
#[derive(Debug, PartialEq)]
pub enum Applied {
    Inject(Vec<Event>),
    /// Input kembali ke PC lain. Event lepas sudah ada di `Inject` sebelumnya bila perlu.
    Left(Vec<Event>),
    Clipboard(String),
    Ignored,
}

impl Receiver {
    pub fn active(&self) -> bool {
        self.active
    }

    pub fn apply(&mut self, msg: &Value) -> Applied {
        if msg["t"] == "leave" {
            self.active = false;
            return Applied::Left(self.held.release());
        }
        if let Some(text) = clip_text(msg) {
            return Applied::Clipboard(text.to_owned());
        }
        let Some(ev) = Event::from_json(msg) else {
            return Applied::Ignored;
        };
        if matches!(ev, Event::Warp { .. }) {
            self.active = true;
        } else if !self.active {
            return Applied::Ignored;
        }
        self.held.track(ev);
        Applied::Inject(vec![ev])
    }

    /// Koneksi putus atau layar penerima terkunci: lepaskan semua yang tertahan.
    pub fn release(&mut self) -> Vec<Event> {
        self.active = false;
        self.held.release()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: u32, down: bool) -> Event {
        Event::Key { code, down }
    }

    fn sent(out: &[Out]) -> Vec<Value> {
        out.iter()
            .filter_map(|o| match o {
                Out::Send(v) => Some(v.clone()),
                _ => None,
            })
            .collect()
    }

    fn crossed() -> Sender {
        let mut s = Sender::new(Edge::Right, (1280.0, 720.0));
        s.screen(&json!({"t": "screen", "w": 1920, "h": 1080}));
        let out = s.cross(1279.0, 360.0, Some("halo"));
        assert_eq!(out[0], Out::Capture(true));
        assert_eq!(sent(&out)[0], json!({"t": "clip", "text": "halo"}));
        assert_eq!(
            Event::from_json(&sent(&out)[1]),
            Some(Event::Warp { x: 0.0, y: 539.5 })
        );
        s
    }

    #[test]
    fn cross_forward_and_return_by_facing_edge() {
        let mut s = crossed();
        assert!(
            s.remote() && s.cross(0.0, 0.0, None).is_empty(),
            "masuk sekali"
        );
        assert_eq!(
            sent(&s.input(Event::Motion { dx: 100.0, dy: 0.0 })).len(),
            1
        );
        assert_eq!(
            sent(&s.input(Event::Motion { dx: -50.0, dy: 0.0 })).len(),
            1
        );
        let out = s.input(Event::Motion { dx: -60.0, dy: 0.0 });
        assert_eq!(
            out,
            vec![Out::Send(json!({"t": "leave"})), Out::Capture(false)]
        );
        assert!(
            !s.remote() && s.input(key(30, true)).is_empty(),
            "lokal tidak meneruskan"
        );
    }

    #[test]
    fn far_edges_do_not_return_and_drag_keeps_focus() {
        let mut s = crossed();
        s.input(Event::Motion {
            dx: 5000.0,
            dy: 5000.0,
        });
        assert!(s.remote(), "tepi lain hanya membatasi kursor");
        s.input(Event::Motion {
            dx: -1919.0,
            dy: 0.0,
        });
        assert!(s.remote(), "tepat di tepi belum kembali");
        s.input(Event::Button {
            code: 0x110,
            down: true,
        });
        s.input(Event::Motion { dx: -10.0, dy: 0.0 });
        assert!(s.remote(), "menyeret tidak kembali");
        s.input(Event::Button {
            code: 0x110,
            down: false,
        });
        s.input(Event::Motion { dx: -10.0, dy: 0.0 });
        assert!(!s.remote());
    }

    #[test]
    fn hotkey_and_release_free_every_held_key() {
        let mut s = crossed();
        s.input(key(30, true));
        s.input(Event::Button {
            code: 0x111,
            down: true,
        });
        for code in &HOTKEY[..3] {
            assert!(s.remote());
            s.input(key(*code, true));
        }
        let out = s.input(key(HOTKEY[3], true));
        assert!(!s.remote() && out.last() == Some(&Out::Capture(false)));
        let ups: Vec<_> = sent(&out).iter().filter_map(Event::from_json).collect();
        assert!(ups.contains(&Event::Button {
            code: 0x111,
            down: false
        }));
        for code in [30, 29, 42, 56, 125] {
            assert!(ups.contains(&key(code, false)), "{code}");
        }
        assert!(s.release().is_empty(), "lepas dua kali aman");

        let mut s = crossed();
        s.input(key(30, true));
        let out = s.release();
        assert_eq!(sent(&out)[0], key(30, false).to_json());
    }

    #[test]
    fn receiver_injects_only_after_warp_and_releases_on_leave_or_loss() {
        let mut r = Receiver::default();
        assert_eq!(
            r.apply(&key(30, true).to_json()),
            Applied::Ignored,
            "belum masuk"
        );
        assert!(matches!(
            r.apply(&Event::Warp { x: 0.0, y: 5.0 }.to_json()),
            Applied::Inject(_)
        ));
        r.apply(&key(30, true).to_json());
        r.apply(
            &Event::Button {
                code: 0x110,
                down: true,
            }
            .to_json(),
        );
        assert_eq!(
            r.apply(&json!({"t": "leave"})),
            Applied::Left(vec![
                Event::Button {
                    code: 0x110,
                    down: false
                },
                key(30, false)
            ])
        );
        assert_eq!(r.apply(&key(31, true).to_json()), Applied::Ignored);

        r.apply(&Event::Warp { x: 1.0, y: 1.0 }.to_json());
        r.apply(&key(31, true).to_json());
        assert_eq!(r.release(), vec![key(31, false)]);
        assert!(!r.active() && r.release().is_empty());
    }

    #[test]
    fn hostile_messages_are_ignored() {
        let mut r = Receiver::default();
        r.apply(&Event::Warp { x: 0.0, y: 0.0 }.to_json());
        for bad in [
            json!({"t": "key", "code": 0x300, "down": true}),
            json!({"t": "key", "code": -1, "down": true}),
            json!({"t": "key", "code": 30}),
            json!({"t": "move", "dx": 1e9, "dy": 0}),
            json!({"t": "move", "dx": "1", "dy": 0}),
            json!({"t": "warp", "x": -1, "y": 0}),
            json!({"t": "exec", "cmd": "rm"}),
            json!({"t": "clip", "text": "a\u{0}b"}),
            json!({"t": "clip", "text": "a".repeat(CLIP + 1)}),
        ] {
            assert_eq!(r.apply(&bad), Applied::Ignored, "{bad}");
        }
        assert_eq!(
            r.apply(&json!({"t": "clip", "text": "salin"})),
            Applied::Clipboard("salin".into())
        );
        assert!(clip(&"a".repeat(CLIP + 1)).is_none() && clip("ok").is_some());
    }

    #[test]
    fn entry_point_per_edge() {
        for (edge, x, y, want) in [
            (Edge::Left, 0.0, 720.0, (1919.0, 1079.0)),
            (Edge::Bottom, 640.0, 719.0, (959.5, 0.0)),
            (Edge::Top, 1280.0, 0.0, (1919.0, 1079.0)),
        ] {
            let mut s = Sender::new(edge, (1280.0, 720.0));
            let warp = sent(&s.cross(x, y, None))[0].clone();
            assert_eq!(
                Event::from_json(&warp),
                Some(Event::Warp {
                    x: want.0,
                    y: want.1
                }),
                "{edge:?}"
            );
        }
    }
}
