package dev.dioxus.main

import android.Manifest
import android.app.Activity
import android.app.KeyguardManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import android.speech.tts.TextToSpeech
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.result.contract.ActivityResultContracts
import org.json.JSONObject
import java.io.File
import java.util.Locale
import java.util.concurrent.Executors

// Wymagane przez pozostałe pliki szablonu (Logger.kt itd.).
typealias BuildConfig = com.securesouls.BuildConfig

/**
 * Główna aktywność FearlessChat - cienka warstwa platformowa w Kotlinie.
 * Cała logika aplikacji jest w Rust; tutaj tylko to, czego wymaga Android:
 *
 * - FLAG_SECURE (blokada zrzutów ekranu) z możliwością wyłączenia w ustawieniach,
 * - ciemne tło okna i pasków systemowych,
 * - most plikowy [AndroidBridge]: systemowy wybór plików z WebView, uprawnienia
 *   medialne, kopia wybranego pliku do katalogu aplikacji i przekazanie do Rusta
 *   przez `window.__fileSink(...)`,
 * - powiadomienia o nowych wiadomościach ([AndroidBridge.notify]); dotknięcie
 *   powiadomienia otwiera rozmowę przez `window.__openChat(...)`.
 */
class MainActivity : WryActivity() {
    private lateinit var appWebView: WebView
    /** Czy aktywność jest na pierwszym planie (wtedy nie pokazujemy powiadomień). */
    private var resumed = false

    /** Kopiowanie wybranych plików poza wątkiem UI - duże media nie zamrażają ekranu. */
    private val fileCopy = Executors.newSingleThreadExecutor()

    private var tts: TextToSpeech? = null
    private var ttsReady = false

    private val filePicker =
        registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
            if (result.resultCode == Activity.RESULT_OK) {
                result.data?.data?.let(::deliverPickedFile)
            }
        }

    private var pendingAccept: String? = null

    private val notificationPermission =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    /** Result of the system identity confirmation (fingerprint / device PIN). */
    private val credentialLauncher =
        registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
            val ok = result.resultCode == Activity.RESULT_OK
            appWebView.evaluateJavascript(
                "window.__biometricResult && window.__biometricResult($ok)", null)
        }

    /** Zapis pliku wybranego w systemowym oknie „zapisz jako”. */
    private var pendingSave: Pair<String, ByteArray>? = null
    private val savePicker =
        registerForActivityResult(ActivityResultContracts.CreateDocument("*/*")) { uri ->
            val saved = pendingSave ?: return@registerForActivityResult
            pendingSave = null
            if (uri == null) return@registerForActivityResult
            try {
                contentResolver.openOutputStream(uri)?.use { it.write(saved.second) }
            } catch (_: Exception) {
                // Nie udało się zapisać - użytkownik może spróbować ponownie.
            }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.setBackgroundDrawable(ColorDrawable(Color.BLACK))
        window.decorView.setBackgroundColor(Color.BLACK)
        // Paski systemowe w kolorze aplikacji (--bg z app.css), jasne ikony.
        window.statusBarColor = APP_BACKGROUND
        window.navigationBarColor = APP_BACKGROUND
        if (Build.VERSION.SDK_INT >= 30) {
            window.insetsController?.setSystemBarsAppearance(
                0,
                android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                    android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            )
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = 0
        }
        applySecureScreen()
        createNotificationChannel()
        requestNotificationPermission()
        handleIntent(intent)
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        appWebView = webView
        webView.setBackgroundColor(Color.BLACK)
        webView.addJavascriptInterface(AndroidBridge(), "FearlessAndroid")
        handleIntent(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIntent(intent)
    }

    override fun onResume() {
        super.onResume()
        resumed = true
        applySecureScreen()
    }

    override fun onPause() {
        resumed = false
        super.onPause()
    }

    override fun onDestroy() {
        try {
            tts?.stop()
            tts?.shutdown()
        } catch (_: Exception) {
        }
        tts = null
        ttsReady = false
        fileCopy.shutdown()
        super.onDestroy()
    }

    private fun applySecureScreen() {
        val marker = File(filesDir, "settings/secure_screen")
        val enabled = !marker.exists() || marker.readText().trim() != "off"
        if (enabled) {
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        } else {
            window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
    }

    /**
     * Most JS → Kotlin: pliki (`pickFile`) i powiadomienia (`notify`).
     * Wołany z wątku WebView, więc każda czynność okienkowa idzie przez `runOnUiThread`.
     */
    inner class AndroidBridge {
        @JavascriptInterface
        fun pickFile(accept: String?) {
            runOnUiThread {
                pendingAccept = accept
                // SAF (ACTION_OPEN_DOCUMENT) daje dostęp tylko do wybranego pliku -
                // uprawnienia do całego magazynu/mediów nie są potrzebne.
                openPicker(accept)
            }
        }

        /** Powiadomienie o wiadomości; `tag` to identyfikator kontaktu (otwiera czat). */
        @JavascriptInterface
        fun notify(title: String?, body: String?, tag: String?) {
            postNotification(title.orEmpty(), body.orEmpty(), tag.orEmpty(), force = false)
        }

        /** Powiadomienie testowe z ustawień - także na pierwszym planie. */
        @JavascriptInterface
        fun testNotify(title: String?, body: String?, tag: String?) {
            android.util.Log.d("FearlessChat", "testNotify tag=$tag")
            postNotification(title.orEmpty(), body.orEmpty(), tag.orEmpty(), force = true)
        }

        /** Czytanie na głos (systemowy TTS). */
        @JavascriptInterface
        fun speak(text: String?) {
            val value = text.orEmpty().trim()
            if (value.isEmpty()) return
            runOnUiThread {
                try {
                    if (tts == null) {
                        tts = TextToSpeech(applicationContext) { status ->
                            ttsReady = status == TextToSpeech.SUCCESS
                            if (ttsReady) {
                                try { tts?.language = Locale.getDefault() } catch (_: Exception) {}
                                try {
                                    tts?.speak(value, TextToSpeech.QUEUE_FLUSH, null, "fearless-tts")
                                } catch (_: Exception) {}
                            }
                        }
                    } else {
                        if (!ttsReady) return@runOnUiThread
                        try { tts?.language = Locale.getDefault() } catch (_: Exception) {}
                        tts?.speak(value, TextToSpeech.QUEUE_FLUSH, null, "fearless-tts")
                    }
                } catch (_: Exception) {
                }
            }
        }

        /**
         * System identity confirmation: fingerprint, face or device PIN.
         * The result returns to Rust through `window.__biometricResult`.
         */
        @JavascriptInterface
        fun promptDeviceCredential() {
            runOnUiThread {
                val manager = getSystemService(KeyguardManager::class.java)
                if (manager == null || !manager.isDeviceSecure) {
                    appWebView.evaluateJavascript(
                        "window.__biometricResult && window.__biometricResult(false)", null)
                    return@runOnUiThread
                }
                val intent = manager.createConfirmDeviceCredentialIntent(
                    "FearlessChat", "Unlock the app")
                if (intent == null) {
                    appWebView.evaluateJavascript(
                        "window.__biometricResult && window.__biometricResult(false)", null)
                } else {
                    credentialLauncher.launch(intent)
                }
            }
        }

        /** Zapis pliku (np. kodu QR) przez systemowe okno „zapisz jako”. */
        @JavascriptInterface
        fun saveFile(name: String?, mime: String?, base64Data: String?) {
            runOnUiThread {
                val bytes = try {
                    android.util.Base64.decode(base64Data.orEmpty(), android.util.Base64.DEFAULT)
                } catch (_: Exception) {
                    return@runOnUiThread
                }
                pendingSave = Pair(mime ?: "application/octet-stream", bytes)
                savePicker.launch(name ?: "file")
            }
        }
    }

    private fun openPicker(accept: String?) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            val mimes = accept
                ?.split(',')
                ?.map { it.trim() }
                ?.filter { it.contains('/') }
                .orEmpty()
            if (mimes.isNotEmpty()) {
                putExtra(Intent.EXTRA_MIME_TYPES, mimes.toTypedArray())
            }
        }
        try {
            filePicker.launch(intent)
        } catch (_: Exception) {
            // Brak aktywności systemowej do wyboru plików.
        }
    }

    private fun deliverPickedFile(uri: Uri) {
        fileCopy.execute {
            val name = displayName(uri)
            val mime = contentResolver.getType(uri) ?: "application/octet-stream"
            val dir = File(filesDir, "picked").apply { mkdirs() }
            val safeName = name.replace('/', '_').replace('"', '_')
            val target = File(dir, "${System.currentTimeMillis()}-$safeName")
            try {
                val input = contentResolver.openInputStream(uri) ?: return@execute
                input.use { source ->
                    target.outputStream().use { output -> source.copyTo(output) }
                }
            } catch (_: Exception) {
                target.delete()
                return@execute
            }
            // Dopiero po udanej kopii przekazujemy ścieżkę - inaczej Rust
            // czytałby nieistniejący plik.
            appWebView.post {
                // Aktywność mogła zniknąć w trakcie kopiowania dużego pliku.
                if (isFinishing || isDestroyed) return@post
                appWebView.evaluateJavascript(
                    "window.__fileSink && window.__fileSink(" +
                        JSONObject.quote(target.absolutePath) + "," +
                        JSONObject.quote(name) + "," +
                        JSONObject.quote(mime) + ")",
                    null
                )
            }
        }
    }

    // --- Powiadomienia ----------------------------------------------------

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= 26) {
            val manager = getSystemService(NotificationManager::class.java)
            val channel = NotificationChannel(
                CHANNEL_ID,
                "Messages",
                NotificationManager.IMPORTANCE_HIGH,
            ).apply { description = "New message notifications" }
            manager.createNotificationChannel(channel)
        }
    }

    private fun requestNotificationPermission() {
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) !=
            PackageManager.PERMISSION_GRANTED
        ) {
            notificationPermission.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }

    /** Pokazuje powiadomienie tylko w tle - na pierwszym planie UI już reaguje. */
    private fun postNotification(title: String, body: String, tag: String, force: Boolean) {
        if (resumed && !force) return
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) !=
            PackageManager.PERMISSION_GRANTED
        ) {
            android.util.Log.d("FearlessChat", "notification skipped: no permission")
            return
        }
        try {
            val open = Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
                putExtra(EXTRA_OPEN_CHAT, tag)
            }
            val pending = PendingIntent.getActivity(
                this,
                tag.hashCode(),
                open,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            val builder = if (Build.VERSION.SDK_INT >= 26) {
                Notification.Builder(this, CHANNEL_ID)
            } else {
                @Suppress("DEPRECATION")
                Notification.Builder(this)
            }
            builder
                .setSmallIcon(applicationInfo.icon)
                .setContentTitle(title)
                .setContentText(body)
                .setStyle(Notification.BigTextStyle().bigText(body))
                .setAutoCancel(true)
                .setContentIntent(pending)
            (getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager)
                .notify(tag.hashCode(), builder.build())
            android.util.Log.d("FearlessChat", "notification posted tag=$tag")
        } catch (t: Throwable) {
            android.util.Log.e("FearlessChat", "notification failed", t)
        }
    }

    /**
     * Dotknięcie powiadomienia otwiera rozmowę. Strona Rust rejestruje
     * `window.__openChat` dopiero po wczytaniu WebView, więc JS ponawia próbę.
     */
    private fun handleIntent(intent: Intent?) {
        val chat = intent?.getStringExtra(EXTRA_OPEN_CHAT) ?: return
        // WebView jeszcze nie istnieje - extra zostaje, onWebViewCreate spróbuje ponownie.
        if (!::appWebView.isInitialized) return
        intent.removeExtra(EXTRA_OPEN_CHAT)
        val quoted = JSONObject.quote(chat)
        appWebView.post {
            appWebView.evaluateJavascript(
                "(function open(n) {" +
                    "if (window.__openChat) window.__openChat($quoted);" +
                    "else if (n > 0) setTimeout(() => open(n - 1), 300);" +
                    "})(40);",
                null,
            )
        }
    }

    private fun displayName(uri: Uri): String {

        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) {
                    return cursor.getString(0) ?: "file"
                }
            }
        return uri.lastPathSegment ?: "file"
    }

    companion object {
        /** Tło aplikacji (--bg z app.css). */
        private const val APP_BACKGROUND = 0xFF0B0D12.toInt()
        private const val CHANNEL_ID = "messages"
        private const val EXTRA_OPEN_CHAT = "open_chat"
    }
}
