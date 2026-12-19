//! Adapter Windows 10/11 untuk Kendali Bersama (LD-1604). Hanya dibangun untuk target Windows.
//! - Tangkap: hook `WH_MOUSE_LL` dan `WH_KEYBOARD_LL`. Event hasil `SendInput` sendiri diabaikan.
//! - Suntik: `SendInput` dengan scancode dari `peer::keymap`.
//! - Clipboard teks: `arboard`.
//! - Kunci layar: desktop input bukan `Default` (Winlogon atau UAC).
//! - UIPI: jendela depan yang elevated memunculkan peringatan, karena Windows memblokir input ke sana.
//!
//! Event dan teks clipboard tidak pernah dicatat.
use crate::input::{Adapter, Local};
use deskrelay::peer::flow::{CLIP, Event};
use deskrelay::peer::{Edge, keymap};
use std::net::Ipv4Addr;
use std::process::{Child, Command};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses,
    IP_ADAPTER_ADDRESSES_LH,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, GetUserObjectInformationW, OpenInputDesktop, UOI_NAME,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentThreadId, GetExitCodeProcess, OpenProcess, OpenProcessToken,
    PROCESS_QUERY_LIMITED_INFORMATION, WaitForSingleObject,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN,
    MOUSEEVENTF_XUP, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, GetSystemMetrics,
    GetWindowThreadProcessId, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED,
    LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PostThreadMessageW, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_HIDE, SetCursorPos,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN,
    WM_XBUTTONDOWN, WM_XBUTTONUP,
};

const ADMIN: &str = "Jendela aktif di PC ini berjalan sebagai administrator. Windows memblokir mouse dan keyboard dari DeskRelay ke jendela itu.";

/// Kotak layar virtual Windows: (kiri, atas, lebar, tinggi).
fn desktop() -> (i32, i32, i32, i32) {
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
        )
    }
}

/// IPv4 privat yang aktif beserta prefix, utama lebih dulu.
pub fn lans() -> Vec<(Ipv4Addr, u8)> {
    const OVERFLOW: u32 = 111; // ERROR_BUFFER_OVERFLOW: `size` berisi ukuran yang dibutuhkan
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size = 16 * 1024u32;
    let mut buf = Vec::new();
    for _ in 0..3 {
        buf = vec![0u64; size.div_ceil(8) as usize];
        let ok = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_INET),
                flags,
                std::ptr::null(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        match ok {
            0 => break,
            OVERFLOW => continue,
            _ => return vec![],
        }
    }
    let mut out = Vec::new();
    let mut node = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
    while let Some(adapter) = unsafe { node.as_ref() } {
        if adapter.OperStatus == IfOperStatusUp {
            let mut addr = adapter.FirstUnicastAddress;
            while let Some(unicast) = unsafe { addr.as_ref() } {
                let sock = unicast.Address.lpSockaddr.cast::<SOCKADDR_IN>();
                if let Some(sin) = unsafe { sock.as_ref() } {
                    let ip = Ipv4Addr::from(u32::from_be(unsafe { sin.sin_addr.S_un.S_addr }));
                    if let Some(lan) = deskrelay::peer::lan(ip, unicast.OnLinkPrefixLength) {
                        out.push((ip, lan.1));
                    }
                }
                addr = unicast.Next;
            }
        }
        node = adapter.Next;
    }
    out
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Buka TCP dan UDP 8444 untuk satu subnet lewat satu dialog UAC (`peer::windows_script`).
/// Sentinel mati bersama aplikasi atau saat `Child` dibunuh; skrip elevated lalu menghapus aturan.
/// ponytail: pencarian (sisi B) ikut membuka TCP selama 2 detik pencarian; cukup sempit, tetapi bisa dipisah.
pub fn firewall(ip: Ipv4Addr, prefix: u8) -> Result<Child, &'static str> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use std::os::windows::process::CommandExt;
    const DENIED: &str =
        "Izin admin Windows ditolak. Firewall tidak dibuka dan pasangan tidak dimulai.";
    const HIDDEN: u32 = 0x0800_0000; // CREATE_NO_WINDOW
    let sentinel = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Wait-Process -Id {}", std::process::id()),
        ])
        .creation_flags(HIDDEN)
        .spawn()
        .map_err(|_| DENIED)?;
    let session = u64::from(sentinel.id());
    let script =
        deskrelay::peer::windows_script(session, ip, prefix, sentinel.id()).ok_or(DENIED)?;
    let encoded = STANDARD.encode(
        script
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let (verb, file) = (wide("runas"), wide("powershell.exe"));
    let params = wide(&format!(
        "-NoProfile -WindowStyle Hidden -EncodedCommand {encoded}"
    ));
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.nShow = SW_HIDE;
    let mut guard = sentinel;
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        let _ = guard.kill();
        return Err(DENIED);
    }
    let rule = format!("name=DeskRelay-{session}-tcp");
    let until = Instant::now() + Duration::from_secs(30);
    let ok = loop {
        let shown = Command::new("netsh")
            .args(["advfirewall", "firewall", "show", "rule", &rule])
            .creation_flags(HIDDEN)
            .output()
            .is_ok_and(|o| o.status.success());
        let mut code = 0u32;
        let ended = unsafe { WaitForSingleObject(info.hProcess, 0) } == 0
            && unsafe { GetExitCodeProcess(info.hProcess, &mut code) } != 0;
        if shown || (ended && code != 0) || Instant::now() > until {
            break shown;
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    unsafe { CloseHandle(info.hProcess) };
    if ok {
        Ok(guard)
    } else {
        let _ = guard.kill();
        Err(DENIED)
    }
}

struct Hook {
    tx: mpsc::Sender<Local>,
    edge: Edge,
    captured: bool,
    anchor: (i32, i32),
    entry: (i32, i32),
}

static HOOK: Mutex<Option<Hook>> = Mutex::new(None);

fn at_edge(edge: Edge, (x, y): (i32, i32), (l, t, w, h): (i32, i32, i32, i32)) -> bool {
    match edge {
        Edge::Left => x <= l,
        Edge::Right => x >= l + w - 1,
        Edge::Top => y <= t,
        Edge::Bottom => y >= t + h - 1,
    }
}

fn button(msg: u32, data: u32) -> Option<Event> {
    let x = if (data >> 16) == 1 { 0x113 } else { 0x114 };
    let (code, down) = match msg {
        WM_LBUTTONDOWN => (0x110, true),
        WM_LBUTTONUP => (0x110, false),
        WM_RBUTTONDOWN => (0x111, true),
        WM_RBUTTONUP => (0x111, false),
        WM_MBUTTONDOWN => (0x112, true),
        WM_MBUTTONUP => (0x112, false),
        WM_XBUTTONDOWN => (x, true),
        WM_XBUTTONUP => (x, false),
        _ => return None,
    };
    Some(Event::Button { code, down })
}

unsafe extern "system" fn mouse(code: i32, w: usize, l: isize) -> isize {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0
            && let Ok(mut slot) = HOOK.lock()
            && let Some(h) = slot.as_mut()
        {
            let msg = w as u32;
            let pt = (info.pt.x, info.pt.y);
            if !h.captured {
                let screen = desktop();
                if msg == WM_MOUSEMOVE && at_edge(h.edge, pt, screen) {
                    h.captured = true;
                    h.entry = pt;
                    h.anchor = (screen.0 + screen.2 / 2, screen.1 + screen.3 / 2);
                    unsafe { SetCursorPos(h.anchor.0, h.anchor.1) };
                    let _ = h.tx.send(Local::Cross {
                        x: f64::from(pt.0 - screen.0),
                        y: f64::from(pt.1 - screen.1),
                    });
                    return 1;
                }
            } else {
                // Kursor diparkir di tengah; gerak dihitung dari selisih dan event ditelan.
                // ponytail: kursor lokal tetap terlihat di tengah selama input di PC lain.
                let delta = f64::from((info.mouseData >> 16) as u16 as i16) / 120.0 * 15.0;
                let ev = match msg {
                    WM_MOUSEMOVE => Some(Event::Motion {
                        dx: f64::from(pt.0 - h.anchor.0),
                        dy: f64::from(pt.1 - h.anchor.1),
                    })
                    .filter(|e| *e != Event::Motion { dx: 0.0, dy: 0.0 }),
                    WM_MOUSEWHEEL => Some(Event::Scroll {
                        dx: 0.0,
                        dy: -delta,
                    }),
                    WM_MOUSEHWHEEL => Some(Event::Scroll { dx: delta, dy: 0.0 }),
                    _ => button(msg, info.mouseData),
                };
                if let Some(ev) = ev {
                    let _ = h.tx.send(Local::Input(ev));
                }
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) }
}

unsafe extern "system" fn keyboard(code: i32, w: usize, l: isize) -> isize {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
        if info.flags & LLKHF_INJECTED == 0
            && let Ok(slot) = HOOK.lock()
            && let Some(h) = slot.as_ref()
            && h.captured
        {
            let down = matches!(w as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let ext = info.flags & LLKHF_EXTENDED != 0;
            if let Some(code) = keymap::from_windows(info.scanCode as u16, ext) {
                let _ = h.tx.send(Local::Input(Event::Key { code, down }));
            }
            return 1;
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) }
}

fn elevated(process: HANDLE) -> Option<bool> {
    let mut token: HANDLE = std::ptr::null_mut();
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let mut e = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            (&mut e as *mut TOKEN_ELEVATION).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
    };
    unsafe { CloseHandle(token) };
    (ok != 0).then_some(e.TokenIsElevated != 0)
}

/// Jendela depan milik proses elevated, atau token tidak bisa dibaca (proses terlindungi).
fn admin_foreground() -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    if pid == 0 || pid == std::process::id() {
        return false;
    }
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return true;
    }
    let result = elevated(process).unwrap_or(true);
    unsafe { CloseHandle(process) };
    result
        && elevated(unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() })
            != Some(true)
}

/// Layar kunci, UAC dan Ctrl+Alt+Del memakai desktop input selain `Default`.
fn locked() -> bool {
    let desk = unsafe { OpenInputDesktop(0, 0, 0x0001) };
    if desk.is_null() {
        return true;
    }
    let mut name = [0u16; 64];
    let mut len = 0;
    let ok = unsafe {
        GetUserObjectInformationW(desk, UOI_NAME, name.as_mut_ptr().cast(), 128, &mut len)
    };
    unsafe { CloseDesktop(desk) };
    let name = String::from_utf16_lossy(&name[..name.iter().position(|c| *c == 0).unwrap_or(0)]);
    ok == 0 || !name.eq_ignore_ascii_case("Default")
}

fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
}

fn mouse_input(dx: i32, dy: i32, data: i32, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

pub struct Win {
    events: mpsc::Receiver<Local>,
    tx: mpsc::Sender<Local>,
    thread: u32,
    edge: Edge,
    checked: Instant,
    was_locked: bool,
    warned: bool,
}

impl Win {
    pub fn open(edge: Edge) -> Box<dyn Adapter> {
        let (tx, events) = mpsc::channel();
        let (id_tx, id_rx) = mpsc::channel();
        *HOOK.lock().unwrap() = Some(Hook {
            tx: tx.clone(),
            edge,
            captured: false,
            anchor: (0, 0),
            entry: (0, 0),
        });
        let hooks_tx = tx.clone();
        std::thread::spawn(move || unsafe {
            let m = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), std::ptr::null_mut(), 0);
            let k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), std::ptr::null_mut(), 0);
            let _ = id_tx.send(GetCurrentThreadId());
            if m.is_null() || k.is_null() {
                let _ = hooks_tx.send(Local::Failed("Hook input Windows gagal dipasang."));
            } else {
                let _ = hooks_tx.send(Local::Ready);
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            UnhookWindowsHookEx(m);
            UnhookWindowsHookEx(k);
        });
        let thread = id_rx.recv_timeout(Duration::from_secs(2)).unwrap_or(0);
        Box::new(Self {
            events,
            tx,
            thread,
            edge,
            checked: Instant::now(),
            was_locked: false,
            warned: false,
        })
    }
}

impl Drop for Win {
    fn drop(&mut self) {
        self.capture(false);
        *HOOK.lock().unwrap() = None;
        unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
    }
}

impl Adapter for Win {
    fn screen(&self) -> (f64, f64) {
        let (_, _, w, h) = desktop();
        (f64::from(w), f64::from(h))
    }
    fn poll(&mut self) -> Vec<Local> {
        if self.checked.elapsed() >= Duration::from_millis(500) {
            self.checked = Instant::now();
            let now = locked();
            if now && !self.was_locked {
                let _ = self.tx.send(Local::Locked);
            }
            self.was_locked = now;
        }
        self.events.try_iter().collect()
    }
    fn capture(&mut self, on: bool) {
        if on {
            return;
        }
        if let Ok(mut slot) = HOOK.lock()
            && let Some(h) = slot.as_mut()
            && h.captured
        {
            h.captured = false;
            let (l, t, w, hgt) = desktop();
            let (x, y) = h.entry;
            let (x, y) = match self.edge {
                Edge::Left => (l + 3, y),
                Edge::Right => (l + w - 4, y),
                Edge::Top => (x, t + 3),
                Edge::Bottom => (x, t + hgt - 4),
            };
            unsafe { SetCursorPos(x, y) };
        }
    }
    fn inject(&mut self, ev: Event) {
        match ev {
            Event::Warp { x, y } => {
                let (l, t, ..) = desktop();
                unsafe { SetCursorPos(l + x as i32, t + y as i32) };
                // Peringatan sekali per masuk, sebelum event pertama ditolak Windows secara diam-diam.
                self.warned = admin_foreground();
                if self.warned {
                    let _ = self.tx.send(Local::Notice(ADMIN));
                }
            }
            Event::Motion { dx, dy } => {
                send(&[mouse_input(dx as i32, dy as i32, 0, MOUSEEVENTF_MOVE)])
            }
            Event::Button { code, down } => {
                let (flags, data) = match (code, down) {
                    (0x110, true) => (MOUSEEVENTF_LEFTDOWN, 0),
                    (0x110, false) => (MOUSEEVENTF_LEFTUP, 0),
                    (0x111, true) => (MOUSEEVENTF_RIGHTDOWN, 0),
                    (0x111, false) => (MOUSEEVENTF_RIGHTUP, 0),
                    (0x112, true) => (MOUSEEVENTF_MIDDLEDOWN, 0),
                    (0x112, false) => (MOUSEEVENTF_MIDDLEUP, 0),
                    (0x113 | 0x114, true) => (MOUSEEVENTF_XDOWN, if code == 0x113 { 1 } else { 2 }),
                    (0x113 | 0x114, false) => (MOUSEEVENTF_XUP, if code == 0x113 { 1 } else { 2 }),
                    _ => return,
                };
                send(&[mouse_input(0, 0, data, flags)]);
                if down && !self.warned && admin_foreground() {
                    self.warned = true;
                    let _ = self.tx.send(Local::Notice(ADMIN));
                }
            }
            Event::Scroll { dx, dy } => {
                let mut inputs = Vec::new();
                if dy != 0.0 {
                    inputs.push(mouse_input(
                        0,
                        0,
                        (-dy / 15.0 * 120.0) as i32,
                        MOUSEEVENTF_WHEEL,
                    ));
                }
                if dx != 0.0 {
                    inputs.push(mouse_input(
                        0,
                        0,
                        (dx / 15.0 * 120.0) as i32,
                        MOUSEEVENTF_HWHEEL,
                    ));
                }
                send(&inputs);
            }
            Event::Key { code, down } => {
                let Some((scan, ext)) = keymap::to_windows(code) else {
                    return;
                };
                let mut flags = KEYEVENTF_SCANCODE;
                if ext {
                    flags |= KEYEVENTF_EXTENDEDKEY;
                }
                if !down {
                    flags |= KEYEVENTF_KEYUP;
                }
                send(&[INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: 0,
                            wScan: scan,
                            dwFlags: flags,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                }]);
            }
        }
    }
    fn clipboard(&mut self) -> Option<String> {
        arboard::Clipboard::new()
            .ok()?
            .get_text()
            .ok()
            .filter(|t| t.len() <= CLIP)
    }
    fn set_clipboard(&mut self, text: &str) {
        if let Ok(mut c) = arboard::Clipboard::new() {
            let _ = c.set_text(text.to_owned());
        }
    }
}
