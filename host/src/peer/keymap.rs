//! Keycode evdev (format kabel F16) ↔ scancode PC/AT set 1 Windows (`KBDLLHOOKSTRUCT`, `SendInput`).
//! Kode 1–88 tanpa awalan E0 sama dengan nomor evdev. Tombol E0 dipetakan lewat tabel.
//! ponytail: F13–F24, tombol media dan IME belum dipetakan; tombol tanpa peta diabaikan, tidak ditebak.

/// (evdev, scancode, butuh E0)
const EXTENDED: [(u32, u16); 18] = [
    (96, 0x1C),  // KP Enter
    (97, 0x1D),  // Ctrl kanan
    (98, 0x35),  // KP /
    (99, 0x37),  // Print Screen
    (100, 0x38), // Alt kanan / AltGr
    (102, 0x47), // Home
    (103, 0x48), // Atas
    (104, 0x49), // Page Up
    (105, 0x4B), // Kiri
    (106, 0x4D), // Kanan
    (107, 0x4F), // End
    (108, 0x50), // Bawah
    (109, 0x51), // Page Down
    (110, 0x52), // Insert
    (111, 0x53), // Delete
    (125, 0x5B), // Super kiri
    (126, 0x5C), // Super kanan
    (127, 0x5D), // Menu
];
const NUMLOCK: u32 = 69;
const PAUSE: u32 = 119;

/// Scancode untuk `SendInput` dengan `KEYEVENTF_SCANCODE`: (scancode, perlu `KEYEVENTF_EXTENDEDKEY`).
pub fn to_windows(code: u32) -> Option<(u16, bool)> {
    match code {
        // Pause dikirim sebagai 0x45 tanpa E0; NumLock sebagai 0x45 dengan E0 (kebiasaan hook Windows).
        PAUSE => Some((0x45, false)),
        NUMLOCK => Some((0x45, true)),
        1..=88 if code != 84 => Some((code as u16, false)),
        _ => EXTENDED
            .iter()
            .find(|(evdev, _)| *evdev == code)
            .map(|(_, scan)| (*scan, true)),
    }
}

/// Dari hook keyboard Windows: `scanCode` dan bit `LLKHF_EXTENDED`.
pub fn from_windows(scan: u16, extended: bool) -> Option<u32> {
    match (scan, extended) {
        (0x45, true) => Some(NUMLOCK),
        (0x45, false) => Some(PAUSE),
        (1..=88, false) if scan != 84 => Some(u32::from(scan)),
        (_, true) => EXTENDED
            .iter()
            .find(|(_, s)| *s == scan)
            .map(|(evdev, _)| *evdev),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_for_every_mapped_key() {
        let mapped: Vec<u32> = (0..0x300).filter(|c| to_windows(*c).is_some()).collect();
        assert!(mapped.len() > 100);
        for code in mapped {
            let (scan, ext) = to_windows(code).unwrap();
            assert_eq!(from_windows(scan, ext), Some(code), "evdev {code}");
        }
    }

    #[test]
    fn known_keys_and_left_right_pairs() {
        assert_eq!(to_windows(1), Some((0x01, false)), "Esc");
        assert_eq!(to_windows(30), Some((0x1E, false)), "A");
        assert_eq!(to_windows(29), Some((0x1D, false)), "Ctrl kiri");
        assert_eq!(to_windows(97), Some((0x1D, true)), "Ctrl kanan");
        assert_eq!(to_windows(56), Some((0x38, false)), "Alt kiri");
        assert_eq!(to_windows(100), Some((0x38, true)), "AltGr");
        assert_eq!(to_windows(28), Some((0x1C, false)), "Enter");
        assert_eq!(to_windows(96), Some((0x1C, true)), "KP Enter");
        assert_eq!(from_windows(0x48, false), Some(72), "KP 8 tanpa E0");
        assert_eq!(from_windows(0x48, true), Some(103), "panah atas dengan E0");
        assert_eq!(to_windows(183), None, "F13 belum dipetakan");
        assert_eq!(from_windows(0x60, true), None);
        assert_eq!(to_windows(84), None);
    }
}
