# ROADMAP
Setiap fase selesai = tes lulus + CHANGELOG + HANDOFF diperbarui.

| Fase | Isi | Kriteria selesai |
|---|---|---|
| 0 | Protokol + core (PC) | `cargo test` hijau |
| 1 | Gradle, JNI, download/extract rootfs, proot | Terminal Ubuntu `lsb_release -a` jalan di HP |
| 2 | X11 lokal | `xeyes` tampil |
| 3 | OTG keyboard/mouse, menu overlay | Mengetik & klik dari OTG |
| 4 | Bind /sdcard, virgl | `glxgears` dengan GPU |
| 5 | Extended: encoder, klien API 19, QR, PIN | Layar host tampil & bisa dikontrol di tablet |
| 6 | USB, bitrate adaptif, profiling | Latensi < 100 ms di Wi-Fi hotspot |
