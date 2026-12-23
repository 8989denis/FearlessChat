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
                blocks.push(rsx! { CodeBlock { label: code_label.clone(), code: code.clone() } });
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
        blocks.push(rsx! { CodeBlock { label: code_label.clone(), code: code.clone() } });
    }

    rsx! {
        div { class: "md", {blocks.into_iter()} }
    }
}

/// Blok kodu z etykietą języka, podświetlaniem składni, przyciskiem zawijania
/// (długie linie stają się czytelne) i kopiowaniem.
#[component]
fn CodeBlock(label: String, code: String) -> Element {
    let mut wrapped = use_signal(|| false);
    let label = if label.is_empty() { "code".to_string() } else { label };
    let to_copy = code.clone();
    let tokens = tokenize(&code, &label);
    rsx! {
        div { class: if wrapped() { "md-code wrapped" } else { "md-code" },
            div { class: "md-code-head",
                span { "{label}" }
                div { class: "md-code-actions",
                    button {
                        class: "md-code-copy",
                        r#type: "button",
                        onclick: move |_| wrapped.toggle(),
                        if wrapped() { {tid!("code-unwrap")} } else { {tid!("code-wrap")} }
                    }
                    button {
                        class: "md-code-copy",
                        r#type: "button",
                        onclick: move |_| crate::clipboard::copy_text(&to_copy),
                        {tid!("copy")}
                    }
                }
            }
            pre {
                code {
                    for (class, text) in tokens {
                        span { class: "{class}", "{text}" }
                    }
                }
            }
        }
    }
}

/// Słowa kluczowe wspólne dla popularnych języków - kolorujemy je wszystkie,
/// bo blok kodu w wiadomości nie musi znać języka idealnie.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "crate",
    "def", "do", "else", "enum", "export", "extern", "false", "fn", "for", "from", "function",
    "if", "impl", "import", "in", "interface", "let", "loop", "match", "mod", "move", "mut",
    "new", "nil", "none", "null", "of", "package", "pass", "private", "pub", "raise", "return",
    "self", "static", "struct", "super", "switch", "this", "throw", "trait", "true", "try",
    "type", "typeof", "union", "unsafe", "use", "var", "void", "where", "while", "with", "yield",
];

/// Języki znaczników (HTML/XML) - osobne kolorowanie tagów i atrybutów.
fn markup_language(lang: &str) -> bool {
    matches!(
        lang.to_ascii_lowercase().as_str(),
        "html" | "htm" | "xml" | "svg" | "xhtml" | "vue" | "svelte"
    )
}

/// Języki z komentarzem `#` zamiast `//`.
fn hash_comment_language(lang: &str) -> bool {
    matches!(
        lang.to_ascii_lowercase().as_str(),
        "py" | "python" | "sh" | "bash" | "shell" | "zsh" | "toml" | "yaml" | "yml" | "rb"
            | "ruby" | "r" | "perl" | "make" | "dockerfile" | "ps1" | "powershell"
    )
}

/// Koloruje jeden znacznik HTML: nazwę tagu, atrybuty i wartości.
fn push_markup(tag: &[char], out: &mut Vec<(&'static str, String)>) {
    let text: String = tag.iter().collect();
    if text.starts_with("<!--") {
        out.push(("tok-com", text));
        return;
    }
    let mut rest = text.as_str();
    if let Some(stripped) = rest.strip_prefix("</") {
        out.push(("tok-plain", "</".into()));
        rest = stripped;
    } else if let Some(stripped) = rest.strip_prefix('<') {
        out.push(("tok-plain", "<".into()));
        rest = stripped;
    }
    // Nazwa tagu.
    let name_end = rest
        .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
        .unwrap_or(rest.len());
    if name_end > 0 {
        out.push(("tok-kw", rest[..name_end].to_string()));
        rest = &rest[name_end..];
    }
    // Atrybuty i ich wartości.
    while !rest.is_empty() {
        let ch = rest.chars().next().unwrap();
        if ch == '"' || ch == '\'' {
            let end = rest[1..].find(ch).map(|p| p + 2).unwrap_or(rest.len());
            out.push(("tok-str", rest[..end].to_string()));
            rest = &rest[end..];
        } else if ch.is_alphanumeric() || ch == ':' || ch == '-' || ch == '_' {
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == ':' || c == '-' || c == '_'))
                .unwrap_or(rest.len());
            out.push(("tok-type", rest[..end].to_string()));
            rest = &rest[end..];
        } else {
            let mut chars = rest.chars();
            let one = chars.next().unwrap();
            out.push(("tok-plain", one.to_string()));
            rest = chars.as_str();
        }
    }
}

/// Prosty tokenizer do kolorowania: komentarze, łańcuchy, liczby, słowa
/// kluczowe, wywołania funkcji i typy (WielkaLitera). Zwraca pary
/// (klasa CSS, tekst) - sklejone fragmenty zwykłego tekstu.
fn tokenize(code: &str, lang: &str) -> Vec<(&'static str, String)> {
    let hash = hash_comment_language(lang);
    let markup = markup_language(lang);
    let chars: Vec<char> = code.chars().collect();
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut plain = String::new();
    let mut i = 0;

    let flush = |plain: &mut String, out: &mut Vec<(&'static str, String)>| {
        if !plain.is_empty() {
            out.push(("tok-plain", std::mem::take(plain)));
        }
    };

    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or('\0');
        // Znaczniki HTML/XML: cały tag naraz (nazwa, atrybuty, wartości).
        if markup && c == '<' {
            flush(&mut plain, &mut out);
            let mut end = i + 1;
            let mut quote = '\0';
            while end < chars.len() {
                let ch = chars[end];
                if quote != '\0' {
                    if ch == quote {
                        quote = '\0';
                    }
                } else if ch == '"' || ch == '\'' {
                    quote = ch;
                } else if ch == '>' {
                    end += 1;
                    break;
                }
                end += 1;
            }
            push_markup(&chars[i..end], &mut out);
            i = end;
            continue;
        }
        // Komentarze.
        if (c == '/' && next == '/') || (c == '#' && hash) {
            flush(&mut plain, &mut out);
            let mut text = String::new();
            while i < chars.len() && chars[i] != '\n' {
                text.push(chars[i]);
                i += 1;
            }
            out.push(("tok-com", text));
            continue;
        }
        if c == '/' && next == '*' {
            flush(&mut plain, &mut out);
            let mut text = String::new();
            while i < chars.len() {
                text.push(chars[i]);
                if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    text.push('/');
                    i += 2;
                    break;
                }
                i += 1;
            }
            out.push(("tok-com", text));
            continue;
        }
        // Łańcuchy (z obsługą ucieczek).
        if c == '"' || c == '\'' || c == '`' {
            flush(&mut plain, &mut out);
            let quote = c;
            let mut text = String::new();
            text.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                text.push(ch);
                i += 1;
                if ch == '\\' && i < chars.len() {
                    text.push(chars[i]);
                    i += 1;
                    continue;
                }
                if ch == quote || (ch == '\n' && quote != '`') {
                    break;
                }
            }
            out.push(("tok-str", text));
            continue;
        }
        // Liczby.
        if c.is_ascii_digit() {
            flush(&mut plain, &mut out);
            let mut text = String::new();
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '.' | '_' | 'x'))
            {
                text.push(chars[i]);
                i += 1;
            }
            out.push(("tok-num", text));
            continue;
        }
        // Identyfikatory.
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let lower = word.to_ascii_lowercase();
            let mut lookahead = i;
            while lookahead < chars.len() && chars[lookahead] == ' ' {
                lookahead += 1;
            }
            let class = if KEYWORDS.contains(&lower.as_str()) {
                "tok-kw"
            } else if chars.get(lookahead) == Some(&'(') {
                "tok-fn"
            } else if c.is_uppercase() {
                "tok-type"
            } else {
                plain.push_str(&word);
                continue;
            };
            flush(&mut plain, &mut out);
            out.push((class, word));
            continue;
        }
        plain.push(c);
        i += 1;
    }
    flush(&mut plain, &mut out);
    out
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
#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(tokens: Vec<(&'static str, String)>) -> Vec<(&'static str, &'static str)> {
        tokens
            .into_iter()
            .map(|(class, text)| (class, Box::leak(text.into_boxed_str()) as &'static str))
            .collect()
    }

    #[test]
    fn gif_urls_are_detected_ignoring_query_and_fragment() {
        assert!(is_gif_url("https://example.com/a.gif"));
        assert!(is_gif_url("https://example.com/a.GIF?x=1"));
        assert!(is_gif_url("https://example.com/a.gif#frag"));
        assert!(!is_gif_url("https://example.com/a.png"));
        assert!(!is_gif_url("https://example.com/gif"));
    }

    #[test]
    fn giphy_pages_become_direct_gifs() {
        assert_eq!(
            giphy_direct("https://giphy.com/gifs/cat-3o7aD2saalBwwftBIY"),
            Some("https://media.giphy.com/media/3o7aD2saalBwwftBIY/giphy.gif".to_string())
        );
        assert_eq!(
            giphy_direct("https://www.giphy.com/gifs/3o7aD2saalBwwftBIY/"),
            Some("https://media.giphy.com/media/3o7aD2saalBwwftBIY/giphy.gif".to_string())
        );
        assert_eq!(giphy_direct("https://example.com/gifs/3o7aD2saalBwwftBIY"), None);
        assert_eq!(giphy_direct("https://giphy.com/gifs/short"), None);
        assert_eq!(giphy_direct("nie url"), None);
    }

    #[test]
    fn html_tags_split_into_name_attributes_and_values() {
        assert_eq!(
            pairs(tokenize("<div class=\"box\">", "html")),
            vec![
                ("tok-plain", "<"),
                ("tok-kw", "div"),
                ("tok-plain", " "),
                ("tok-type", "class"),
                ("tok-plain", "="),
                ("tok-str", "\"box\""),
                ("tok-plain", ">"),
            ]
        );
    }

    #[test]
    fn html_comments_and_closing_tags() {
        assert_eq!(
            pairs(tokenize("<!-- hi -->", "xml")),
            vec![("tok-com", "<!-- hi -->")]
        );
        assert_eq!(
            pairs(tokenize("</div>", "svg")),
            vec![("tok-plain", "</"), ("tok-kw", "div"), ("tok-plain", ">")]
        );
    }

    #[test]
    fn markup_rules_only_apply_to_markup_languages() {
        assert_eq!(
            pairs(tokenize("<T>", "rust")),
            vec![("tok-plain", "<"), ("tok-type", "T"), ("tok-plain", ">")]
        );
    }

    #[test]
    fn rust_keywords_functions_types_and_numbers() {
        assert_eq!(
            pairs(tokenize("let Foo = bar(1);", "rust")),
            vec![
                ("tok-kw", "let"),
                ("tok-plain", " "),
                ("tok-type", "Foo"),
                ("tok-plain", " = "),
                ("tok-fn", "bar"),
                ("tok-plain", "("),
                ("tok-num", "1"),
                ("tok-plain", ");"),
            ]
        );
    }

    #[test]
    fn hash_is_a_comment_only_in_hash_languages() {
        assert_eq!(
            pairs(tokenize("# note", "python")),
            vec![("tok-com", "# note")]
        );
        assert!(!tokenize("#[derive(Debug)]", "rust")
            .iter()
            .any(|(class, _)| *class == "tok-com"));
    }

    #[test]
    fn strings_keep_escapes_and_block_comments_terminate() {
        let tokens = tokenize("\"a\\\"b\" /* x */", "rust");
        assert_eq!(tokens[0], ("tok-str", "\"a\\\"b\"".to_string()));
        assert_eq!(tokens[2], ("tok-com", "/* x */".to_string()));
    }

    #[test]
    fn next_special_finds_the_nearest_marker() {
        assert_eq!(next_special("abc **bold** `code`"), 4);
        assert_eq!(next_special("http://x"), 0);
        assert_eq!(next_special("plain"), 5);
    }
}
