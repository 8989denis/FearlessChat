//! Dziennik deweloperski: pierścieniowy bufor zdarzeń aplikacji.
//!
//! Zbiera to, co dzieje się w kluczowych miejscach (sieć, baza, media, błędy)
//! i pokazuje w Ustawieniach → Deweloper. Na telefonie da się go odczytać
//! przez ADB (drzewo dostępności), więc debugging działa bez debuggera.
//!
//! **Tylko buildy debug** (albo z jawną flagą `dev-console` do testów na
//! telefonie): w zwykłym release `log` jest pustą funkcją, a karta w
//! ustawieniach się nie renderuje – konsola nie trafia do wersji dla ludzi.

use crate::components::Modal;
use dioxus::prelude::*;

#[cfg(any(debug_assertions, feature = "dev-console"))]
mod imp {
    use std::sync::Mutex;

    /// Maksymalna liczba wpisów (starsze wypadają).
    const MAX_ENTRIES: usize = 300;

    static ENTRIES: Mutex<Vec<String>> = Mutex::new(Vec::new());

    /// Dopisuje zdarzenie z czasem lokalnym.
    pub fn log(message: impl Into<String>) {
        let time = chrono::Local::now().format("%H:%M:%S");
        let line = format!("{time}  {}", message.into());
        // Zdalnie (logcat) też ma to być widoczne.
        eprintln!("[dev] {line}");
        if let Ok(mut entries) = ENTRIES.lock() {
            entries.push(line);
            let len = entries.len();
            if len > MAX_ENTRIES {
                entries.drain(..len - MAX_ENTRIES);
            }
        }
    }

    pub fn entries() -> Vec<String> {
        ENTRIES.lock().map(|guard| guard.clone()).unwrap_or_default()
    }

    pub fn clear() {
        if let Ok(mut entries) = ENTRIES.lock() {
            entries.clear();
        }
    }
}

#[cfg(any(debug_assertions, feature = "dev-console"))]
pub use imp::{entries, log};

#[cfg(any(debug_assertions, feature = "dev-console"))]
pub fn clear() {
    imp::clear();
}

#[cfg(not(any(debug_assertions, feature = "dev-console")))]
pub fn log(_message: impl Into<String>) {}

#[cfg(not(any(debug_assertions, feature = "dev-console")))]
pub fn entries() -> Vec<String> {
    Vec::new()
}

#[cfg(not(any(debug_assertions, feature = "dev-console")))]
pub fn clear() {}

/// Karta „Deweloper” w ustawieniach (tylko debug).
#[cfg(any(debug_assertions, feature = "dev-console"))]
#[component]
pub fn DevLogCard() -> Element {
    let mut open = use_signal(|| false);
    let mut lines = use_signal(entries);

    rsx! {
        section { class: "card",
            h2 { class: "section-title", "Deweloper" }
            p { class: "muted", "Dziennik zdarzeń aplikacji (tylko build debug)." }
            div { class: "actions",
                button {
                    class: "btn btn-soft btn-sm",
                    r#type: "button",
                    onclick: move |_| {
                        lines.set(entries());
                        open.set(true);
                    },
                    "Pokaż dziennik"
                }
                button {
                    class: "btn btn-ghost btn-sm",
                    r#type: "button",
                    onclick: move |_| {
                        clear();
                        lines.set(Vec::new());
                    },
                    "Wyczyść"
                }
            }
        }
        if open() {
            Modal { title: "Dziennik".to_string(), on_close: move |_| open.set(false),
                pre { class: "devlog", {lines().join("\n")} }
            }
        }
    }
}

/// W release nic nie renderujemy – żadnych śladów konsoli w aplikacji.
#[cfg(not(any(debug_assertions, feature = "dev-console")))]
#[component]
pub fn DevLogCard() -> Element {
    rsx! {}
}

/// Compat alias.
pub fn settings_card() -> Element { rsx! { DevLogCard {} } }

/// Zapis do dziennika i logcatu: `dev_log!("wysłano {} B", len)`.
#[macro_export]
macro_rules! dev_log {
    ($($arg:tt)*) => {
        $crate::devlog::log(format!($($arg)*))
    };
}
