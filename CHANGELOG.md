# CHANGELOG
Format: tanggal - perubahan - file terkait. Tambahkan entri baru di paling atas.

## 2026-12-02 - Perbaikan script proot (dependensi libandroid-shmem)
- Uji di HP: unduh + verifikasi SHA-256 sukses; ekstrak gagal: `libandroid-shmem.so not found` (proot Termux
  butuh libandroid-shmem selain libtalloc).
- `scripts/collect-proot-termux.sh`: kini menelusuri dependensi secara rekursif (NEEDED), menyalin yang ada di
  `$PREFIX/lib` (bukan lib sistem) sebagai `lib*.so`, mengganti nama dependensi & soname dengan patchelf,
  lalu mencetak dependensi tiap berkas. Memasang `libandroid-shmem` otomatis.

## 2026-12-02 - Fase 1c (+1d sementara): installer Kotlin
- Konfirmasi di HP (arm64-v8a): build CI hijau, JNI termuat, layar awal tampil "Inti siap".
- Baru `Proot.kt` (path binary di nativeLibraryDir, env proot + `LD_LIBRARY_PATH`, `findRootfs`),
  `Installer.kt` (menjalankan rencana dari Rust: unduh dengan progres, SHA-256, ekstrak lewat proot,
  tulis resolv.conf (hapus symlink dulu), apt di proot, bersih-bersih; batal; error ramah).
  Ekstrak dianggap berhasil bila `usr/bin/bash` ada walau tar keluar non-nol; langkah apt yang gagal
  hanya jadi peringatan (rootfs tetap bisa dipakai).
- `MainActivity.kt`: tombol Pasang -> progres + Batal; "Buka Ubuntu" menjalankan
  `lsb_release -a || cat /etc/os-release` dan menampilkan hasilnya (terminal interaktif menyusul).
  Catatan: ubuntu-base tidak menyertakan `lsb_release`, jadi dipakai cadangan `os-release`.
- Baru `scripts/collect-proot-termux.sh` (jalankan di Termux): salin proot, loader, libtalloc ke
  `android/proot-libs/arm64-v8a/` (patchelf agar nama jadi lib*.so).
- `.github/workflows/android.yml`: salin `android/proot-libs/` ke `jniLibs` sebelum Gradle.
- CATATAN: belum pernah dijalankan di perangkat. proot berlisensi GPLv2 (sesuai GPLv3 app); sertakan sumbernya saat rilis.

## 2026-12-02 - Fase 1b + 1e: proyek Gradle, layar awal, CI
- Hasil `cargo test -p udroid-core` di Termux: 54 tes hijau (termasuk `encoder` dan `bridge`).
- Baru proyek Gradle di `android/`: `settings.gradle.kts`, `build.gradle.kts` (AGP 8.7.3, Kotlin 2.0.21),
  `gradle.properties`, `app/build.gradle.kts` (minSdk 26, targetSdk 28, 3 ABI, `useLegacyPackaging = true`
  agar `.so` bisa dieksekusi), `AndroidManifest.xml` (izin INTERNET), tema terang/gelap mengikuti sistem.
- Baru `MainActivity.kt`: layar awal (kartu "Pasang Ubuntu"/"Buka Ubuntu" + "Jalankan sebagai Extended"
  nonaktif) dan uji JNI (menampilkan ABI + nama tarball dari Rust; pesan ramah bila pustaka gagal dimuat).
  Tombol Pasang masih Toast (logika di Fase 1c).
- Baru `.github/workflows/android.yml`: tes core, build `.so` (cargo-ndk), `gradle assembleDebug`
  (Gradle 8.10.2 tanpa wrapper), unggah APK debug sebagai artifact.
- CATATAN: Gradle/Kotlin/CI BELUM pernah dijalankan; build pertama di GitHub mungkin butuh perbaikan kecil.
  `udroid-jni` baru pertama kali dikompilasi di CI.

## 2026-12-02 - Fase 1a: jembatan JNI (Rust <-> Kotlin)
- Baru `udroid-core/src/bridge.rs` (+ `pub mod bridge;` di `lib.rs`): fungsi murni yang dipanggil Kotlin:
  `plan_install` (rencana pemasangan sebagai array string, pemisah U+001F), `overall_percent`,
  `find_tarball_checksum`, `proot_shell_args` (shell interaktif atau `bash -lc <perintah>`),
  `proot_extract_args` (`proot --link2symlink -0 /system/bin/tar -xzf ...`), `proot_env`
  (`PROOT_TMP_DIR`, `PROOT_LOADER`). 7 tes.
- Baru crate `crates/udroid-jni` (cdylib `libudroid_jni.so`, dependency `jni 0.21`): pembungkus tipis,
  tanpa logika. Terdaftar di `members` pada `Cargo.toml` root.
- Baru `android/app/src/main/java/dev/udroid/app/Native.kt` (package `dev.udroid.app`, ganti bila perlu
  sekaligus nama fungsi `Java_dev_udroid_app_Native_*` di Rust).
- Baru `scripts/build-android-rust.sh` (cargo-ndk, 3 ABI, API 26) dan `.gitignore`.
- CATATAN: sesi ini tidak punya cargo/NDK: `bridge.rs` & `udroid-jni` BELUM dikompilasi/dites.
  Jalankan `cargo test -p udroid-core` di Termux (crate jni butuh unduh dependency; build .so di PC/CI).

## 2026-12-02 - Core langkah 6
- Baru `udroid-core/src/encoder.rs`: `ClientCaps`, `EncoderSettings`, `plan_encoder()` dan `settings_from_hello()`.
  Resolusi dimuat ke batas decoder & layar klien (tanpa memperbesar, rasio terjaga, dimensi genap, kotak decoder
  diputar mengikuti orientasi host), fps dibatasi 1..60 (0 = 30), bitrate ~0,07 bit/piksel/frame dijepit 0,5-12 Mbps,
  keyframe tiap 2 detik. Nilai 0 dari klien = tidak diketahui -> default aman 1280x720@30. 10 tes.
- `udroid-core/src/lib.rs` menambah `pub mod encoder;`.
- CATATAN: sesi ini tidak punya cargo, jadi tes BELUM dijalankan. Jalankan `cargo test` di Termux dulu.
- Core (langkah 1-6) selesai. Berikutnya Fase 1 (Gradle + JNI).

## 2026-11-13 - Versi tarball Ubuntu
- Dicek di cdimage.ubuntu.com: tarball terbaru 24.04.5 (patch 24.04.1/.2 sudah dihapus dari folder `release`, akan 404).
- `distro.rs`: tambah `DEFAULT_RELEASE`, `DEFAULT_PATCH_VERSION` (24.04.5), `Distro::default_ubuntu()`,
  `tarball_name()`, `checksums_url()`; `download_url()` memakainya. +1 tes.

## 2026-11-13 - Aturan kerja
- `HANDOFF.md`: tambah aturan kerja (tanpa zip; setiap perubahan disertai `cargo test && git add . && git commit`).

## 2026-11-13 - Core langkah 5
- Baru `udroid-core/src/installer.rs`: `InstallPlan` (langkah: buat folder, unduh, verifikasi checksum, ekstrak,
  tulis resolv.conf, `apt-get install xkb-data` di proot, hapus tmp), `InstallStep` dengan label ramah pengguna & bobot,
  `overall_percent` (progres 0..100, aman untuk NaN/di luar rentang), SHA-256 bertahap tanpa dependency,
  `checksum_matches` (waktu-konstan), `find_checksum` (parser SHA256SUMS), `is_installed`. 11 tes.
- `udroid-core/src/lib.rs` menambah `pub mod installer;`.
- CATATAN: sesi ini tidak punya cargo, jadi tes BELUM dijalankan. Jalankan `cargo test` di Termux dulu.

## 2026-11-13 - Core langkah 4
- Protokol: tambah `percent_encode`, `percent_decode`, `build_connect_uri`; `parse_connect_uri` kini men-decode nilai
  (SSID/password boleh berisi spasi, &, =, %). +2 tes. (`udroid-protocol/src/lib.rs`)
- Baru `udroid-core/src/pairing.rs`: `generate_pin` (6 digit, rejection sampling, sumber acak dari pemanggil),
  `is_valid_pin`, `make_pairing_uri` (validasi IPv4/port/PIN, mode LAN tanpa SSID). 7 tes.
- `udroid-core/src/lib.rs` menambah `pub mod pairing;`.

## 2026-11-13 - Core langkah 3
- Baru `udroid-core/src/session.rs`: state machine sesi (`Session`) dengan handshake PIN waktu-konstan,
  batas 3 percobaan PIN, tolak versi protokol salah, tolak pesan di luar urutan, teruskan input, balas Ping.
  `SingleClientGate` memastikan hanya satu klien. 9 tes.
- `udroid-core/src/lib.rs` menambah `pub mod session;`.
- Keputusan: mode lokal (non-Extended) menanamkan Termux:X11 (fork, GPLv3) ke dalam app; server dijalankan
  dari APK sendiri lewat app_process. Aplikasi jadi GPLv3. Min Android 8 untuk Main.

## 2026-11-13 - Core langkah 1 & 2
- Protokol v2: pesan `Hello` kini membawa `max_w`, `max_h`, `max_fps` (kemampuan decoder tablet 32-bit). VERSION = 2. (`crates/udroid-protocol/src/lib.rs`)
- Baru `udroid-core/src/input.rs`: `translate()` mengubah `InputEvent` jadi `X11Action` (gerak absolut, tombol mouse, scroll, keyboard Android->evdev->X11) + 5 tes.
- `udroid-core` kini bergantung pada `udroid-protocol` (`Cargo.toml`, `lib.rs` menambah `pub mod input;`).

## 2026-11-13 - Fase 0
- Cargo workspace, `udroid-protocol`, `udroid-core` (distro, proot), dokumen awal.
- `cargo test` di Termux: 9 tes lulus.
