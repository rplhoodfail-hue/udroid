package dev.udroid.app

/**
 * Jembatan ke core Rust (crates/udroid-jni). Nama method HARUS cocok dengan
 * fungsi `Java_dev_udroid_app_Native_*` di Rust. Kesalahan input -> IllegalArgumentException.
 *
 * Format array rencana: lihat `udroid-core/src/bridge.rs` (pemisah field U+001F).
 */
object Native {
    const val SEP = '\u001f'

    init {
        System.loadLibrary("udroid_jni")
    }

    external fun checksumsUrl(): String
    /** null bila ABI tidak didukung. */
    external fun tarballName(abi: String): String?
    /** null bila hash tidak ada di isi SHA256SUMS. */
    external fun findChecksum(sums: String, abi: String): String?
    external fun planInstall(baseDir: String, abi: String, sha256: String): Array<String>
    external fun overallPercent(baseDir: String, abi: String, sha256: String, step: Int, fraction: Float): Int
    /** sharedStorage, x11Dir, command boleh null (command null = shell login interaktif). */
    external fun prootShellArgs(
        prootBin: String, rootfs: String,
        sharedStorage: String?, x11Dir: String?, command: String?
    ): Array<String>
    external fun prootExtractArgs(prootBin: String, archive: String, dest: String): Array<String>
    external fun prootEnv(tmpDir: String, loader: String): Array<String>
}
