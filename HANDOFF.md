# HANDOFF - Udroid (Ubuntu di Android, Rust)

> Baca file ini dulu di sesi chatbot baru. Perbarui setiap selesai satu langkah.

## Aturan kerja (wajib diikuti di setiap sesi)
- Jangan kirim zip. Kirim hanya file yang berubah, plus `CHANGELOG.md` dan `HANDOFF.md` yang diperbarui.
- Setiap perubahan harus disertai perintah: `cargo test && git add . && git commit -m "alasan"`

## Tujuan
Aplikasi Android: Ubuntu via proot + X11 + akselerasi GPU + akses storage/USB.
Dua mode: **Main** (host, min Android 8) dan **Extended** (tablet/HP kedua, min API 19, target 32-bit)
yang menampilkan layar host lewat H.264 dan mengirim balik input.

## Keputusan arsitektur
| Hal | Keputusan | Alasan |
|---|---|---|
| Streaming | MediaCodec H.264 -> TCP/UDP mentah, BUKAN VLC | VLC latensi tinggi & tanpa input |
| Input | Channel terpisah, koordinat ternormalisasi 0..65535 | Bebas resolusi |
| Koneksi | Hotspot host + QR `udroid://connect?...` + PIN | Mirip SHAREit |
| Bahasa | Rust (inti), Kotlin (Main), Java tipis (Extended, API 19, 32-bit) | Rust/NDK modern min API 21 |
| X11 lokal | Fork Termux:X11 ditanam di app; server via `app_process` dari APK sendiri | Sudah matang; satu APK |
| Lisensi | GPLv3 (konsekuensi menanam Termux:X11) | Wajib |
| GPU | virglrenderer/Zink (non-root), chroot jika root | Bionic vs glibc |
| Target SDK | 28 | Android 10+ blokir exec dari data app |
| Extended 32-bit | Hello membawa max_w/max_h/max_fps; host sesuaikan encoder | Decoder tablet lama terbatas |
| Rootfs | Perlu paket `xkb-data` di Ubuntu untuk X server | Hindari error xkbcomp |

## Struktur
- `crates/udroid-protocol`: pesan v2, normalisasi koordinat, parser QR (SELESAI)
- `crates/udroid-core`: distro, proot, `input.rs`, `session.rs`, `pairing.rs`, `installer.rs`, `encoder.rs`, `bridge.rs` (SELESAI, 54 tes hijau di Termux)
- `crates/udroid-jni`: pembungkus JNI (cdylib). terbukti dikompilasi & termuat di HP
- `android/`: proyek Gradle + `Native.kt`, `MainActivity.kt`, `Proot.kt`, `Installer.kt`. `android/extended-client`: BELUM
- `.github/workflows/android.yml`: CI (tes core, build .so, assembleDebug, unggah APK)
- `scripts/build-android-rust.sh`: build .so via cargo-ndk
- `docs/`: UI_GUIDE.md, ROADMAP.md

## Status core
- [x] 1. Protokol v2
- [x] 2. Penerjemah input -> X11
- [x] 3. Sesi & handshake PIN
- [x] 4. Pembuat PIN + URI QR (`pairing.rs`; sumber acak disuplai Android SecureRandom)
- [x] 5. Logika installer rootfs (`installer.rs`, tes hijau)
- [x] 6. Pengaturan encoder otomatis dari kemampuan tablet (`encoder.rs`, tes hijau)

Fase 1 dipecah: **1a JNI (selesai, tes core hijau)**, **1b Gradle+layar awal (TERBUKTI jalan di HP)**, **1c installer Kotlin (ditulis, belum diuji)**, 1d terminal (sementara: satu perintah, hasil ditampilkan), **1e CI (terbukti hijau)**.
Fase berikutnya: (1 di atas), 2 X11 (tanam Termux:X11), 3 OTG+overlay, 4 storage+GPU, 5 Extended, 6 USB.

## Lingkungan kerja
Termux, folder `~/udroid`, tes: `cargo test`. Build APK nanti via PC/Android Studio atau GitHub Actions.

## Langkah berikutnya
1. Di Termux: `bash scripts/collect-proot-termux.sh` (hasil: `android/proot-libs/arm64-v8a/lib*.so`: proot, loader, talloc, android-shmem, dst.); kirim keluaran dependensinya bila ada yang aneh.
2. Commit + push; CI membundel binary itu; pasang APK; tekan "Pasang Ubuntu" (butuh ~1 GB kosong + internet).
3. Setelah selesai tekan "Buka Ubuntu": harus tampil nama Ubuntu 24.04 (Fase 1 selesai). Bila gagal, kirim teks error di layar.
4. Berikutnya: terminal interaktif (1d penuh), lalu Fase 2 (X11).

## Risiko yang perlu dicek di perangkat nyata (Fase 1c/1d)
- Ekstrak lewat `proot --link2symlink -0 /system/bin/tar -xzf`: toybox tar mungkin gagal pada entri `dev/` (mknod); bila ya, tambah `--exclude`.
- `libproot.so` dieksekusi dari `nativeLibraryDir`: sudah diatur lewat `useLegacyPackaging = true` (verifikasi di perangkat).
- Beberapa perangkat butuh `PROOT_NO_SECCOMP=1`.

## Yang sudah dicoba / gagal
- 2026-12-02: ekstrak gagal `libandroid-shmem.so not found` (script lama hanya menyertakan libtalloc). Diperbaiki: script kini menelusuri semua dependensi. Perlu dijalankan ulang di Termux lalu push.
