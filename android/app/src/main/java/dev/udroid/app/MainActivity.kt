package dev.udroid.app

import android.app.Activity
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import java.io.File

/** Layar awal (UI_GUIDE): satu aksi utama + status. Logika pemasangan menyusul di Fase 1c. */
class MainActivity : Activity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val d = resources.displayMetrics.density
        fun dp(v: Int) = (v * d).toInt()

        val installed = isUbuntuInstalled()
        // Uji jembatan JNI: kalau libudroid_jni.so tidak ada, tampilkan pesan ramah (bukan crash).
        val status = try {
            val abi = Build.SUPPORTED_ABIS.firstOrNull { Native.tarballName(it) != null }
            if (abi == null) "CPU perangkat ini belum didukung."
            else "Inti siap ($abi)\n${Native.tarballName(abi)}"
        } catch (e: Throwable) {
            "Pustaka inti gagal dimuat: ${e.message}"
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(48), dp(24), dp(24))
        }
        root.addView(TextView(this).apply {
            text = "Udroid"
            textSize = 32f
            setTypeface(typeface, Typeface.BOLD)
        })
        root.addView(TextView(this).apply {
            text = status
            textSize = 14f
            setPadding(0, dp(8), 0, dp(32))
        })

        val btnParams = {
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(64)).apply {
                bottomMargin = dp(16)
            }
        }
        root.addView(Button(this).apply {
            text = if (installed) "Buka Ubuntu" else "Pasang Ubuntu"
            textSize = 18f
            layoutParams = btnParams()
            setOnClickListener {
                Toast.makeText(context, "Segera hadir (Fase 1c)", Toast.LENGTH_SHORT).show()
            }
        })
        root.addView(Button(this).apply {
            text = "Jalankan sebagai Extended"
            textSize = 16f
            isEnabled = false // Fase 5
            layoutParams = btnParams()
        })
        setContentView(root)
    }

    /** Sama dengan `installer::is_installed`: ada bash dan os-release di salah satu rootfs. */
    private fun isUbuntuInstalled(): Boolean =
        File(filesDir, "rootfs").listFiles()?.any {
            File(it, "usr/bin/bash").exists() && File(it, "etc/os-release").exists()
        } ?: false
}
