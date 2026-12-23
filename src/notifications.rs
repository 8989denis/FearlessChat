//! Powiadomienia systemowe - jedna funkcja dla wszystkich platform.
//!
//! - Android: wywołanie cienkiego mostu w Kotlinie (`MainActivity.AndroidBridge`),
//!   który tworzy powiadomienie API Androida (kanał, uprawnienie, dotknięcie
//!   otwiera czat). Cała logika - tytuł, treść, kiedy - jest tutaj w Rust.
//! - Linux/macOS/Windows: natywne powiadomienie systemu przez `notify-rust`
//!   (Linux: freedesktop/D-Bus - tak samo GNOME, KDE, XFCE; macOS: Centrum
//!   powiadomień; Windows: toast).
//! - Web: Notification API przeglądarki.

#[cfg(any(target_os = "android", target_arch = "wasm32"))]
use dioxus::prelude::*;

/// Pokazuje powiadomienie o nowej wiadomości. `contact_id` służy Androidowi
/// do otwarcia właściwego czatu po dotknięciu.
pub fn show(title: &str, body: &str, contact_id: &str) {
    #[cfg(target_os = "android")]
    {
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
    #[cfg(all(target_arch = "wasm32", not(target_os = "android")))]
    {
        let _ = contact_id;
        let script = format!(
            r#"
            if (window.Notification) {{
                if (Notification.permission === 'granted') {{
                    new Notification({title}, {{ body: {body} }});
                }} else if (Notification.permission !== 'denied') {{
                    Notification.requestPermission();
                }}
            }}
            "#,
            title = js_string(title),
            body = js_string(body),
        );
        spawn(async move {
            let _ = document::eval(&script).await;
        });
    }
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    {
        let _ = contact_id;
        let title = title.to_string();
        let body = body.to_string();
        tokio::task::spawn_blocking(move || {
            let mut notification = notify_rust::Notification::new();
            notification
                .appname(crate::APP_NAME)
                .summary(&title)
                .body(&body);
            #[cfg(target_os = "linux")]
            {
                // Ikona aplikacji: plik hicolor instalowany przy starcie
                // (main.rs), a w ostateczności nazwa z motywu ikon.
                let icon = notification_icon();
                notification.icon(&icon);
                notification.hint(notify_rust::Hint::DesktopEntry("souls".into()));
            }
            let _ = notification.show();
        });
    }
}

/// Ikona aplikacji dla powiadomień na Linuksie.
#[cfg(target_os = "linux")]
fn notification_icon() -> String {
    if let Some(home) = std::env::var_os("HOME") {
        let path = std::path::PathBuf::from(home)
            .join(".local/share/icons/hicolor/256x256/apps/souls.png");
        if path.exists() {
            return path.to_string_lossy().to_string();
        }
    }
    "souls".to_string()
}

/// Bezpieczny literał tekstowy w JS (cudzysłowy, odwrotne ukośniki, nowe linie).
#[cfg(any(target_os = "android", target_arch = "wasm32"))]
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
