//! Web: przeglądarka (Notification API) i serwer relay mixnetu.

use dioxus::prelude::*;

#[cfg(feature = "server")]
pub mod server;

/// Powiadomienie przeglądarki (Notification API wymaga zgody użytkownika).
pub fn notify(title: &str, body: &str) {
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

/// Bezpieczny literał tekstowy w JS.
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
