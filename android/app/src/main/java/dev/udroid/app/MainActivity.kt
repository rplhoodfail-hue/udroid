package dev.udroid.app

import android.app.Activity
import android.graphics.Typeface
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import android.os.Build

/** Layar awal (UI_GUIDE): satu aksi utama, progres jelas, tombol batal, error ramah. */
class MainActivity : Activity(), Installer.Listener {

    private lateinit var installBtn: Button
    private lateinit var cancelBtn: Button
    private lateinit var progress: ProgressBar
    private lateinit var progressLabel: TextView
    private lateinit var output: TextView
    private var installer: Installer? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val d = resources.displayMetrics.density
        fun dp(v: Int) = (v * d).toInt()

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
        val btnParams = {
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(64)).apply {
                bottomMargin = dp(16)
            }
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

        installBtn = Button(this).apply {
            textSize = 18f
            layoutParams = btnParams()
            setOnClickListener { onMainAction() }
        }
        root.addView(installBtn)

        progress = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
            max = 100
            visibility = View.GONE
        }
        root.addView(progress)
        progressLabel = TextView(this).apply {
            textSize = 14f
            setPadding(0, dp(8), 0, dp(8))
        }
        root.addView(progressLabel)

        cancelBtn = Button(this).apply {
            text = "Batal"
            visibility = View.GONE
            setOnClickListener { installer?.cancel() }
        }
        root.addView(cancelBtn)

        root.addView(Button(this).apply {
            text = "Jalankan sebagai Extended"
            textSize = 16f
            isEnabled = false // Fase 5
            layoutParams = btnParams()
        })

        output = TextView(this).apply {
            typeface = Typeface.MONOSPACE
            textSize = 12f
            setTextIsSelectable(true)
        }
        root.addView(output)

        setContentView(ScrollView(this).apply { addView(root) })
        refreshMainButton()
    }

    private fun refreshMainButton() {
        installBtn.text = if (Proot.findRootfs(this) != null) "Buka Ubuntu" else "Pasang Ubuntu"
        installBtn.isEnabled = true
    }

    private fun onMainAction() {
        if (Proot.findRootfs(this) != null) openUbuntu() else startInstall()
    }

    private fun startInstall() {
        if (!Proot.available(this)) {
            progressLabel.text = "Komponen proot belum disertakan dalam aplikasi."
            return
        }
        installBtn.isEnabled = false
        cancelBtn.visibility = View.VISIBLE
        progress.visibility = View.VISIBLE
        progress.progress = 0
        progressLabel.text = "Memulai..."
        output.text = ""
        installer = Installer(this, this).also { it.start() }
    }

    /** Tahap 1d (sementara): jalankan satu perintah di Ubuntu dan tampilkan hasilnya. */
    private fun openUbuntu() {
        val rootfs = Proot.findRootfs(this) ?: return
        installBtn.isEnabled = false
        output.text = "Menjalankan Ubuntu..."
        Thread {
            val text = try {
                val cmd = "lsb_release -a 2>/dev/null || cat /etc/os-release"
                val p = Proot.start(this, Native.prootShellArgs(Proot.binPath(this), rootfs.absolutePath, null, null, cmd).toList())
                val out = p.inputStream.bufferedReader().readText()
                "${out}\n(kode keluar: ${p.waitFor()})"
            } catch (e: Exception) {
                "Gagal menjalankan Ubuntu: ${e.message}"
            }
            runOnUiThread {
                output.text = text
                installBtn.isEnabled = true
            }
        }.start()
    }

    // --- Installer.Listener (dipanggil dari thread latar) ---

    override fun onProgress(percent: Int, label: String) {
        runOnUiThread {
            progress.progress = percent
            progressLabel.text = "$label ($percent%)"
        }
    }

    override fun onDone(rootfs: String, warning: String?) {
        runOnUiThread {
            progress.visibility = View.GONE
            cancelBtn.visibility = View.GONE
            progressLabel.text = warning ?: "Ubuntu siap dipakai."
            refreshMainButton()
        }
    }

    override fun onError(message: String) {
        runOnUiThread {
            progress.visibility = View.GONE
            cancelBtn.visibility = View.GONE
            progressLabel.text = "Gagal: $message"
            installBtn.text = "Coba lagi"
            installBtn.isEnabled = true
        }
    }
}
