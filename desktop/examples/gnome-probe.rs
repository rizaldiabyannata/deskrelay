// Uji manual adapter GNOME di sesi fisik. Memunculkan dua dialog izin, menggeser kursor 40 px ke kanan
// lalu kembali, mengisi clipboard dengan teks uji, lalu menghitung event selama 20 detik.
// Hanya jumlah per jenis yang dicetak, tidak pernah kode tombol atau isi clipboard.
#[path = "../src/gnome.rs"]
mod gnome;
#[allow(dead_code)] // `Null` hanya dipakai aplikasi.
#[path = "../src/input.rs"]
mod input;
use deskrelay::peer::{Edge, flow::Event};
use input::Local;
use std::time::{Duration, Instant};

fn main() {
    let mut a = gnome::Gnome::open(Edge::Right);
    println!("Setujui dua dialog GNOME. Menunggu sampai 120 detik…");
    let start = Instant::now();
    let ready = loop {
        if let Some(ev) = a
            .poll()
            .into_iter()
            .find(|e| matches!(e, Local::Ready | Local::Failed(_)))
        {
            break ev;
        }
        if start.elapsed() > Duration::from_secs(120) {
            println!("HASIL siap=tidak (batas waktu)");
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if let Local::Failed(why) = ready {
        println!("HASIL siap=tidak alasan={why}");
        return;
    }
    let ready_after = start.elapsed();
    println!(
        "HASIL siap=ya setelah {:.1} s, layar {:?}",
        ready_after.as_secs_f64(),
        a.screen()
    );
    a.inject(Event::Motion { dx: 40.0, dy: 0.0 });
    std::thread::sleep(Duration::from_millis(300));
    a.inject(Event::Motion { dx: -40.0, dy: 0.0 });
    a.set_clipboard("deskrelay-probe");
    println!("Kursor digeser 40 px lalu kembali. Clipboard berisi teks uji.");
    println!(
        "Selama 20 detik: dorong kursor ke tepi KANAN, gerakkan, klik, ketik, lalu tekan Ctrl+Shift+Alt+Super."
    );
    let (mut cross, mut motion, mut button, mut key, mut scroll, mut lock) = (0, 0, 0, 0, 0, 0);
    let end = Instant::now() + Duration::from_secs(20);
    let mut captured = false;
    let mut combo = std::collections::BTreeSet::new();
    while Instant::now() < end {
        for ev in a.poll() {
            match ev {
                Local::Cross { .. } => {
                    cross += 1;
                    captured = true;
                }
                Local::Input(Event::Motion { .. }) => motion += 1,
                Local::Input(Event::Button { .. }) => button += 1,
                Local::Input(Event::Scroll { .. }) => scroll += 1,
                Local::Input(Event::Key { code, down }) => {
                    key += 1;
                    if deskrelay::peer::flow::HOTKEY.contains(&code) {
                        if down {
                            combo.insert(code);
                        } else {
                            combo.remove(&code);
                        }
                    }
                    if captured && combo.len() == 4 {
                        a.capture(false);
                        captured = false;
                        combo.clear();
                        println!("Hotkey terdeteksi, kursor dikembalikan.");
                    }
                }
                Local::Locked => lock += 1,
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    if captured {
        a.capture(false);
    }
    let clip = a.clipboard().map(|t| t.chars().count());
    println!(
        "HASIL tepi={cross} gerak={motion} tombol_mouse={button} tombol_keyboard={key} scroll={scroll} kunci={lock} panjang_clipboard_terbaca={clip:?}"
    );
}
