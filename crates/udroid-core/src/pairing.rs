//! PIN sesi dan URI untuk QR. Tanpa dependency: sumber acak disuplai pemanggil
//! (di Android pakai java.security.SecureRandom lewat JNI).
use std::net::Ipv4Addr;
use udroid_protocol::{build_connect_uri, ConnectInfo};

pub const PIN_LEN: usize = 6;
pub const DEFAULT_PORT: u16 = 5000;

/// PIN 6 digit. Memakai rejection sampling supaya tiap digit merata (tanpa modulo bias).
pub fn generate_pin(mut next_u32: impl FnMut() -> u32) -> String {
    const LIMIT: u32 = u32::MAX - (u32::MAX % 1_000_000);
    let mut last = 0;
    for _ in 0..64 {
        let r = next_u32();
        last = r;
        if r < LIMIT {
            return format!("{:06}", r % 1_000_000);
        }
    }
    format!("{:06}", last % 1_000_000)
}

pub fn is_valid_pin(p: &str) -> bool {
    p.len() == PIN_LEN && p.bytes().all(|b| b.is_ascii_digit())
}

#[derive(Debug, PartialEq)]
pub enum PairingError {
    BadIp,
    BadPort,
    BadPin,
}

/// Membuat string untuk QR. ssid/pass None (atau kosong) = mode LAN tanpa auto-connect Wi-Fi.
pub fn make_pairing_uri(
    ssid: Option<&str>,
    pass: Option<&str>,
    ip: &str,
    port: u16,
    pin: &str,
) -> Result<String, PairingError> {
    if ip.parse::<Ipv4Addr>().is_err() {
        return Err(PairingError::BadIp);
    }
    if port == 0 {
        return Err(PairingError::BadPort);
    }
    if !is_valid_pin(pin) {
        return Err(PairingError::BadPin);
    }
    let non_empty = |v: Option<&str>| v.filter(|x| !x.is_empty()).map(|x| x.to_string());
    let info = ConnectInfo {
        ssid: non_empty(ssid),
        pass: non_empty(pass),
        ip: ip.to_string(),
        port,
        pin: pin.to_string(),
    };
    Ok(build_connect_uri(&info))
}

#[cfg(test)]
mod tests {
    use super::*;
    use udroid_protocol::parse_connect_uri;

    #[test]
    fn pin_is_six_digits_with_leading_zeros() {
        assert_eq!(generate_pin(|| 42), "000042");
        assert_eq!(generate_pin(|| 123_456), "123456");
        assert!(is_valid_pin(&generate_pin(|| 987_654_321)));
    }

    #[test]
    fn pin_skips_biased_values() {
        let mut it = vec![u32::MAX, 123_456].into_iter();
        assert_eq!(generate_pin(|| it.next().unwrap()), "123456");
    }

    #[test]
    fn pin_falls_back_if_rng_stuck() {
        let p = generate_pin(|| u32::MAX);
        assert!(is_valid_pin(&p));
    }

    #[test]
    fn pin_validation() {
        assert!(is_valid_pin("004213"));
        assert!(!is_valid_pin("12345"));
        assert!(!is_valid_pin("12ab56"));
        assert!(!is_valid_pin("1234567"));
    }

    #[test]
    fn uri_roundtrip_with_hotspot() {
        let uri = make_pairing_uri(Some("AndroidShare_42"), Some("pa ss&1"), "192.168.43.1", 5000, "482913").unwrap();
        let info = parse_connect_uri(&uri).unwrap();
        assert_eq!(info.ssid.as_deref(), Some("AndroidShare_42"));
        assert_eq!(info.pass.as_deref(), Some("pa ss&1"));
        assert_eq!(info.ip, "192.168.43.1");
        assert_eq!(info.port, 5000);
        assert_eq!(info.pin, "482913");
    }

    #[test]
    fn lan_mode_without_wifi_credentials() {
        let uri = make_pairing_uri(None, Some(""), "192.168.1.20", 5000, "000001").unwrap();
        let info = parse_connect_uri(&uri).unwrap();
        assert_eq!(info.ssid, None);
        assert_eq!(info.pass, None);
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(make_pairing_uri(None, None, "999.1.1.1", 5000, "123456"), Err(PairingError::BadIp));
        assert_eq!(make_pairing_uri(None, None, "not-an-ip", 5000, "123456"), Err(PairingError::BadIp));
        assert_eq!(make_pairing_uri(None, None, "1.1.1.1", 0, "123456"), Err(PairingError::BadPort));
        assert_eq!(make_pairing_uri(None, None, "1.1.1.1", 5000, "12"), Err(PairingError::BadPin));
    }
}
