/// Membangun argumen untuk menjalankan proot. Murni string, tidak mengeksekusi apa pun,
/// jadi bisa dites di PC. Eksekusi dilakukan oleh lapisan Android.
#[derive(Debug, Clone)]
pub struct ProotConfig {
    pub proot_bin: String,
    pub rootfs: String,
    pub binds: Vec<(String, String)>,
    pub workdir: String,
    pub env: Vec<(String, String)>,
    pub login_shell: String,
}

impl ProotConfig {
    pub fn new(proot_bin: &str, rootfs: &str) -> Self {
        ProotConfig {
            proot_bin: proot_bin.into(),
            rootfs: rootfs.into(),
            binds: vec![
                ("/dev".into(), "/dev".into()),
                ("/proc".into(), "/proc".into()),
                ("/sys".into(), "/sys".into()),
            ],
            workdir: "/root".into(),
            env: vec![
                ("HOME".into(), "/root".into()),
                ("TERM".into(), "xterm-256color".into()),
                ("LANG".into(), "C.UTF-8".into()),
                (
                    "PATH".into(),
                    "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin".into(),
                ),
            ],
            login_shell: "/bin/bash".into(),
        }
    }

    /// Akses penyimpanan internal: /sdcard di Android -> /sdcard di Ubuntu.
    pub fn with_shared_storage(mut self, host_path: &str) -> Self {
        self.binds.push((host_path.into(), "/sdcard".into()));
        self
    }

    /// Socket X11 dari server kita -> /tmp/.X11-unix di Ubuntu.
    pub fn with_x11_socket(mut self, host_dir: &str) -> Self {
        self.binds.push((host_dir.into(), "/tmp/.X11-unix".into()));
        self.env.push(("DISPLAY".into(), ":0".into()));
        self
    }

    pub fn args(&self) -> Vec<String> {
        let mut a: Vec<String> = vec![
            self.proot_bin.clone(),
            "--link2symlink".into(),
            "-0".into(),
            "-r".into(),
            self.rootfs.clone(),
        ];
        for (h, g) in &self.binds {
            a.push("-b".into());
            a.push(if h == g { h.clone() } else { format!("{}:{}", h, g) });
        }
        a.push("-w".into());
        a.push(self.workdir.clone());
        a.push("/usr/bin/env".into());
        a.push("-i".into());
        for (k, v) in &self.env {
            a.push(format!("{}={}", k, v));
        }
        a.push(self.login_shell.clone());
        a.push("--login".into());
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_args() {
        let a = ProotConfig::new("/data/proot", "/data/rootfs").args();
        assert_eq!(a[0], "/data/proot");
        assert!(a.contains(&"-0".to_string()));
        let r = a.iter().position(|x| x == "-r").unwrap();
        assert_eq!(a[r + 1], "/data/rootfs");
        assert_eq!(a.last().unwrap(), "--login");
    }

    #[test]
    fn storage_and_x11_binds() {
        let a = ProotConfig::new("p", "r")
            .with_shared_storage("/storage/emulated/0")
            .with_x11_socket("/data/x11")
            .args();
        assert!(a.contains(&"/storage/emulated/0:/sdcard".to_string()));
        assert!(a.contains(&"/data/x11:/tmp/.X11-unix".to_string()));
        assert!(a.contains(&"DISPLAY=:0".to_string()));
    }
}
