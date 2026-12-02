#!/data/data/com.termux/files/usr/bin/bash
# Jalankan DI TERMUX (arm64). Menyalin proot + loader + SEMUA dependensinya dari Termux ke
# android/proot-libs/arm64-v8a/ dengan nama lib*.so supaya bisa dibundel di APK.
# Dependensi ditelusuri otomatis (talloc, android-shmem, dst.); lib sistem Android dilewati.
set -euo pipefail

pkg install -y proot patchelf libandroid-shmem
cd "$(dirname "$0")/.."
OUT="$PWD/android/proot-libs/arm64-v8a"
rm -rf "$OUT"
mkdir -p "$OUT"

LOADER="$PREFIX/libexec/proot/loader"
if [ ! -f "$LOADER" ]; then
  echo "Loader tidak ditemukan di $LOADER. Kandidat:" >&2
  find "$PREFIX" -name 'loader*' -path '*proot*' 2>/dev/null >&2 || true
  exit 1
fi

cp "$PREFIX/bin/proot" "$OUT/libproot.so"
cp "$LOADER" "$OUT/libproot-loader.so"

SYSTEM_LIBS="libc.so libm.so libdl.so liblog.so libz.so libandroid.so ld-android.so"
is_system() {
  local s
  for s in $SYSTEM_LIBS; do [ "$1" = "$s" ] && return 0; done
  return 1
}

declare -A DONE
bundle() {
  local f="$1" need base real
  patchelf --remove-rpath "$f" || true
  for need in $(patchelf --print-needed "$f"); do
    is_system "$need" && continue
    base="$(echo "$need" | sed -E 's/\.so(\..*)?$/.so/')"   # libtalloc.so.2 -> libtalloc.so
    [ "$base" != "$need" ] && patchelf --replace-needed "$need" "$base" "$f"
    if [ -z "${DONE[$base]:-}" ]; then
      DONE[$base]=1
      real="$(readlink -f "$PREFIX/lib/$need")"
      if [ ! -f "$real" ]; then
        echo "Dependensi $need tidak ada di $PREFIX/lib (coba: pkg install <paketnya>)" >&2
        exit 1
      fi
      cp "$real" "$OUT/$base"
      patchelf --set-soname "$base" "$OUT/$base"
      bundle "$OUT/$base"
    fi
  done
}

bundle "$OUT/libproot.so"
chmod 755 "$OUT"/*.so

echo "--- Dependensi tiap berkas (hanya lib sistem + lib yang ada di folder ini) ---"
for f in "$OUT"/*.so; do
  echo "[$(basename "$f")] $(patchelf --print-needed "$f" | tr '\n' ' ')"
done
ls -l "$OUT"
