//! Kopiowanie do schowka przez JS (z awaryjną ścieżką dla WebView bez
//! `navigator.clipboard`, np. starych WebView2 / własnych schematów).

use dioxus::prelude::*;

/// Bezpieczny literał napisowy JavaScript (bez zależności od JSON).
pub(crate) fn js_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn copy_text(text: &str) {
    let js = format!(
        r#"
        (async () => {{
            const text = {};
            try {{
                if (navigator.clipboard && window.isSecureContext) {{
                    await navigator.clipboard.writeText(text);
                }} else {{
                    const ta = document.createElement('textarea');
                    ta.value = text;
                    ta.style.position = 'fixed';
                    ta.style.opacity = '0';
                    document.body.appendChild(ta);
                    ta.select();
                    try {{ document.execCommand('copy'); }} catch (_) {{}}
                    ta.remove();
                }}
            }} catch (_) {{}}
            dioxus.send("ok");
        }})();
        "#,
        js_string(text)
    );
    spawn(async move {
        let mut ev = document::eval(&js);
        let _ = ev.recv::<String>().await;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_js_strings() {
        assert_eq!(js_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(js_string("linia\nnowa"), "\"linia\\nnowa\"");
        assert_eq!(js_string("zażółć"), "\"zażółć\"");
    }
}
