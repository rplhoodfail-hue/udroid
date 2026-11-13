/// Arsitektur CPU Android yang didukung.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Arch {
    Arm64,
    Armhf,
    Amd64,
}

impl Arch {
    /// Dari nama ABI Android (Build.SUPPORTED_ABIS).
    pub fn from_abi(abi: &str) -> Option<Arch> {
        match abi {
            "arm64-v8a" => Some(Arch::Arm64),
            "armeabi-v7a" => Some(Arch::Armhf),
            "x86_64" => Some(Arch::Amd64),
            _ => None,
        }
    }
    pub fn ubuntu_name(&self) -> &'static str {
        match self {
            Arch::Arm64 => "arm64",
            Arch::Armhf => "armhf",
            Arch::Amd64 => "amd64",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Distro {
    pub name: String,
    /// Nomor rilis, mis. "24.04"
    pub release: String,
    /// Versi patch pada nama file, mis. "24.04.1"
    /// (cek versi terbaru di cdimage.ubuntu.com sebelum dipakai)
    pub tarball_version: String,
}

impl Distro {
    pub fn ubuntu_lts(release: &str, patch_version: &str) -> Distro {
        Distro {
            name: "Ubuntu".into(),
            release: release.into(),
            tarball_version: patch_version.into(),
        }
    }

    pub fn download_url(&self, arch: Arch) -> String {
        format!(
            "https://cdimage.ubuntu.com/ubuntu-base/releases/{rel}/release/ubuntu-base-{ver}-base-{arch}.tar.gz",
            rel = self.release,
            ver = self.tarball_version,
            arch = arch.ubuntu_name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_mapping() {
        assert_eq!(Arch::from_abi("arm64-v8a"), Some(Arch::Arm64));
        assert_eq!(Arch::from_abi("mips"), None);
    }

    #[test]
    fn url_format() {
        let d = Distro::ubuntu_lts("24.04", "24.04.1");
        assert_eq!(
            d.download_url(Arch::Arm64),
            "https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/ubuntu-base-24.04.1-base-arm64.tar.gz"
        );
    }
}
