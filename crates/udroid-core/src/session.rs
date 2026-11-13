//! State machine sesi Host <-> Extended: handshake PIN, satu klien, penolakan versi salah.
//! Murni logika: lapisan jaringan memanggil `on_message()` lalu menjalankan `Action` hasilnya.
use udroid_protocol::{InputEvent, Message, VERSION};

pub const MAX_PIN_ATTEMPTS: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SessionState {
    WaitingHello,
    Active,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CloseReason {
    BadVersion,
    TooManyAttempts,
    Unexpected,
}

/// Kemampuan klien dari Hello (dipakai untuk mengatur encoder).
#[derive(Debug, Clone, PartialEq)]
pub struct ClientCaps {
    pub screen_w: u16,
    pub screen_h: u16,
    pub max_w: u16,
    pub max_h: u16,
    pub max_fps: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Kirim pesan ini ke klien
    Send(Message),
    /// Klien lolos autentikasi: mulai encoder dengan kemampuan ini
    Accepted(ClientCaps),
    /// Teruskan input ke penerjemah X11
    Input(InputEvent),
    /// Putuskan koneksi
    Close(CloseReason),
}

pub struct Session {
    pin: String,
    host_w: u16,
    host_h: u16,
    state: SessionState,
    attempts: u8,
}

/// Perbandingan waktu-konstan supaya PIN tidak bisa ditebak lewat selisih waktu.
fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = (a.len() ^ b.len()) as u32;
    for i in 0..a.len().max(b.len()) {
        let x = *a.get(i).unwrap_or(&0);
        let y = *b.get(i).unwrap_or(&0);
        diff |= (x ^ y) as u32;
    }
    diff == 0
}

impl Session {
    pub fn new(pin: &str, host_w: u16, host_h: u16) -> Self {
        Session {
            pin: pin.to_string(),
            host_w,
            host_h,
            state: SessionState::WaitingHello,
            attempts: 0,
        }
    }

    pub fn state(&self) -> SessionState {
        self.state
    }

    pub fn is_active(&self) -> bool {
        self.state == SessionState::Active
    }

    fn close(&mut self, reason: CloseReason) -> Vec<Action> {
        self.state = SessionState::Closed;
        vec![Action::Close(reason)]
    }

    pub fn on_message(&mut self, msg: Message) -> Vec<Action> {
        match self.state {
            SessionState::Closed => Vec::new(),
            SessionState::WaitingHello => match msg {
                Message::Hello { version, pin, screen_w, screen_h, max_w, max_h, max_fps } => {
                    if version != VERSION {
                        self.state = SessionState::Closed;
                        return vec![
                            Action::Send(Message::HelloDenied),
                            Action::Close(CloseReason::BadVersion),
                        ];
                    }
                    if !ct_eq(&pin, &self.pin) {
                        self.attempts += 1;
                        if self.attempts >= MAX_PIN_ATTEMPTS {
                            self.state = SessionState::Closed;
                            return vec![
                                Action::Send(Message::HelloDenied),
                                Action::Close(CloseReason::TooManyAttempts),
                            ];
                        }
                        return vec![Action::Send(Message::HelloDenied)];
                    }
                    self.state = SessionState::Active;
                    vec![
                        Action::Send(Message::HelloOk { host_w: self.host_w, host_h: self.host_h }),
                        Action::Accepted(ClientCaps { screen_w, screen_h, max_w, max_h, max_fps }),
                    ]
                }
                _ => self.close(CloseReason::Unexpected),
            },
            SessionState::Active => match msg {
                Message::Input(ev) => vec![Action::Input(ev)],
                Message::Ping(n) => vec![Action::Send(Message::Ping(n))],
                _ => self.close(CloseReason::Unexpected),
            },
        }
    }
}

/// Memastikan hanya satu klien yang terhubung pada satu waktu.
#[derive(Default)]
pub struct SingleClientGate {
    busy: bool,
}

impl SingleClientGate {
    pub fn new() -> Self {
        SingleClientGate { busy: false }
    }
    /// true = slot didapat. false = sudah ada klien lain, tolak koneksi baru.
    pub fn try_acquire(&mut self) -> bool {
        if self.busy {
            false
        } else {
            self.busy = true;
            true
        }
    }
    pub fn release(&mut self) {
        self.busy = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(pin: &str, version: u8) -> Message {
        Message::Hello {
            version,
            pin: pin.into(),
            screen_w: 1280,
            screen_h: 800,
            max_w: 1280,
            max_h: 720,
            max_fps: 30,
        }
    }

    #[test]
    fn handshake_success() {
        let mut s = Session::new("482913", 1920, 1080);
        let a = s.on_message(hello("482913", VERSION));
        assert_eq!(a[0], Action::Send(Message::HelloOk { host_w: 1920, host_h: 1080 }));
        match &a[1] {
            Action::Accepted(c) => {
                assert_eq!(c.max_w, 1280);
                assert_eq!(c.max_h, 720);
                assert_eq!(c.max_fps, 30);
            }
            _ => panic!("harus Accepted"),
        }
        assert!(s.is_active());
    }

    #[test]
    fn wrong_pin_then_correct() {
        let mut s = Session::new("111111", 1, 1);
        assert_eq!(s.on_message(hello("000000", VERSION)), vec![Action::Send(Message::HelloDenied)]);
        assert_eq!(s.state(), SessionState::WaitingHello);
        let a = s.on_message(hello("111111", VERSION));
        assert!(matches!(a[0], Action::Send(Message::HelloOk { .. })));
        assert!(s.is_active());
    }

    #[test]
    fn three_wrong_pins_close() {
        let mut s = Session::new("111111", 1, 1);
        s.on_message(hello("a", VERSION));
        s.on_message(hello("b", VERSION));
        let a = s.on_message(hello("c", VERSION));
        assert_eq!(a, vec![
            Action::Send(Message::HelloDenied),
            Action::Close(CloseReason::TooManyAttempts),
        ]);
        assert_eq!(s.state(), SessionState::Closed);
        // PIN benar setelah ditutup tetap diabaikan
        assert!(s.on_message(hello("111111", VERSION)).is_empty());
    }

    #[test]
    fn bad_version_rejected() {
        let mut s = Session::new("1", 1, 1);
        let a = s.on_message(hello("1", VERSION + 1));
        assert_eq!(a, vec![
            Action::Send(Message::HelloDenied),
            Action::Close(CloseReason::BadVersion),
        ]);
    }

    #[test]
    fn message_before_hello_closes() {
        let mut s = Session::new("1", 1, 1);
        assert_eq!(s.on_message(Message::Ping(1)), vec![Action::Close(CloseReason::Unexpected)]);
        assert_eq!(s.state(), SessionState::Closed);
    }

    #[test]
    fn active_forwards_input_and_echoes_ping() {
        let mut s = Session::new("1", 1, 1);
        s.on_message(hello("1", VERSION));
        let ev = InputEvent::Move { x: 5, y: 6 };
        assert_eq!(s.on_message(Message::Input(ev.clone())), vec![Action::Input(ev)]);
        assert_eq!(s.on_message(Message::Ping(7)), vec![Action::Send(Message::Ping(7))]);
    }

    #[test]
    fn active_rejects_hello_and_video() {
        let mut s = Session::new("1", 1, 1);
        s.on_message(hello("1", VERSION));
        assert_eq!(s.on_message(hello("1", VERSION)), vec![Action::Close(CloseReason::Unexpected)]);

        let mut s = Session::new("1", 1, 1);
        s.on_message(hello("1", VERSION));
        let a = s.on_message(Message::VideoFrame { keyframe: true, pts_us: 0, data: vec![] });
        assert_eq!(a, vec![Action::Close(CloseReason::Unexpected)]);
    }

    #[test]
    fn gate_allows_one_client() {
        let mut g = SingleClientGate::new();
        assert!(g.try_acquire());
        assert!(!g.try_acquire());
        g.release();
        assert!(g.try_acquire());
    }

    #[test]
    fn ct_eq_works() {
        assert!(ct_eq("123456", "123456"));
        assert!(!ct_eq("123456", "123457"));
        assert!(!ct_eq("123", "123456"));
        assert!(!ct_eq("", "1"));
    }
}
