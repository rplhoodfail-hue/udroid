package dev.udroid.app

import android.content.Context
import android.os.Build
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.nio.file.Files
import java.security.MessageDigest

class InstallCancelled : Exception()

/**
 * Menjalankan rencana pemasangan dari Rust (`Native.planInstall`) langkah demi langkah.
 * Semua callback `Listener` dipanggil dari thread latar: pemanggil wajib pindah ke UI thread.
 */
class Installer(private val ctx: Context, private val ui: Listener) {

    interface Listener {
        fun onProgress(percent: Int, label: String)
        fun onDone(rootfs: String, warning: String?)
        fun onError(message: String)
    }

    @Volatile private var cancelled = false
    @Volatile private var proc: Process? = null

    fun cancel() {
        cancelled = true
        proc?.destroy()
    }

    fun start() {
        Thread {
            try {
                run()
            } catch (e: InstallCancelled) {
                ui.onError("Dibatalkan.")
            } catch (e: IOException) {
                ui.onError("Masalah koneksi atau penyimpanan: ${e.message}")
            } catch (e: Exception) {
                ui.onError(e.message ?: e.toString())
            }
        }.start()
    }

    private fun checkCancel() {
        if (cancelled) throw InstallCancelled()
    }

    private fun run() {
        val abi = Build.SUPPORTED_ABIS.firstOrNull { Native.tarballName(it) != null }
            ?: throw IllegalStateException("CPU perangkat ini belum didukung.")
        if (!Proot.available(ctx)) {
            throw IllegalStateException("Komponen proot belum disertakan dalam aplikasi.")
        }
        val base = ctx.filesDir.absolutePath

        ui.onProgress(0, "Memeriksa versi Ubuntu")
        val sums = httpGetText(Native.checksumsUrl())
        val sha = Native.findChecksum(sums, abi)
            ?: throw IllegalStateException("Versi Ubuntu di server sudah berubah. Perbarui aplikasi.")
        checkCancel()

        val plan = Native.planInstall(base, abi, sha)
        val rootfs = plan[0].split(Native.SEP)[1]
        var warning: String? = null

        for (i in 1 until plan.size) {
            checkCancel()
            val f = plan[i].split(Native.SEP)
            val kind = f[0]
            val label = f[1]
            val idx = i - 1
            fun report(fraction: Float) =
                ui.onProgress(Native.overallPercent(base, abi, sha, idx, fraction), label)

            report(0f)
            when (kind) {
                "CREATE_DIRS" -> f.drop(3).forEach { File(it).mkdirs() }
                "DOWNLOAD" -> download(f[3], f[4]) { report(it) }
                "VERIFY" -> {
                    if (!sha256File(f[3]).equals(f[4], ignoreCase = true)) {
                        File(f[3]).delete()
                        throw IllegalStateException("Berkas unduhan rusak. Silakan coba lagi.")
                    }
                }
                "EXTRACT" -> {
                    val (code, out) = exec(Native.prootExtractArgs(Proot.binPath(ctx), f[3], f[4]).toList())
                    if (!File(f[4], "usr/bin/bash").exists()) {
                        throw IllegalStateException("Gagal memasang Ubuntu (kode $code): ${out.takeLast(300)}")
                    }
                    if (code != 0) warning = "Beberapa berkas dilewati saat memasang (kode $code)."
                }
                "WRITE_FILE" -> {
                    val target = File(f[3], f[4])
                    target.parentFile?.mkdirs()
                    // Bisa berupa symlink ke path yang belum ada: hapus tautannya dulu.
                    Files.deleteIfExists(target.toPath())
                    target.writeText(f[5])
                }
                "RUN" -> {
                    val args = Native.prootShellArgs(Proot.binPath(ctx), rootfs, null, null, f[3]).toList()
                    val (code, out) = exec(args)
                    if (code != 0) warning = "Paket tambahan belum terpasang (kode $code): ${out.takeLast(200)}"
                }
                "REMOVE" -> File(f[3]).delete()
                else -> throw IllegalStateException("Langkah tidak dikenal: $kind")
            }
            report(1f)
        }
        ui.onProgress(100, "Selesai")
        ui.onDone(rootfs, warning)
    }

    private fun exec(args: List<String>): Pair<Int, String> {
        val p = Proot.start(ctx, args)
        proc = p
        val out = p.inputStream.bufferedReader().readText()
        val code = p.waitFor()
        proc = null
        checkCancel()
        return code to out
    }

    private fun open(url: String): HttpURLConnection =
        (URL(url).openConnection() as HttpURLConnection).apply {
            connectTimeout = 15_000
            readTimeout = 30_000
            instanceFollowRedirects = true
        }

    private fun httpGetText(url: String): String {
        val c = open(url)
        try {
            if (c.responseCode != 200) {
                throw IllegalStateException("Server menjawab HTTP ${c.responseCode}. Periksa koneksi internet.")
            }
            return c.inputStream.bufferedReader().readText()
        } finally {
            c.disconnect()
        }
    }

    private fun download(url: String, dest: String, onFraction: (Float) -> Unit) {
        val c = open(url)
        try {
            if (c.responseCode != 200) {
                throw IllegalStateException("Unduhan gagal (HTTP ${c.responseCode}). Periksa koneksi internet.")
            }
            val total = c.contentLengthLong
            File(dest).parentFile?.mkdirs()
            c.inputStream.use { input ->
                File(dest).outputStream().use { out ->
                    val buf = ByteArray(64 * 1024)
                    var done = 0L
                    var lastReport = 0L
                    while (true) {
                        checkCancel()
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        done += n
                        val now = System.nanoTime() / 1_000_000
                        if (total > 0 && now - lastReport > 200) {
                            lastReport = now
                            onFraction(done.toFloat() / total)
                        }
                    }
                }
            }
        } finally {
            c.disconnect()
        }
    }

    private fun sha256File(path: String): String {
        val md = MessageDigest.getInstance("SHA-256")
        File(path).inputStream().use { input ->
            val buf = ByteArray(64 * 1024)
            while (true) {
                checkCancel()
                val n = input.read(buf)
                if (n < 0) break
                md.update(buf, 0, n)
            }
        }
        return md.digest().joinToString("") { "%02x".format(it) }
    }
}
