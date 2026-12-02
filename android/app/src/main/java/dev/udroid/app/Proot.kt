package dev.udroid.app

import android.content.Context
import java.io.File

/**
 * Menjalankan proot dari nativeLibraryDir. Binary disertakan sebagai `libproot.so`,
 * `libproot-loader.so`, `libtalloc.so` (lihat scripts/collect-proot-termux.sh).
 */
object Proot {
    private fun libDir(ctx: Context) = ctx.applicationInfo.nativeLibraryDir

    fun binPath(ctx: Context) = "${libDir(ctx)}/libproot.so"
    fun loaderPath(ctx: Context) = "${libDir(ctx)}/libproot-loader.so"

    fun available(ctx: Context) = File(binPath(ctx)).exists() && File(loaderPath(ctx)).exists()

    /** Rootfs Ubuntu yang sudah terpasang (usr/bin/bash + etc/os-release), atau null. */
    fun findRootfs(ctx: Context): File? =
        File(ctx.filesDir, "rootfs").listFiles()?.firstOrNull {
            File(it, "usr/bin/bash").exists() && File(it, "etc/os-release").exists()
        }

    /** Variabel lingkungan "KEY=VALUE" untuk proot. */
    private fun environment(ctx: Context): List<String> {
        val tmp = File(ctx.filesDir, "tmp/proot").apply { mkdirs() }.absolutePath
        return Native.prootEnv(tmp, loaderPath(ctx)).toList() + "LD_LIBRARY_PATH=${libDir(ctx)}"
    }

    /** Mulai proses dengan stderr digabung ke stdout. */
    fun start(ctx: Context, args: List<String>): Process {
        val pb = ProcessBuilder(args).redirectErrorStream(true)
        val env = pb.environment()
        for (e in environment(ctx)) env[e.substringBefore('=')] = e.substringAfter('=')
        return pb.start()
    }
}
