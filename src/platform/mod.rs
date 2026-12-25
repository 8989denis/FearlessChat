//! Kod zależny od platformy - jeden wspólny interfejs, implementacje obok.
//!
//! Układ:
//! - [`desktop`] - Linux, macOS, Windows (natywne powiadomienia, aktualizacja AppImage),
//! - [`mobile`] - Android (most Kotlin), iOS (zaślepka),
//! - [`web`] - przeglądarka (Notification API) i serwer relay dla mixnetu.
//!
//! Cała wspólna logika zostaje w `src/` - tutaj są tylko wywołania platform.

use dioxus::prelude::*;

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub mod desktop;
#[cfg(any(target_os = "android", target_os = "ios"))]
pub mod mobile;
#[cfg(any(target_arch = "wasm32", feature = "server"))]
pub mod web;

/// Powiadomienie systemowe o nowej wiadomości.
///
/// Android idzie przez most Kotlin (kanał, uprawnienie, dotknięcie otwiera
/// czat), komputer przez natywne API systemu, przeglądarka przez Notification API.
pub fn notify(title: &str, body: &str, contact_id: &str) {
    #[cfg(target_os = "android")]
    mobile::android::notify(title, body, contact_id);
    #[cfg(target_os = "ios")]
    {
        let _ = contact_id;
        mobile::ios::notify(title, body);
    }
    #[cfg(target_arch = "wasm32")]
    web::notify(title, body);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        let _ = contact_id;
        desktop::notify(title, body);
    }
}

/// Karta aktualizacji AppImage w ustawieniach (tylko Linux desktop).
pub fn update_card() -> Element {
    #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
    {
        desktop::linux::card()
    }
    #[cfg(any(target_arch = "wasm32", not(target_os = "linux")))]
    {
        rsx! {}
    }
}

/// Nazwa platformy do diagnostyki w zgłoszeniach.
pub fn name() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "web"
    } else if cfg!(target_os = "android") {
        "Android"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else {
        std::env::consts::OS
    }
}

/// Czyta tekst na głos (systemowy TTS). Używane dla "czytaj na głos".
pub fn speak(text: &str) {
    #[cfg(target_os = "android")]
    mobile::android::speak(text);
    #[cfg(target_os = "ios")]
    {
        let _ = text;
    }
    #[cfg(target_arch = "wasm32")]
    web::speak(text);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    desktop::speak(text);
}

/// Otwiera link w przeglądarce systemu (na telefonie/web w bieżącym widoku).
pub fn open_external(url: &str) {
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    {
        #[cfg(target_os = "linux")]
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(url).spawn();
        #[cfg(target_os = "windows")]
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", url])
            .spawn();
    }
    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
    {
        let _ = document::eval(&format!(
            "location.href = {};",
            crate::platform::javascript_quote(url)
        ));
    }
}

/// Bezpieczny literał tekstowy w JS.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub fn javascript_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
