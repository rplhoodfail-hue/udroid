//! Menerjemahkan InputEvent (koordinat ternormalisasi) dari Extended
//! menjadi aksi X11 pada resolusi layar host. Murni logika, tanpa I/O.
use udroid_protocol::{denormalize, InputEvent};

#[derive(Debug, Clone, PartialEq)]
pub enum X11Action {
    /// Posisi pointer absolut dalam piksel host
    MotionAbs { x: u32, y: u32 },
    /// Nomor tombol X11: 1 kiri, 2 tengah, 3 kanan, 4/5 scroll atas/bawah, 6/7 scroll kiri/kanan
    Button { button: u8, down: bool },
    /// Keycode X11 (evdev + 8)
    Key { keycode: u8, down: bool },
}

const MAX_SCROLL_NOTCH: i32 = 10;

/// Tombol protokol (gaya Android): 0 kiri, 1 kanan, 2 tengah.
fn map_button(b: u8) -> Option<u8> {
    match b {
        0 => Some(1),
        1 => Some(3),
        2 => Some(2),
        _ => None,
    }
}

/// Android KEYCODE_* -> Linux evdev. None = belum didukung.
fn android_to_evdev(code: u32) -> Option<u8> {
    // A..Z (Android 29..54)
    const LETTERS: [u8; 26] = [
        30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50,
        49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44,
    ];
    let v = match code {
        29..=54 => LETTERS[(code - 29) as usize],
        7 => 11,                      // 0
        8..=16 => (code - 6) as u8,   // 1..9 -> 2..10
        66 => 28,                     // Enter
        67 => 14,                     // Backspace
        62 => 57,                     // Space
        61 => 15,                     // Tab
        111 => 1,                     // Esc
        19 => 103,                    // Up
        20 => 108,                    // Down
        21 => 105,                    // Left
        22 => 106,                    // Right
        59 => 42,                     // Shift kiri
        60 => 54,                     // Shift kanan
        113 => 29,                    // Ctrl kiri
        114 => 97,                    // Ctrl kanan
        57 => 56,                     // Alt kiri
        58 => 100,                    // Alt kanan
        115 => 58,                    // CapsLock
        112 => 111,                   // Delete
        124 => 110,                   // Insert
        122 => 102,                   // Home
        123 => 107,                   // End
        92 => 104,                    // PageUp
        93 => 109,                    // PageDown
        68 => 41,                     // `
        69 => 12,                     // -
        70 => 13,                     // =
        71 => 26,                     // [
        72 => 27,                     // ]
        73 => 43,                     // \
        74 => 39,                     // ;
        75 => 40,                     // '
        55 => 51,                     // ,
        56 => 52,                     // .
        76 => 53,                     // /
        131..=140 => (code - 131 + 59) as u8, // F1..F10
        141 => 87,                    // F11
        142 => 88,                    // F12
        _ => return None,
    };
    Some(v)
}

fn push_scroll(out: &mut Vec<X11Action>, button: u8, notches: i32) {
    for _ in 0..notches {
        out.push(X11Action::Button { button, down: true });
        out.push(X11Action::Button { button, down: false });
    }
}

/// host_w/host_h = resolusi layar X11 di host.
pub fn translate(ev: &InputEvent, host_w: u32, host_h: u32) -> Vec<X11Action> {
    let mut out = Vec::new();
    match ev {
        InputEvent::Move { x, y } => out.push(X11Action::MotionAbs {
            x: denormalize(*x, host_w),
            y: denormalize(*y, host_h),
        }),
        InputEvent::Button { button, down } => {
            if let Some(b) = map_button(*button) {
                out.push(X11Action::Button { button: b, down: *down });
            }
        }
        InputEvent::Scroll { dx, dy } => {
            // dy > 0 = scroll ke bawah, dx > 0 = scroll ke kanan
            let ny = (*dy as i32).abs().min(MAX_SCROLL_NOTCH);
            let nx = (*dx as i32).abs().min(MAX_SCROLL_NOTCH);
            if *dy != 0 {
                push_scroll(&mut out, if *dy > 0 { 5 } else { 4 }, ny);
            }
            if *dx != 0 {
                push_scroll(&mut out, if *dx > 0 { 7 } else { 6 }, nx);
            }
        }
        InputEvent::Key { code, down } => {
            if let Some(e) = android_to_evdev(*code) {
                out.push(X11Action::Key { keycode: e + 8, down: *down });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_scales_to_host() {
        let a = translate(&InputEvent::Move { x: 0, y: 65535 }, 1920, 1080);
        assert_eq!(a, vec![X11Action::MotionAbs { x: 0, y: 1079 }]);
        let a = translate(&InputEvent::Move { x: 32768, y: 32768 }, 1920, 1080);
        match &a[0] {
            X11Action::MotionAbs { x, y } => {
                assert!((*x as i32 - 960).abs() <= 2);
                assert!((*y as i32 - 540).abs() <= 2);
            }
            _ => panic!(),
        }
    }

    #[test]
    fn buttons_map_to_x11() {
        assert_eq!(translate(&InputEvent::Button { button: 0, down: true }, 1, 1),
            vec![X11Action::Button { button: 1, down: true }]);
        assert_eq!(translate(&InputEvent::Button { button: 1, down: false }, 1, 1),
            vec![X11Action::Button { button: 3, down: false }]);
        assert_eq!(translate(&InputEvent::Button { button: 2, down: true }, 1, 1),
            vec![X11Action::Button { button: 2, down: true }]);
        assert!(translate(&InputEvent::Button { button: 9, down: true }, 1, 1).is_empty());
    }

    #[test]
    fn scroll_down_and_left() {
        let a = translate(&InputEvent::Scroll { dx: 0, dy: 2 }, 1, 1);
        assert_eq!(a.len(), 4);
        assert_eq!(a[0], X11Action::Button { button: 5, down: true });
        assert_eq!(a[1], X11Action::Button { button: 5, down: false });
        let a = translate(&InputEvent::Scroll { dx: -1, dy: 0 }, 1, 1);
        assert_eq!(a[0], X11Action::Button { button: 6, down: true });
    }

    #[test]
    fn scroll_is_capped() {
        let a = translate(&InputEvent::Scroll { dx: 0, dy: i16::MIN }, 1, 1);
        assert_eq!(a.len(), 20); // 10 notch x (down+up)
    }

    #[test]
    fn keys() {
        // Android A (29) -> evdev 30 -> X11 38
        assert_eq!(translate(&InputEvent::Key { code: 29, down: true }, 1, 1),
            vec![X11Action::Key { keycode: 38, down: true }]);
        // Enter 66 -> evdev 28 -> X11 36
        assert_eq!(translate(&InputEvent::Key { code: 66, down: false }, 1, 1),
            vec![X11Action::Key { keycode: 36, down: false }]);
        // Angka 1 (Android 8) -> evdev 2 -> X11 10
        assert_eq!(translate(&InputEvent::Key { code: 8, down: true }, 1, 1),
            vec![X11Action::Key { keycode: 10, down: true }]);
        // Tombol tak dikenal diabaikan
        assert!(translate(&InputEvent::Key { code: 9999, down: true }, 1, 1).is_empty());
    }
}
