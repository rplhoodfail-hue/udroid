# CHANGELOG
Format: tanggal - perubahan - file terkait. Tambahkan entri baru di paling atas.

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
