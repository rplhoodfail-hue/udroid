//! Logika installer rootfs. Murni data + perhitungan, tanpa I/O jaringan/berkas,
//! jadi bisa dites di PC. Lapisan Android yang menjalankan tiap `InstallStep`.
use crate::distro::{Arch, Distro};

// ---------------------------------------------------------------- SHA-256

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 bertahap, supaya berkas besar (puluhan MB) bisa dihitung per potongan
/// tanpa dimuat seluruhnya ke memori.
pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (s, v) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                Self::compress(&mut self.state, &block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            Self::compress(&mut self.state, &block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);
        let mut pad = vec![0x80u8];
        let rem = (self.buf_len + 1) % 64;
        let zeros = if rem <= 56 { 56 - rem } else { 120 - rem };
        pad.extend(std::iter::repeat(0u8).take(zeros));
        pad.extend_from_slice(&bit_len.to_be_bytes());
        // `update` menambah total_len, tapi bit_len sudah dihitung di atas.
        self.update(&pad);
        let mut out = [0u8; 32];
        for (i, v) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    to_hex(&h.finalize())
}

pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

/// Bandingkan dua hash hex tanpa peduli huruf besar/kecil, waktu-konstan.
pub fn checksum_matches(actual_hex: &str, expected_hex: &str) -> bool {
    let a = actual_hex.trim().to_ascii_lowercase();
    let e = expected_hex.trim().to_ascii_lowercase();
    if a.len() != e.len() || a.len() != 64 {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(e.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Cari hash untuk `filename` di isi berkas SHA256SUMS Ubuntu
/// (format tiap baris: `<64 hex> *<nama>` atau `<64 hex>  <nama>`).
pub fn find_checksum(sums: &str, filename: &str) -> Option<String> {
    for line in sums.lines() {
        let line = line.trim();
        let (hash, rest) = match line.split_once(char::is_whitespace) {
            Some(p) => p,
            None => continue,
        };
        let name = rest.trim_start().trim_start_matches('*');
        if name == filename && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

// ---------------------------------------------------------------- Rencana

#[derive(Debug, Clone, PartialEq)]
pub enum InstallStep {
    /// Buat folder (rekursif).
    CreateDirs { paths: Vec<String> },
    /// Unduh `url` ke `dest`.
    Download { url: String, dest: String },
    /// Hitung SHA-256 `path` lalu bandingkan dengan `expected_hex`.
    VerifyChecksum { path: String, expected_hex: String },
    /// Ekstrak tar.gz ke `dest` (tanpa izin hard link; pakai symlink).
    Extract { archive: String, dest: String },
    /// Tulis berkas teks di dalam rootfs (path relatif terhadap rootfs).
    WriteFile { rootfs: String, rel_path: String, content: String },
    /// Jalankan perintah di dalam proot (mis. apt install xkb-data).
    RunInRootfs { command: String },
    /// Hapus berkas sementara.
    Remove { path: String },
}

impl InstallStep {
    /// Teks ramah pengguna (sesuai UI_GUIDE: tanpa istilah teknis).
    pub fn label(&self) -> &'static str {
        match self {
            InstallStep::CreateDirs { .. } => "Menyiapkan folder",
            InstallStep::Download { .. } => "Mengunduh Ubuntu",
            InstallStep::VerifyChecksum { .. } => "Memeriksa keutuhan berkas",
            InstallStep::Extract { .. } => "Memasang Ubuntu",
            InstallStep::WriteFile { .. } => "Menulis pengaturan",
            InstallStep::RunInRootfs { .. } => "Menyiapkan paket tambahan",
            InstallStep::Remove { .. } => "Membersihkan berkas sementara",
        }
    }

    /// Bobot relatif terhadap total waktu (unduh & ekstrak paling lama).
    pub fn weight(&self) -> u32 {
        match self {
            InstallStep::CreateDirs { .. } => 1,
            InstallStep::Download { .. } => 40,
            InstallStep::VerifyChecksum { .. } => 4,
            InstallStep::Extract { .. } => 35,
            InstallStep::WriteFile { .. } => 1,
            InstallStep::RunInRootfs { .. } => 18,
            InstallStep::Remove { .. } => 1,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum InstallError {
    EmptyBaseDir,
    BadChecksum,
}

#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub rootfs_dir: String,
    pub download_path: String,
    pub steps: Vec<InstallStep>,
}

/// Isi /etc/resolv.conf supaya DNS jalan di dalam proot.
pub const RESOLV_CONF: &str = "nameserver 8.8.8.8\nnameserver 1.1.1.1\n";

impl InstallPlan {
    /// Susun rencana pemasangan.
    /// `base_dir`: folder data app (mis. /data/data/<pkg>/files).
    /// `expected_sha256`: hash tarball dari SHA256SUMS resmi Ubuntu.
    pub fn new(
        base_dir: &str,
        distro: &Distro,
        arch: Arch,
        expected_sha256: &str,
    ) -> Result<InstallPlan, InstallError> {
        let base = base_dir.trim_end_matches('/');
        if base.is_empty() {
            return Err(InstallError::EmptyBaseDir);
        }
        let expected = expected_sha256.trim().to_ascii_lowercase();
        if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(InstallError::BadChecksum);
        }

        let rootfs = format!("{}/rootfs/ubuntu-{}-{}", base, distro.release, arch.ubuntu_name());
        let tmp_dir = format!("{}/tmp", base);
        let url = distro.download_url(arch);
        let file_name = url.rsplit('/').next().unwrap_or("rootfs.tar.gz").to_string();
        let download = format!("{}/{}", tmp_dir, file_name);

        let steps = vec![
            InstallStep::CreateDirs {
                paths: vec![tmp_dir.clone(), rootfs.clone()],
            },
            InstallStep::Download {
                url,
                dest: download.clone(),
            },
            InstallStep::VerifyChecksum {
                path: download.clone(),
                expected_hex: expected,
            },
            InstallStep::Extract {
                archive: download.clone(),
                dest: rootfs.clone(),
            },
            InstallStep::WriteFile {
                rootfs: rootfs.clone(),
                rel_path: "etc/resolv.conf".into(),
                content: RESOLV_CONF.into(),
            },
            // xkb-data dibutuhkan X server (hindari error xkbcomp), lihat HANDOFF.
            InstallStep::RunInRootfs {
                command: "apt-get update && apt-get install -y xkb-data".into(),
            },
            InstallStep::Remove {
                path: download.clone(),
            },
        ];

        Ok(InstallPlan {
            rootfs_dir: rootfs,
            download_path: download,
            steps,
        })
    }

    pub fn total_weight(&self) -> u32 {
        self.steps.iter().map(|s| s.weight()).sum()
    }

    /// Progres keseluruhan 0..=100.
    /// `step_index`: langkah yang sedang berjalan; `step_fraction`: 0.0..=1.0 di langkah itu.
    pub fn overall_percent(&self, step_index: usize, step_fraction: f32) -> u8 {
        let total = self.total_weight();
        if total == 0 {
            return 100;
        }
        if step_index >= self.steps.len() {
            return 100;
        }
        let done: u32 = self.steps[..step_index].iter().map(|s| s.weight()).sum();
        let frac = if step_fraction.is_nan() {
            0.0
        } else {
            step_fraction.clamp(0.0, 1.0)
        };
        let cur = self.steps[step_index].weight() as f32 * frac;
        let pct = (done as f32 + cur) * 100.0 / total as f32;
        pct.round().clamp(0.0, 100.0) as u8
    }
}

/// Apakah rootfs sudah terpasang? Dipanggil dengan hasil cek keberadaan berkas
/// penting (disuplai lapisan Android, karena modul ini tidak menyentuh disk).
pub fn is_installed(has_bin_bash: bool, has_etc_os_release: bool) -> bool {
    has_bin_bash && has_etc_os_release
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn plan() -> InstallPlan {
        let d = Distro::ubuntu_lts("24.04", "24.04.1");
        InstallPlan::new("/data/app/files/", &d, Arch::Arm64, ABC).unwrap()
    }

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(sha256_hex(b""), EMPTY);
        assert_eq!(sha256_hex(b"abc"), ABC);
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn sha256_chunked_equals_whole() {
        let data: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
        let whole = sha256_hex(&data);
        let mut h = Sha256::new();
        for chunk in data.chunks(37) {
            h.update(chunk);
        }
        assert_eq!(to_hex(&h.finalize()), whole);
    }

    #[test]
    fn sha256_million_a() {
        let mut h = Sha256::new();
        let block = [b'a'; 1000];
        for _ in 0..1000 {
            h.update(&block);
        }
        assert_eq!(
            to_hex(&h.finalize()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn checksum_compare() {
        assert!(checksum_matches(ABC, &ABC.to_uppercase()));
        assert!(!checksum_matches(ABC, EMPTY));
        assert!(!checksum_matches("abc", "abc")); // bukan 64 karakter
    }

    #[test]
    fn find_checksum_in_sums_file() {
        let sums = format!(
            "{e} *ubuntu-base-24.04.1-base-amd64.tar.gz\n{a}  ubuntu-base-24.04.1-base-arm64.tar.gz\n",
            e = EMPTY,
            a = ABC
        );
        assert_eq!(
            find_checksum(&sums, "ubuntu-base-24.04.1-base-arm64.tar.gz").as_deref(),
            Some(ABC)
        );
        assert_eq!(
            find_checksum(&sums, "ubuntu-base-24.04.1-base-amd64.tar.gz").as_deref(),
            Some(EMPTY)
        );
        assert_eq!(find_checksum(&sums, "tidak-ada.tar.gz"), None);
    }

    #[test]
    fn plan_paths_and_order() {
        let p = plan();
        assert_eq!(p.rootfs_dir, "/data/app/files/rootfs/ubuntu-24.04-arm64");
        assert_eq!(
            p.download_path,
            "/data/app/files/tmp/ubuntu-base-24.04.1-base-arm64.tar.gz"
        );
        assert!(matches!(p.steps[0], InstallStep::CreateDirs { .. }));
        assert!(matches!(p.steps[1], InstallStep::Download { .. }));
        assert!(matches!(p.steps[2], InstallStep::VerifyChecksum { .. }));
        assert!(matches!(p.steps[3], InstallStep::Extract { .. }));
        assert!(matches!(p.steps.last().unwrap(), InstallStep::Remove { .. }));
    }

    #[test]
    fn plan_installs_xkb_data() {
        let p = plan();
        assert!(p.steps.iter().any(|s| matches!(
            s,
            InstallStep::RunInRootfs { command } if command.contains("xkb-data")
        )));
    }

    #[test]
    fn plan_rejects_bad_input() {
        let d = Distro::ubuntu_lts("24.04", "24.04.1");
        assert_eq!(
            InstallPlan::new("", &d, Arch::Arm64, ABC).unwrap_err(),
            InstallError::EmptyBaseDir
        );
        assert_eq!(
            InstallPlan::new("/x", &d, Arch::Arm64, "zzz").unwrap_err(),
            InstallError::BadChecksum
        );
    }

    #[test]
    fn progress_is_monotonic_and_bounded() {
        let p = plan();
        assert_eq!(p.overall_percent(0, 0.0), 0);
        assert_eq!(p.overall_percent(p.steps.len(), 0.0), 100);
        let mut last = 0;
        for i in 0..p.steps.len() {
            for f in [0.0, 0.5, 1.0] {
                let v = p.overall_percent(i, f);
                assert!(v >= last && v <= 100);
                last = v;
            }
        }
        // pecahan di luar rentang / NaN tidak merusak hasil
        assert_eq!(p.overall_percent(1, 5.0), p.overall_percent(1, 1.0));
        assert_eq!(p.overall_percent(1, f32::NAN), p.overall_percent(1, 0.0));
    }

    #[test]
    fn installed_detection() {
        assert!(is_installed(true, true));
        assert!(!is_installed(true, false));
    }

    #[test]
    fn step_labels_are_user_friendly() {
        assert_eq!(plan().steps[3].label(), "Memasang Ubuntu");
    }
}
