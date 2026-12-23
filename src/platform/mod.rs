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
    #[cfg(target_arch = "wasm32")]
    web::notify(title, body);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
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
