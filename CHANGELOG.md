# CHANGELOG
Format: tanggal - perubahan - file terkait. Tambahkan entri baru di paling atas.

## 2026-11-13 - Fase 0
- Buat Cargo workspace (`Cargo.toml`, `.gitignore`).
- `udroid-protocol`: pesan Hello/HelloOk/VideoConfig/VideoFrame/Input/Ping, encode/decode,
  normalize/denormalize koordinat, parser URI QR. Ada unit test.
- `udroid-core`: `Arch`, `Distro` (URL Ubuntu Base), `ProotConfig` (args proot, bind /sdcard & X11). Ada unit test.
- Dokumen: HANDOFF.md, CHANGELOG.md, docs/ROADMAP.md, docs/UI_GUIDE.md.
- Catatan: Rust belum tersedia di lingkungan pembuatan, kode belum dikompilasi.

# CHANGELOG
Format: tanggal - perubahan - file terkait. Tambahkan entri baru di paling atas.

## 2026-11-13 - Core langkah 1 & 2
- Protokol v2: pesan `Hello` kini membawa `max_w`, `max_h`, `max_fps` (kemampuan decoder tablet 32-bit). VERSION = 2. (`crates/udroid-protocol/src/lib.rs`)
- Baru `udroid-core/src/input.rs`: `translate()` mengubah `InputEvent` jadi `X11Action` (gerak absolut, tombol mouse, scroll, keyboard Android->evdev->X11) + 5 tes.
- `udroid-core` kini bergantung pada `udroid-protocol` (`Cargo.toml`, `lib.rs` menambah `pub mod input;`).

## 2026-11-13 - Fase 0
- Cargo workspace, `udroid-protocol`, `udroid-core` (distro, proot), dokumen awal.
- `cargo test` di Termux: 9 tes lulus.
