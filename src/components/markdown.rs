use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Czy adres to bezpośredni link do GIF-a (na końcu ścieżki, ignorując query).
fn is_gif_url(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    path.to_ascii_lowercase().ends_with(".gif")
}

/// Strona Giphy → bezpośredni adres GIF-a. Identyfikator jest ostatnim
/// członem ścieżki (po ostatnim myślniku), np.:
/// `giphy.com/gifs/opis-3o7aD2saalBwwftBIY` →
/// `media.giphy.com/media/3o7aD2saalBwwftBIY/giphy.gif`.
/// Nie potrzebuje klucza API – obraz ładuje się jak każdy inny GIF.
fn giphy_direct(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    if !(host == "giphy.com" || host == "www.giphy.com" || host == "i.giphy.com") {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let last = path.trim_end_matches('/').rsplit('/').next()?;
    let id = last.rsplit('-').next().unwrap_or(last);
    if id.len() < 8 || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(format!("https://media.giphy.com/media/{id}/giphy.gif"))
}

/// Lekki renderer Markdown bez zewnętrznych zależności.
/// Obsługuje: bloki kodu (```), kod inline (`), **pogrubienie**, *kursywę*,
/// ~~przekreślenie~~, listy (- / *), linki http(s), a bezpośrednie linki GIF
/// są zamieniane w obrazek (chyba że `allow_gifs` jest wyłączone).
#[component]
pub fn Markdown(text: String, #[props(default = true)] allow_gifs: bool) -> Element {
    let mut blocks: Vec<Element> = Vec::new();
    let mut in_code = false;
    let mut code = String::new();
    let mut code_label = String::new();

    for line in text.split('\n') {
        if line.trim_start().starts_with("```") {
            if in_code {
                blocks.push(code_block(&code_label, &code));
                code.clear();
                code_label.clear();
            } else {
                code_label = line.trim_start().trim_start_matches('`').trim().to_string();
            }
            in_code = !in_code;
            continue;
        }
        if in_code {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            blocks.push(rsx! {
                div { class: "md-li",
                    span { class: "md-bullet", "•" }
                    span { { inline(item, allow_gifs) } }
                }
            });
        } else if line.trim().is_empty() {
            blocks.push(rsx! { div { class: "md-gap" } });
        } else {
            blocks.push(rsx! { p { class: "md-p", { inline(line, allow_gifs) } } });
        }
    }
    if in_code && !code.is_empty() {
        blocks.push(code_block(&code_label, &code));
    }

    rsx! {
        div { class: "md", {blocks.into_iter()} }
    }
}

/// Blok kodu z etykietą języka i przyciskiem kopiowania.
fn code_block(label: &str, code: &str) -> Element {
    let label = if label.is_empty() { "code".to_string() } else { label.to_string() };
    let to_copy = code.to_string();
    rsx! {
        div { class: "md-code",
            div { class: "md-code-head",
                span { "{label}" }
                button {
                    class: "md-code-copy",
                    r#type: "button",
                    onclick: move |_| crate::clipboard::copy_text(&to_copy),
                    {tid!("copy")}
                }
            }
            pre { code { "{code}" } }
        }
    }
}

fn next_special(rest: &str) -> usize {
    let mut idx = rest.len();
    for pattern in ["`", "**", "~~", "*", "http://", "https://"] {
        if let Some(found) = rest.find(pattern)
            && found < idx {
                idx = found;
            }
    }
    idx
}

fn inline(text: &str, allow_gifs: bool) -> Element {
    let mut parts: Vec<Element> = Vec::new();
    let mut rest = text;

    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('`')
            && let Some(end) = stripped.find('`') {
                let code = &stripped[..end];
                parts.push(rsx! { code { class: "md-inline-code", "{code}" } });
                rest = &stripped[end + 1..];
                continue;
            }
        if let Some(stripped) = rest.strip_prefix("**")
            && let Some(end) = stripped.find("**") {
                let bold = &stripped[..end];
                parts.push(rsx! { strong { { inline(bold, allow_gifs) } } });
                rest = &stripped[end + 2..];
                continue;
            }
        if let Some(stripped) = rest.strip_prefix("~~")
            && let Some(end) = stripped.find("~~") {
                let struck = &stripped[..end];
                parts.push(rsx! { del { { inline(struck, allow_gifs) } } });
                rest = &stripped[end + 2..];
                continue;
            }
        if let Some(stripped) = rest.strip_prefix('*')
            && let Some(end) = stripped.find('*') {
                let italic = &stripped[..end];
                parts.push(rsx! { em { { inline(italic, allow_gifs) } } });
                rest = &stripped[end + 1..];
                continue;
            }
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let url = &rest[..end];
            let gif_src = if allow_gifs {
                if is_gif_url(url) {
                    Some(url.to_string())
                } else {
                    giphy_direct(url)
                }
            } else {
                None
            };
            if let Some(src) = gif_src {
                parts.push(rsx! {
                    img {
                        class: "md-gif",
                        src: "{src}",
                        alt: "GIF",
                        loading: "lazy",
                    }
                });
            } else {
                parts.push(rsx! {
                    a {
                        href: "{url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "{url}"
                    }
                });
            }
            rest = &rest[end..];
            continue;
        }

        let end = next_special(rest).max(1).min(rest.len());
        let plain = &rest[..end];
        parts.push(rsx! { span { "{plain}" } });
        rest = &rest[end..];
    }

    rsx! { {parts.into_iter()} }
}