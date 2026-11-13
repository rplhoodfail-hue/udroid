//! Protokol Host <-> Extended. Tanpa dependency, mudah di-port ke Java.
//! Frame: [type:u8][len:u32 BE][payload]. Semua angka big-endian.

pub const VERSION: u8 = 2;
pub const MAX_PAYLOAD: usize = 4 * 1024 * 1024;
const HEADER: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    /// Koordinat ternormalisasi 0..=65535 (bebas resolusi)
    Move { x: u16, y: u16 },
    Button { button: u8, down: bool },
    Scroll { dx: i16, dy: i16 },
    Key { code: u32, down: bool },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// screen_* = ukuran layar klien. max_* = kemampuan decoder klien (untuk atur encoder host).
    Hello { version: u8, pin: String, screen_w: u16, screen_h: u16, max_w: u16, max_h: u16, max_fps: u16 },
    HelloOk { host_w: u16, host_h: u16 },
    HelloDenied,
    VideoConfig(Vec<u8>),
    VideoFrame { keyframe: bool, pts_us: u64, data: Vec<u8> },
    Input(InputEvent),
    Ping(u64),
}

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    Incomplete,
    BadType(u8),
    BadPayload,
    TooLarge,
}

/// Piksel -> 0..=65535
pub fn normalize(px: u32, size: u32) -> u16 {
    if size <= 1 {
        return 0;
    }
    let px = px.min(size - 1) as u64;
    ((px * 65535) / (size as u64 - 1)) as u16
}

/// 0..=65535 -> piksel
pub fn denormalize(n: u16, size: u32) -> u32 {
    if size <= 1 {
        return 0;
    }
    ((n as u64 * (size as u64 - 1) + 32767) / 65535) as u32
}

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        let mut p: Vec<u8> = Vec::new();
        let t: u8 = match self {
            Message::Hello { version, pin, screen_w, screen_h, max_w, max_h, max_fps } => {
                p.push(*version);
                let b = pin.as_bytes();
                let n = b.len().min(255);
                p.push(n as u8);
                p.extend_from_slice(&b[..n]);
                p.extend_from_slice(&screen_w.to_be_bytes());
                p.extend_from_slice(&screen_h.to_be_bytes());
                p.extend_from_slice(&max_w.to_be_bytes());
                p.extend_from_slice(&max_h.to_be_bytes());
                p.extend_from_slice(&max_fps.to_be_bytes());
                1
            }
            Message::HelloOk { host_w, host_h } => {
                p.extend_from_slice(&host_w.to_be_bytes());
                p.extend_from_slice(&host_h.to_be_bytes());
                2
            }
            Message::HelloDenied => 3,
            Message::VideoConfig(d) => {
                p.extend_from_slice(d);
                4
            }
            Message::VideoFrame { keyframe, pts_us, data } => {
                p.push(*keyframe as u8);
                p.extend_from_slice(&pts_us.to_be_bytes());
                p.extend_from_slice(data);
                5
            }
            Message::Input(ev) => {
                match ev {
                    InputEvent::Move { x, y } => {
                        p.push(0);
                        p.extend_from_slice(&x.to_be_bytes());
                        p.extend_from_slice(&y.to_be_bytes());
                    }
                    InputEvent::Button { button, down } => {
                        p.push(1);
                        p.push(*button);
                        p.push(*down as u8);
                    }
                    InputEvent::Scroll { dx, dy } => {
                        p.push(2);
                        p.extend_from_slice(&dx.to_be_bytes());
                        p.extend_from_slice(&dy.to_be_bytes());
                    }
                    InputEvent::Key { code, down } => {
                        p.push(3);
                        p.extend_from_slice(&code.to_be_bytes());
                        p.push(*down as u8);
                    }
                }
                6
            }
            Message::Ping(n) => {
                p.extend_from_slice(&n.to_be_bytes());
                7
            }
        };
        let mut out = Vec::with_capacity(HEADER + p.len());
        out.push(t);
        out.extend_from_slice(&(p.len() as u32).to_be_bytes());
        out.extend_from_slice(&p);
        out
    }

    /// Mengembalikan (pesan, jumlah byte terpakai). `Incomplete` = tunggu data lagi.
    pub fn decode(buf: &[u8]) -> Result<(Message, usize), DecodeError> {
        if buf.len() < HEADER {
            return Err(DecodeError::Incomplete);
        }
        let t = buf[0];
        let len = u32::from_be_bytes([buf[1], buf[2], buf[3], buf[4]]) as usize;
        if len > MAX_PAYLOAD {
            return Err(DecodeError::TooLarge);
        }
        if buf.len() < HEADER + len {
            return Err(DecodeError::Incomplete);
        }
        let p = &buf[HEADER..HEADER + len];
        let msg = match t {
            1 => {
                if p.len() < 2 {
                    return Err(DecodeError::BadPayload);
                }
                let pl = p[1] as usize;
                if p.len() != 2 + pl + 10 {
                    return Err(DecodeError::BadPayload);
                }
                let pin = String::from_utf8(p[2..2 + pl].to_vec())
                    .map_err(|_| DecodeError::BadPayload)?;
                let o = 2 + pl;
                Message::Hello {
                    version: p[0],
                    pin,
                    screen_w: u16::from_be_bytes([p[o], p[o + 1]]),
                    screen_h: u16::from_be_bytes([p[o + 2], p[o + 3]]),
                    max_w: u16::from_be_bytes([p[o + 4], p[o + 5]]),
                    max_h: u16::from_be_bytes([p[o + 6], p[o + 7]]),
                    max_fps: u16::from_be_bytes([p[o + 8], p[o + 9]]),
                }
            }
            2 => {
                if p.len() != 4 {
                    return Err(DecodeError::BadPayload);
                }
                Message::HelloOk {
                    host_w: u16::from_be_bytes([p[0], p[1]]),
                    host_h: u16::from_be_bytes([p[2], p[3]]),
                }
            }
            3 => Message::HelloDenied,
            4 => Message::VideoConfig(p.to_vec()),
            5 => {
                if p.len() < 9 {
                    return Err(DecodeError::BadPayload);
                }
                let mut ts = [0u8; 8];
                ts.copy_from_slice(&p[1..9]);
                Message::VideoFrame {
                    keyframe: p[0] != 0,
                    pts_us: u64::from_be_bytes(ts),
                    data: p[9..].to_vec(),
                }
            }
            6 => {
                if p.is_empty() {
                    return Err(DecodeError::BadPayload);
                }
                let ev = match (p[0], p.len()) {
                    (0, 5) => InputEvent::Move {
                        x: u16::from_be_bytes([p[1], p[2]]),
                        y: u16::from_be_bytes([p[3], p[4]]),
                    },
                    (1, 3) => InputEvent::Button { button: p[1], down: p[2] != 0 },
                    (2, 5) => InputEvent::Scroll {
                        dx: i16::from_be_bytes([p[1], p[2]]),
                        dy: i16::from_be_bytes([p[3], p[4]]),
                    },
                    (3, 6) => InputEvent::Key {
                        code: u32::from_be_bytes([p[1], p[2], p[3], p[4]]),
                        down: p[5] != 0,
                    },
                    _ => return Err(DecodeError::BadPayload),
                };
                Message::Input(ev)
            }
            7 => {
                if p.len() != 8 {
                    return Err(DecodeError::BadPayload);
                }
                let mut b = [0u8; 8];
                b.copy_from_slice(p);
                Message::Ping(u64::from_be_bytes(b))
            }
            other => return Err(DecodeError::BadType(other)),
        };
        Ok((msg, HEADER + len))
    }
}

/// Parsing URI QR: udroid://connect?ssid=..&pass=..&ip=..&port=..&pin=..
#[derive(Debug, PartialEq, Default, Clone)]
pub struct ConnectInfo {
    pub ssid: Option<String>,
    pub pass: Option<String>,
    pub ip: String,
    pub port: u16,
    pub pin: String,
}

pub fn parse_connect_uri(uri: &str) -> Option<ConnectInfo> {
    let q = uri.strip_prefix("udroid://connect?")?;
    let mut info = ConnectInfo::default();
    let (mut has_ip, mut has_port, mut has_pin) = (false, false, false);
    for kv in q.split('&') {
        let (k, v) = kv.split_once('=')?;
        match k {
            "ssid" => info.ssid = Some(percent_decode(v)?),
            "pass" => info.pass = Some(percent_decode(v)?),
            "ip" => {
                info.ip = percent_decode(v)?;
                has_ip = true
            }
            "port" => {
                info.port = v.parse().ok()?;
                has_port = true
            }
            "pin" => {
                info.pin = percent_decode(v)?;
                has_pin = true
            }
            _ => {}
        }
    }
    if has_ip && has_port && has_pin {
        Some(info)
    } else {
        None
    }
}

/// Encode persen: huruf, angka, - _ . ~ dibiarkan, sisanya jadi %XX.
pub fn percent_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{:02X}", b)),
        }
    }
    o
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Decode persen. None jika format rusak atau bukan UTF-8 valid.
pub fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return None;
            }
            let h = hex_val(b[i + 1])?;
            let l = hex_val(b[i + 2])?;
            out.push(h * 16 + l);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Membuat URI untuk QR. Nilai di-encode, jadi SSID/password bebas karakter apa pun.
pub fn build_connect_uri(info: &ConnectInfo) -> String {
    let mut s = String::from("udroid://connect?");
    if let Some(v) = &info.ssid {
        s.push_str("ssid=");
        s.push_str(&percent_encode(v));
        s.push('&');
    }
    if let Some(v) = &info.pass {
        s.push_str("pass=");
        s.push_str(&percent_encode(v));
        s.push('&');
    }
    s.push_str(&format!(
        "ip={}&port={}&pin={}",
        percent_encode(&info.ip),
        info.port,
        percent_encode(&info.pin)
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(m: Message) {
        let bytes = m.encode();
        let (d, used) = Message::decode(&bytes).unwrap();
        assert_eq!(d, m);
        assert_eq!(used, bytes.len());
    }

    #[test]
    fn all_messages_roundtrip() {
        roundtrip(Message::Hello { version: VERSION, pin: "482913".into(), screen_w: 1280, screen_h: 800, max_w: 1280, max_h: 720, max_fps: 30 });
        roundtrip(Message::HelloOk { host_w: 1920, host_h: 1080 });
        roundtrip(Message::HelloDenied);
        roundtrip(Message::VideoConfig(vec![0, 0, 0, 1, 0x67]));
        roundtrip(Message::VideoFrame { keyframe: true, pts_us: 123456, data: vec![1, 2, 3] });
        roundtrip(Message::Input(InputEvent::Move { x: 100, y: 65535 }));
        roundtrip(Message::Input(InputEvent::Button { button: 1, down: true }));
        roundtrip(Message::Input(InputEvent::Scroll { dx: -3, dy: 5 }));
        roundtrip(Message::Input(InputEvent::Key { code: 65, down: false }));
        roundtrip(Message::Ping(99));
    }

    #[test]
    fn incomplete_and_errors() {
        let b = Message::Ping(1).encode();
        assert_eq!(Message::decode(&b[..3]), Err(DecodeError::Incomplete));
        assert_eq!(Message::decode(&b[..b.len() - 1]), Err(DecodeError::Incomplete));
        assert_eq!(Message::decode(&[99, 0, 0, 0, 0]), Err(DecodeError::BadType(99)));
        assert_eq!(Message::decode(&[7, 0xFF, 0xFF, 0xFF, 0xFF]), Err(DecodeError::TooLarge));
    }

    #[test]
    fn two_messages_in_one_buffer() {
        let mut b = Message::Ping(1).encode();
        b.extend(Message::Ping(2).encode());
        let (m1, n) = Message::decode(&b).unwrap();
        let (m2, _) = Message::decode(&b[n..]).unwrap();
        assert_eq!((m1, m2), (Message::Ping(1), Message::Ping(2)));
    }

    #[test]
    fn normalize_scales_across_resolutions() {
        assert_eq!(normalize(0, 1280), 0);
        assert_eq!(normalize(1279, 1280), 65535);
        let n = normalize(640, 1280);
        let host = denormalize(n, 1920);
        assert!((host as i32 - 960).abs() <= 2);
    }

    #[test]
    fn uri_build_and_parse_special_chars() {
        let info = ConnectInfo {
            ssid: Some("My Wi-Fi&1=2".into()),
            pass: Some("p@ss word%".into()),
            ip: "192.168.43.1".into(),
            port: 5000,
            pin: "004213".into(),
        };
        let uri = build_connect_uri(&info);
        assert!(!uri.contains(' '));
        assert_eq!(parse_connect_uri(&uri), Some(info));
    }

    #[test]
    fn percent_decode_rejects_broken() {
        assert_eq!(percent_decode("a%20b"), Some("a b".to_string()));
        assert_eq!(percent_decode("a%2"), None);
        assert_eq!(percent_decode("a%zz"), None);
    }

    #[test]
    fn qr_uri_parse() {
        let i = parse_connect_uri("udroid://connect?ssid=A&pass=B&ip=192.168.43.1&port=5000&pin=482913").unwrap();
        assert_eq!(i.ip, "192.168.43.1");
        assert_eq!(i.port, 5000);
        assert_eq!(i.pin, "482913");
        assert!(parse_connect_uri("http://x").is_none());
        assert!(parse_connect_uri("udroid://connect?ip=1.1.1.1").is_none());
    }
}
