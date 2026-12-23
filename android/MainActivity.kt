package dev.dioxus.main

import android.os.Bundle
import android.view.WindowManager
import java.io.File

/**
 * Główna aktywność FearlessChat.
 *
 * Domyślnie włącza FLAG_SECURE (brak zrzutów ekranu i podglądu w ostatnich
 * aplikacjach). Użytkownik może to wyłączyć w Ustawieniach → Dostępność;
 * Rust zapisuje wtedy „off” w `files/settings/secure_screen`, a flaga jest
 * przeładowywana przy każdym powrocie do aplikacji.
 */
class MainActivity : WryActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        applySecureScreen()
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
