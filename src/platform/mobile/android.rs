//! Android: cienkie wywołania mostu Kotlin z [`MainActivity`].
//!
//! Cała logika (tytuł, treść, kiedy pokazać) jest w Rust; Kotlin tylko tworzy
//! powiadomienie API Androida i obsługuje dotknięcie.

use dioxus::prelude::*;

/// Powiadomienie o nowej wiadomości. `contact_id` otwiera właściwy czat po
/// dotknięciu powiadomienia.
pub fn notify(title: &str, body: &str, contact_id: &str) {
    let script = format!(
        "window.FearlessAndroid && window.FearlessAndroid.notify({}, {}, {});",
        js_string(title),
        js_string(body),
        js_string(contact_id),
    );
    spawn(async move {
        let _ = document::eval(&script).await;
    });
}

/// Czytanie na głos przez Android TTS (most Kotlin).
pub fn speak(text: &str) {
    let script = format!(
        "window.FearlessAndroid && window.FearlessAndroid.speak && window.FearlessAndroid.speak({});",
        js_string(text),
    );
    spawn(async move {
        let _ = document::eval(&script).await;
    });
}

/// Bezpieczny literał tekstowy w JS (cudzysłowy, odwrotne ukośniki, nowe linie).
fn js_string(value: &str) -> String {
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
