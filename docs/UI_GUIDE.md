# UI GUIDE - prinsip ramah pengguna

## Prinsip
1. **Satu layar, satu tujuan.** Maksimal 1 aksi utama per layar.
2. **Tombol besar** (min 48dp), bisa dijangkau satu tangan, teks jelas.
3. **Bahasa sederhana**, hindari istilah teknis ("Pasang Ubuntu", bukan "Extract rootfs").
4. **Progress jelas**: bar persentase + perkiraan waktu + tombol batal untuk unduhan/instalasi.
5. **Error ramah**: jelaskan masalah + solusi + tombol "Coba lagi".
6. **Mode gelap** otomatis mengikuti sistem.

## Layar awal
- Kartu "Pasang Ubuntu" (jika belum terpasang) / "Buka Ubuntu"
- Kartu "Jalankan sebagai Extended" (hotspot + QR)
- Menu pengaturan kecil

## Overlay saat X11 berjalan
Gesture kiri->kanan bentrok dengan tombol Back Android, jadi:
- **Handle kecil di tepi layar** (ketuk atau geser) ATAU **ketuk 3 jari**
- Panel isi: Resolusi, Zoom, Keyboard, Mouse (mode touchpad / sentuh langsung)
- **Keyboard**: popup, tutup dengan ketuk di luar area keyboard
- Mouse: toggle touchpad vs sentuh langsung

## Layar Extended (tablet)
- Tombol besar "Scan QR", cadangan "Masukkan IP & PIN"
- Status koneksi: Mencari... / Terhubung / Terputus + tombol sambung ulang
