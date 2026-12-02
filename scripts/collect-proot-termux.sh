#!/data/data/com.termux/files/usr/bin/bash
# Jalankan DI TERMUX (arm64). Menyalin proot + loader + libtalloc dari Termux ke
# android/proot-libs/arm64-v8a/ dengan nama lib*.so supaya bisa dibundel di APK.
set -euo pipefail

pkg install -y proot patchelf
cd "$(dirname "$0")/.."
OUT="$PWD/android/proot-libs/arm64-v8a"
mkdir -p "$OUT"

LOADER="$PREFIX/libexec/proot/loader"
if [ ! -f "$LOADER" ]; then
  echo "Loader tidak ditemukan di $LOADER. Kandidat:" >&2
  find "$PREFIX" -name 'loader*' -path '*proot*' 2>/dev/null >&2 || true
  exit 1
fi

cp "$PREFIX/bin/proot" "$OUT/libproot.so"
cp "$LOADER" "$OUT/libproot-loader.so"
cp "$(readlink -f "$PREFIX/lib/libtalloc.so.2")" "$OUT/libtalloc.so"

# Nama file di APK harus lib*.so; buang RUNPATH milik Termux dan samakan nama dependensi.
patchelf --remove-rpath "$OUT/libproot.so" || true
patchelf --replace-needed libtalloc.so.2 libtalloc.so "$OUT/libproot.so"
patchelf --set-soname libtalloc.so "$OUT/libtalloc.so"
chmod 755 "$OUT"/*.so

echo "--- Dependensi libproot.so (harus hanya libc/libm/libdl/liblog/libtalloc.so) ---"
patchelf --print-needed "$OUT/libproot.so"
ls -l "$OUT"
