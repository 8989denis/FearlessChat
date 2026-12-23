package dev.dioxus.main

import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Bundle
import android.view.WindowManager
import android.webkit.WebView
import java.io.File

// Wymagane przez pozostałe pliki szablonu (Logger.kt itd.).
typealias BuildConfig = com.securesouls.BuildConfig

/**
 * Główna aktywność FearlessChat.
 *
 * Domyślnie włącza FLAG_SECURE (brak zrzutów ekranu i podglądu w ostatnich
 * aplikacjach). Użytkownik może to wyłączyć w Ustawieniach → Dostępność;
 * Rust zapisuje wtedy „off” w `files/settings/secure_screen`, a flaga jest
 * przeładowywana przy każdym powrocie do aplikacji.
 */
class MainActivity : WryActivity() {
    companion object {
        /** Tło aplikacji (--bg z app.css). */
        private const val APP_BACKGROUND = 0xFF0B0D12.toInt()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Czarne tło okna: żaden biały błysk przy starcie.
        window.setBackgroundDrawable(ColorDrawable(Color.BLACK))
        window.decorView.setBackgroundColor(Color.BLACK)
        // Paski systemowe w kolorze aplikacji (zamiast szarego domyślnego tła),
        // z jasnymi ikonami statusu.
        window.statusBarColor = APP_BACKGROUND
        window.navigationBarColor = APP_BACKGROUND
        if (android.os.Build.VERSION.SDK_INT >= 30) {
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
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        webView.setBackgroundColor(Color.BLACK)
    }

    override fun onResume() {
        super.onResume()
        applySecureScreen()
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
}
