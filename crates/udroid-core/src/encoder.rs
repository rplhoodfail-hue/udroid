//! Pengaturan encoder otomatis (core langkah 6).
//!
//! Host membaca kemampuan klien dari pesan `Hello` (ukuran layar + batas decoder),
//! lalu memilih resolusi, fps, bitrate, dan jarak keyframe untuk MediaCodec H.264.
//! Fungsi di sini murni (tanpa I/O) supaya mudah dites di PC/Termux.

use udroid_protocol::Message;

/// Batas decoder bila klien melapor 0 (tidak diketahui): aman untuk tablet lama.
pub const DEFAULT_MAX_W: u16 = 1280;
pub const DEFAULT_MAX_H: u16 = 720;
pub const DEFAULT_FPS: u16 = 30;
pub const MAX_FPS: u16 = 60;
pub const MIN_BITRATE: u32 = 500_000;
pub const MAX_BITRATE: u32 = 12_000_000;
/// Keyframe setiap sekian detik (pemulihan cepat bila ada paket hilang).
pub const GOP_SECONDS: u16 = 2;

/// Kemampuan klien (Extended), diambil dari `Message::Hello`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientCaps {
    pub screen_w: u16,
    pub screen_h: u16,
    pub max_w: u16,
    pub max_h: u16,
    pub max_fps: u16,
}

/// Parameter yang diberikan ke encoder host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderSettings {
    pub width: u16,
    pub height: u16,
    pub fps: u16,
    pub bitrate_bps: u32,
    /// Jumlah frame antar keyframe.
    pub gop_frames: u16,
}

fn or_default(v: u16, default: u16) -> u32 {
    if v == 0 {
        default as u32
    } else {
        v as u32
    }
}

/// Muat (w, h) ke dalam kotak (bw, bh) tanpa memperbesar, menjaga rasio.
fn fit_within(w: u32, h: u32, bw: u32, bh: u32) -> (u32, u32) {
    if w <= bw && h <= bh {
        return (w, h);
    }
    // Bandingkan rasio lewat perkalian silang (tanpa float).
    if (w as u64) * (bh as u64) >= (h as u64) * (bw as u64) {
        (bw, ((h as u64 * bw as u64) / w as u64) as u32)
    } else {
        (((w as u64 * bh as u64) / h as u64) as u32, bh)
    }
}

/// Pilih pengaturan encoder. `None` bila ukuran layar host tidak valid (< 2 piksel).
pub fn plan_encoder(host_w: u16, host_h: u16, caps: &ClientCaps) -> Option<EncoderSettings> {
    if host_w < 2 || host_h < 2 {
        return None;
    }

    // Batas decoder; putar kotaknya bila orientasinya beda dengan layar host.
    let mut max_w = or_default(caps.max_w, DEFAULT_MAX_W);
    let mut max_h = or_default(caps.max_h, DEFAULT_MAX_H);
    if (host_w >= host_h) != (max_w >= max_h) {
        std::mem::swap(&mut max_w, &mut max_h);
    }

    // Tidak ada gunanya mengirim lebih besar dari layar klien.
    let (mut box_w, mut box_h) = (max_w, max_h);
    if caps.screen_w > 0 && caps.screen_h > 0 {
        box_w = box_w.min(caps.screen_w as u32);
        box_h = box_h.min(caps.screen_h as u32);
    }

    let (w, h) = fit_within(host_w as u32, host_h as u32, box_w, box_h);
    // H.264 (4:2:0) butuh dimensi genap.
    let w = ((w & !1).max(2)) as u16;
    let h = ((h & !1).max(2)) as u16;

    let fps = if caps.max_fps == 0 {
        DEFAULT_FPS
    } else {
        caps.max_fps.clamp(1, MAX_FPS)
    };

    // ~0,07 bit per piksel per frame: cukup untuk konten layar latensi rendah.
    let raw = (w as u64) * (h as u64) * (fps as u64) * 7 / 100;
    let bitrate_bps = raw.clamp(MIN_BITRATE as u64, MAX_BITRATE as u64) as u32;

    Some(EncoderSettings {
        width: w,
        height: h,
        fps,
        bitrate_bps,
        gop_frames: fps.saturating_mul(GOP_SECONDS),
    })
}

/// Jalan pintas: langsung dari pesan `Hello`. `None` bila bukan `Hello` atau ukuran host tidak valid.
pub fn settings_from_hello(msg: &Message, host_w: u16, host_h: u16) -> Option<EncoderSettings> {
    match msg {
        Message::Hello { screen_w, screen_h, max_w, max_h, max_fps, .. } => plan_encoder(
            host_w,
            host_h,
            &ClientCaps {
                screen_w: *screen_w,
                screen_h: *screen_h,
                max_w: *max_w,
                max_h: *max_h,
                max_fps: *max_fps,
            },
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps(screen: (u16, u16), max: (u16, u16), fps: u16) -> ClientCaps {
        ClientCaps { screen_w: screen.0, screen_h: screen.1, max_w: max.0, max_h: max.1, max_fps: fps }
    }

    #[test]
    fn turun_ke_batas_decoder() {
        let s = plan_encoder(1920, 1080, &caps((1280, 800), (1280, 720), 30)).unwrap();
        assert_eq!((s.width, s.height, s.fps), (1280, 720, 30));
        assert_eq!(s.bitrate_bps, 1_935_360);
        assert_eq!(s.gop_frames, 60);
    }

    #[test]
    fn tidak_memperbesar() {
        let s = plan_encoder(800, 600, &caps((1920, 1080), (1920, 1080), 60)).unwrap();
        assert_eq!((s.width, s.height, s.fps), (800, 600, 60));
    }

    #[test]
    fn kemampuan_tidak_diketahui_pakai_default_aman() {
        let s = plan_encoder(1920, 1080, &caps((0, 0), (0, 0), 0)).unwrap();
        assert_eq!((s.width, s.height, s.fps), (1280, 720, 30));
    }

    #[test]
    fn layar_klien_lebih_kecil_dari_decoder() {
        let s = plan_encoder(1920, 1080, &caps((1024, 600), (1920, 1080), 30)).unwrap();
        assert_eq!((s.width, s.height), (1024, 576));
    }

    #[test]
    fn dimensi_selalu_genap() {
        let s = plan_encoder(1366, 768, &caps((1280, 720), (1280, 720), 30)).unwrap();
        assert_eq!((s.width, s.height), (1280, 718));
        assert!(s.width % 2 == 0 && s.height % 2 == 0);
    }

    #[test]
    fn fps_dibatasi() {
        let a = plan_encoder(1280, 720, &caps((1280, 720), (1280, 720), 120)).unwrap();
        assert_eq!(a.fps, 60);
        let b = plan_encoder(1280, 720, &caps((1280, 720), (1280, 720), 24)).unwrap();
        assert_eq!(b.fps, 24);
        assert_eq!(b.gop_frames, 48);
    }

    #[test]
    fn bitrate_dijepit() {
        let besar = plan_encoder(2560, 1440, &caps((2560, 1440), (2560, 1440), 60)).unwrap();
        assert_eq!(besar.bitrate_bps, MAX_BITRATE);
        let kecil = plan_encoder(320, 240, &caps((0, 0), (0, 0), 0)).unwrap();
        assert_eq!(kecil.bitrate_bps, MIN_BITRATE);
    }

    #[test]
    fn orientasi_potret_tidak_salah_batas() {
        // Decoder dilapor 1280x720 tapi host & layar potret: kotak diputar jadi 720x1280.
        let s = plan_encoder(720, 1280, &caps((720, 1280), (1280, 720), 30)).unwrap();
        assert_eq!((s.width, s.height), (720, 1280));
    }

    #[test]
    fn host_tidak_valid() {
        let c = caps((1280, 720), (1280, 720), 30);
        assert_eq!(plan_encoder(0, 0, &c), None);
        assert_eq!(plan_encoder(1, 1080, &c), None);
    }

    #[test]
    fn dari_pesan_hello() {
        let hello = Message::Hello {
            version: udroid_protocol::VERSION,
            pin: "123456".to_string(),
            screen_w: 1024,
            screen_h: 600,
            max_w: 1280,
            max_h: 720,
            max_fps: 30,
        };
        let s = settings_from_hello(&hello, 1920, 1080).unwrap();
        assert_eq!((s.width, s.height, s.fps), (1024, 576, 30));
        assert_eq!(settings_from_hello(&Message::HelloDenied, 1920, 1080), None);
    }
}
