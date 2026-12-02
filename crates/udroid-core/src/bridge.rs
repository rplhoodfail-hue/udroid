//! Lapisan jembatan untuk Android (Fase 1): semua logika yang dipanggil Kotlin lewat JNI
//! ditaruh di sini sebagai fungsi murni (String in -> String/Vec out), jadi bisa dites di
//! PC/Termux. Crate `udroid-jni` hanya membungkus fungsi-fungsi ini.
//!
//! Format langkah pemasangan (satu elemen array per langkah), dipisah karakter `SEP` (U+001F):
//!   elemen 0   : `PLAN SEP <rootfs_dir> SEP <total_bobot>`
//!   elemen 1.. : `<JENIS> SEP <label> SEP <bobot> SEP <field...>`
//! JENIS & field:
//!   CREATE_DIRS  paths...
//!   DOWNLOAD     url, dest
//!   VERIFY       path, expected_hex
//!   EXTRACT      archive, dest
//!   WRITE_FILE   rootfs, rel_path, content
//!   RUN          command
//!   REMOVE       path

use crate::distro::{Arch, Distro};
use crate::installer::{find_checksum, InstallError, InstallPlan, InstallStep};
use crate::proot::ProotConfig;

/// Pemisah field (Unit Separator). Tidak muncul di path/URL/isi berkas kita.
pub const SEP: char = '\u{1f}';

/// Tar bawaan Android (toybox), dijalankan di bawah proot untuk mengekstrak rootfs.
pub const ANDROID_TAR: &str = "/system/bin/tar";

pub fn tarball_name_for_abi(abi: &str) -> Option<String> {
    let arch = Arch::from_abi(abi)?;
    Some(Distro::default_ubuntu().tarball_name(arch))
}

pub fn checksums_url() -> String {
    Distro::default_ubuntu().checksums_url()
}

/// Ambil hash tarball untuk `abi` dari isi berkas SHA256SUMS.
pub fn find_tarball_checksum(sums: &str, abi: &str) -> Option<String> {
    find_checksum(sums, &tarball_name_for_abi(abi)?)
}

fn build_plan(base_dir: &str, abi: &str, expected_sha256: &str) -> Result<InstallPlan, String> {
    let arch = Arch::from_abi(abi).ok_or_else(|| format!("ABI tidak didukung: {}", abi))?;
    InstallPlan::new(base_dir, &Distro::default_ubuntu(), arch, expected_sha256).map_err(|e| match e {
        InstallError::EmptyBaseDir => "Folder dasar kosong".to_string(),
        InstallError::BadChecksum => "Checksum tidak valid (harus 64 karakter hex)".to_string(),
    })
}

fn encode_step(step: &InstallStep) -> String {
    let (kind, fields): (&str, Vec<String>) = match step {
        InstallStep::CreateDirs { paths } => ("CREATE_DIRS", paths.clone()),
        InstallStep::Download { url, dest } => ("DOWNLOAD", vec![url.clone(), dest.clone()]),
        InstallStep::VerifyChecksum { path, expected_hex } => {
            ("VERIFY", vec![path.clone(), expected_hex.clone()])
        }
        InstallStep::Extract { archive, dest } => ("EXTRACT", vec![archive.clone(), dest.clone()]),
        InstallStep::WriteFile { rootfs, rel_path, content } => {
            ("WRITE_FILE", vec![rootfs.clone(), rel_path.clone(), content.clone()])
        }
        InstallStep::RunInRootfs { command } => ("RUN", vec![command.clone()]),
        InstallStep::Remove { path } => ("REMOVE", vec![path.clone()]),
    };
    let mut parts: Vec<String> = vec![kind.to_string(), step.label().to_string(), step.weight().to_string()];
    parts.extend(fields);
    parts.join(SEP.to_string().as_str())
}

/// Susun rencana pemasangan dalam bentuk array string (lihat format di atas).
pub fn plan_install(base_dir: &str, abi: &str, expected_sha256: &str) -> Result<Vec<String>, String> {
    let plan = build_plan(base_dir, abi, expected_sha256)?;
    let mut out = Vec::with_capacity(plan.steps.len() + 1);
    out.push(format!("PLAN{sep}{}{sep}{}", plan.rootfs_dir, plan.total_weight(), sep = SEP));
    out.extend(plan.steps.iter().map(encode_step));
    Ok(out)
}

/// Progres keseluruhan 0..=100. `step` negatif dianggap 0.
pub fn overall_percent(
    base_dir: &str,
    abi: &str,
    expected_sha256: &str,
    step: i32,
    fraction: f32,
) -> Result<u8, String> {
    let plan = build_plan(base_dir, abi, expected_sha256)?;
    Ok(plan.overall_percent(step.max(0) as usize, fraction))
}

fn non_empty(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|v| !v.is_empty())
}

/// Argumen untuk menjalankan shell Ubuntu di proot.
/// `command` = None/kosong -> shell login interaktif; selain itu `bash -lc <command>`.
pub fn proot_shell_args(
    proot_bin: &str,
    rootfs: &str,
    shared_storage: Option<&str>,
    x11_dir: Option<&str>,
    command: Option<&str>,
) -> Vec<String> {
    let mut cfg = ProotConfig::new(proot_bin, rootfs);
    if let Some(s) = non_empty(shared_storage) {
        cfg = cfg.with_shared_storage(s);
    }
    if let Some(x) = non_empty(x11_dir) {
        cfg = cfg.with_x11_socket(x);
    }
    let mut args = cfg.args();
    if let Some(c) = non_empty(command) {
        args.pop(); // buang "--login"
        args.push("-lc".to_string());
        args.push(c.to_string());
    }
    args
}

/// Argumen untuk mengekstrak tarball rootfs. Hard link diubah jadi symlink oleh proot
/// (Android melarang link() di data app).
pub fn proot_extract_args(proot_bin: &str, archive: &str, dest: &str) -> Vec<String> {
    vec![
        proot_bin.to_string(),
        "--link2symlink".to_string(),
        "-0".to_string(),
        ANDROID_TAR.to_string(),
        "-xzf".to_string(),
        archive.to_string(),
        "-C".to_string(),
        dest.to_string(),
    ]
}

/// Variabel lingkungan yang wajib saat menjalankan proot dari app Android.
/// `tmp_dir`: folder tulis untuk proot; `loader`: path `libproot-loader.so`.
pub fn proot_env(tmp_dir: &str, loader: &str) -> Vec<String> {
    vec![
        format!("PROOT_TMP_DIR={}", tmp_dir),
        format!("PROOT_LOADER={}", loader),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn fields(s: &str) -> Vec<&str> {
        s.split(SEP).collect()
    }

    #[test]
    fn rencana_pemasangan_arm64() {
        let p = plan_install("/data/x/files", "arm64-v8a", SHA).unwrap();
        assert_eq!(p.len(), 8); // PLAN + 7 langkah
        let head = fields(&p[0]);
        assert_eq!(head, vec!["PLAN", "/data/x/files/rootfs/ubuntu-24.04-arm64", "100"]);

        let create = fields(&p[1]);
        assert_eq!(create[0], "CREATE_DIRS");
        assert_eq!(create[1], "Menyiapkan folder");
        assert_eq!(create[2], "1");
        assert_eq!(create.len(), 5); // jenis, label, bobot, 2 path

        let dl = fields(&p[2]);
        assert_eq!(dl[0], "DOWNLOAD");
        assert!(dl[3].ends_with("ubuntu-base-24.04.5-base-arm64.tar.gz"));

        assert_eq!(fields(&p[3])[0], "VERIFY");
        assert_eq!(fields(&p[4])[0], "EXTRACT");
        assert_eq!(fields(&p[5])[0], "WRITE_FILE");
        assert_eq!(fields(&p[6])[0], "RUN");
        assert_eq!(fields(&p[7])[0], "REMOVE");
    }

    #[test]
    fn rencana_gagal_dengan_pesan_jelas() {
        assert!(plan_install("/d", "mips", SHA).unwrap_err().contains("mips"));
        assert!(plan_install("/d", "arm64-v8a", "pendek").unwrap_err().contains("Checksum"));
        assert!(plan_install("", "arm64-v8a", SHA).unwrap_err().contains("Folder"));
    }

    #[test]
    fn persen_dan_langkah_negatif() {
        assert_eq!(overall_percent("/d", "arm64-v8a", SHA, 0, 0.0), Ok(0));
        // bobot: 1 + 40*0,5 = 21 dari 100
        assert_eq!(overall_percent("/d", "arm64-v8a", SHA, 1, 0.5), Ok(21));
        assert_eq!(overall_percent("/d", "arm64-v8a", SHA, -5, 0.0), Ok(0));
        assert_eq!(overall_percent("/d", "arm64-v8a", SHA, 99, 0.0), Ok(100));
        assert!(overall_percent("/d", "mips", SHA, 0, 0.0).is_err());
    }

    #[test]
    fn nama_tarball_dan_checksum_dari_abi() {
        assert_eq!(
            tarball_name_for_abi("armeabi-v7a").as_deref(),
            Some("ubuntu-base-24.04.5-base-armhf.tar.gz")
        );
        assert_eq!(tarball_name_for_abi("mips"), None);
        let sums = format!("{}  ubuntu-base-24.04.5-base-arm64.tar.gz\n", SHA);
        assert_eq!(find_tarball_checksum(&sums, "arm64-v8a").as_deref(), Some(SHA));
        assert_eq!(find_tarball_checksum(&sums, "x86_64"), None);
        assert!(checksums_url().ends_with("/24.04/release/SHA256SUMS"));
    }

    #[test]
    fn shell_interaktif_dan_perintah() {
        let a = proot_shell_args("/p", "/r", None, None, None);
        assert_eq!(a.last().unwrap(), "--login");

        let b = proot_shell_args("/p", "/r", None, None, Some("lsb_release -a"));
        let n = b.len();
        assert_eq!(b[n - 3..], ["/bin/bash", "-lc", "lsb_release -a"]);
        assert!(!b.contains(&"--login".to_string()));

        // string kosong/spasi = interaktif
        let c = proot_shell_args("/p", "/r", None, None, Some("   "));
        assert_eq!(c.last().unwrap(), "--login");
    }

    #[test]
    fn shell_dengan_storage_dan_x11() {
        let a = proot_shell_args("/p", "/r", Some("/storage/emulated/0"), Some("/d/x11"), None);
        assert!(a.contains(&"/storage/emulated/0:/sdcard".to_string()));
        assert!(a.contains(&"/d/x11:/tmp/.X11-unix".to_string()));
        let b = proot_shell_args("/p", "/r", Some(""), Some(" "), None);
        assert!(!b.iter().any(|x| x.ends_with(":/sdcard")));
    }

    #[test]
    fn argumen_ekstrak_dan_env() {
        let a = proot_extract_args("/p", "/t/u.tar.gz", "/rootfs");
        assert_eq!(
            a,
            vec!["/p", "--link2symlink", "-0", "/system/bin/tar", "-xzf", "/t/u.tar.gz", "-C", "/rootfs"]
        );
        assert_eq!(
            proot_env("/tmp/p", "/lib/libproot-loader.so"),
            vec!["PROOT_TMP_DIR=/tmp/p", "PROOT_LOADER=/lib/libproot-loader.so"]
        );
    }
}
