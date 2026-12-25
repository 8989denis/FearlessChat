use crate::clipboard::copy_text;
use crate::components::{Avatar, Modal, NetPill, QRCode};
use crate::model::{Identity, State, Theme, format_bytes};
use crate::nav::use_navigation;
use crate::state::NET_ADDRESS;
use crate::views::{ExportModal, ImportModal, WalletCard};
use dioxus::prelude::*;
use dioxus_i18n::prelude::I18n;
use dioxus_i18n::tid;

/// Procentowe kodowanie do adresu URL (GitHub przyjmuje w query).
fn url_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len() * 3);
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Języki dostępne w `locales/` (nazwa własna, bez tłumaczenia).
const LANGUAGES: &[(&str, &str)] = &[
    ("pl-PL", "Polski"),
    ("szl-PL", "Ślōnski"),
    ("en-US", "English"),
    ("de-DE", "Deutsch"),
    ("es-ES", "Español"),
    ("fr-FR", "Français"),
    ("it-IT", "Italiano"),
    ("pt-BR", "Português (BR)"),
    ("ru-RU", "Русский"),
    ("uk-UA", "Українська"),
    ("ja-JP", "日本語"),
    ("zh-CN", "中文（简体）"),
    ("zh-TW", "中文（繁體）"),
];

/// Język systemu (desktop/Android) dopasowany do listy: pełny kod, potem sam
/// kod języka (np. „pl” → „pl-PL”, „zh-TW” → „zh-TW”). Poza listą → en-US.
fn system_language() -> (&'static str, &'static str) {
    let locale = sys_locale::get_locale().unwrap_or_default();
    if let Some(found) = LANGUAGES
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(&locale))
        .copied()
    {
        return found;
    }
    let prefix = locale.get(..2).unwrap_or_default();
    LANGUAGES
        .iter()
        .find(|(code, _)| code.get(..2).is_some_and(|c| c.eq_ignore_ascii_case(prefix)))
        .copied()
        .unwrap_or(("en-US", "English"))
}

/// Dostępne rozmiary czcionki (procent bazowy). Krok w px, nie suwak z procentami.
const FONT_STEPS: &[u8] = &[87, 94, 100, 106, 112, 125];

fn font_index(scale: u8) -> usize {
    let value = if scale == 0 { 100 } else { scale };
    FONT_STEPS
        .iter()
        .position(|v| *v == value)
        .unwrap_or(2)
}

/// Nazwa materiału wyglądu (pusty = domyślny).
fn extensions_material(state: &State) -> String {
    state
        .extensions()
        .material
        .unwrap_or_else(|| "default".to_string())
}

/// Mała ikona „i” - wyjaśnienie ustawienia w dymku po najechaniu
/// lub przytrzymaniu (dotyk).
#[component]
fn InfoTip(text: String) -> Element {
    rsx! {
        span { class: "info-tip", tabindex: "0",
            span { class: "info-dot", "i" }
            span { class: "info-bubble", "{text}" }
        }
    }
}

/// Ikona kategorii ustawień (dekoracyjna).
fn category_icon(index: usize) -> Element {
    let path = match index {
        0 => "M12 3a9 9 0 1 0 0 18c1.7 0 2.5-1 2.5-2.2 0-1.4-1.3-1.8-1.3-3 0-1 .8-1.8 2-1.8h1.6A4.2 4.2 0 0 0 21 9.8C21 6 17 3 12 3Z",
        1 => "M4 5h16M4 12h16M4 19h10",
        2 => "M12 4.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4Zm-5 7c0-1.1.9-2 2-2h6a2 2 0 0 1 2 2v1l2 2v3h-4v-3H9v3H5v-3l2-2v-1Z",
        3 => "M4 7h10M4 12h6m4 0 2 2 4-5M4 17h6",
        4 => "M12 3l7 3v5c0 4.4-3 8.4-7 10-4-1.6-7-5.6-7-10V6l7-3Z",
        5 => "M4 7c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3Zm0 0v10c0 1.7 3.6 3 8 3s8-1.3 8-3V7",
        6 => "M9.5 9a2.5 2.5 0 1 1 4.2 1.8c-.9.8-1.7 1.3-1.7 2.7M12 17h.01M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z",
        7 => "M12 8h.01M11 12h1v4h1m7-4a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z",
        8 => "M8 9l-3 3 3 3M16 9l3 3-3 3M13 8l-2 8",
        _ => "M12 5v14M5 12h14",
    };
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "20",
            height: "20",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "{path}" }
        }
    }
}

/// Sekcje ustawień (zakładka Ja). Pierwsza pokazuje wszystko naraz.
const SECTIONS: &[&str] = &[
    "settings-appearance",
    "settings-language",
    "settings-accessibility",
    "settings-functionality",
    "settings-privacy",
    "settings-data",
    "settings-help",
    "settings-about",
    "settings-developer",
];

/// Zakładka Ja = tożsamości i ustawienia w sekcjach: klik w tożsamość edytuje ją,
/// przytrzymanie przełącza. Motyw, kolor akcentu i język dotyczą całej aplikacji.
#[component]
pub fn Me() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut i18n = use_context::<I18n>();

    let mut section = use_signal(|| 0usize);
    let mut edit_open = use_signal(|| false);
    let mut edit_id = use_signal(String::new);
    let mut edit_name = use_signal(String::new);
    let mut edit_surname = use_signal(String::new);
    let mut edit_bio = use_signal(String::new);
    let mut name_inline = use_signal(|| false);
    let mut verify_open = use_signal(|| false);
    let mut qr_open = use_signal(|| false);
    let mut qr_scan = use_signal(|| false);
    let mut adding = use_signal(|| false);
    let mut new_name = use_signal(String::new);
    let mut confirm_delete = use_signal(|| Option::<String>::None);
    let mut nav = use_navigation();
    let mut db_pw = use_signal(String::new);
    let mut db_pw2 = use_signal(String::new);
    let mut db_msg = use_signal(|| Option::<(bool, &'static str)>::None);
    let mut db_error = use_signal(|| Option::<String>::None);
    let mut db_encrypted = use_signal(crate::store::is_encrypted);
    let mut export_all = use_signal(|| false);
    let mut import_open = use_signal(|| false);
    // Blokada aplikacji PIN-em = hasło szyfrujące bazę.
    let mut pin_setup_open = use_signal(|| false);
    let mut pin_msg = use_signal(|| Option::<(bool, &'static str)>::None);
    // Zgłoszenia: błąd, propozycja funkcji, inne - tworzą issue na GitHubie.
    let mut feedback_open = use_signal(|| false);
    let mut feedback_kind = use_signal(|| "bug".to_string());
    let mut feedback_subject = use_signal(String::new);
    let mut feedback_body = use_signal(String::new);
    let mut feedback_diag = use_signal(|| true);
    // Most powiadomień istnieje tylko na Androidzie - przycisk testowy też.
    let is_android = cfg!(target_os = "android");

    let snapshot = state();
    let Some(identity) = snapshot.active_identity().cloned() else {
        return rsx! {};
    };
    let identities: Vec<Identity> = snapshot.identities.clone();
    let theme = snapshot.theme;
    let language = snapshot.language.clone();
    let accent = snapshot.accent.clone();
    let font_scale = match snapshot.font_scale {
        0 => 100,
        value => value,
    };
    let font_idx = font_index(font_scale);
    let font_px = ((16.0 * font_scale as f32) / 100.0).round() as u32;
    let accent_value = if accent.is_empty() {
        "#0084ff".to_string()
    } else {
        accent.clone()
    };
    let material = extensions_material(&snapshot);
    let accent_label = if accent.is_empty() {
        tid!("me-accent-default").to_string()
    } else {
        accent.clone()
    };

    // Statystyki liczymy tylko wtedy, gdy sekcja „Dane” jest naprawdę widoczna
    // - jedno przejście po wiadomościach zamiast skanowania ich per kontakt.
    let (stats, total_bytes) = if section() == 6 {
        let by_contact = snapshot.chat_stats_all();
        let stats: Vec<(crate::model::Contact, usize, u64)> = snapshot
            .contacts_for(&identity.id)
            .into_iter()
            .map(|contact| {
                let (count, bytes) =
                    by_contact.get(contact.id.as_str()).copied().unwrap_or((0, 0));
                (contact.clone(), count, bytes)
            })
            .collect();
        let total = stats.iter().map(|(_, _, bytes)| *bytes).sum();
        (stats, total)
    } else {
        (Vec::new(), 0)
    };

    let live_address = NET_ADDRESS();
    let address = if !live_address.is_empty() {
        live_address
    } else {
        snapshot.mixnet_address.clone().unwrap_or_default()
    };
    let invite = if address.is_empty() {
        String::new()
    } else {
        format!("souls://chat/{address}")
    };

    // Bezpieczeństwo: liczby liczone z bieżącego stanu, nie zahardkodowane.
    let peer_contacts: Vec<&crate::model::Contact> =
        snapshot.contacts.iter().filter(|c| !c.is_self).collect();
    let ready_count = peer_contacts
        .iter()
        .filter(|c| crate::crypto::is_ready(c))
        .count();
    let peer_count = peer_contacts.len();
    let group_count = snapshot.ml_groups.len();
    let ciphersuite = format!("{:?}", crate::crypto::CIPHERSUITE);

    // 0 = hub z kontami i kategoriami, 1.. = konkretna kategoria.
    let show = move |n: usize| section() == n;
    let extensions = snapshot.extensions();

    let add = move |evt: FormEvent| {
        evt.prevent_default();
        let value = new_name().trim().to_string();
        if value.is_empty() {
            return;
        }
        state.write().add_identity(&value);
        new_name.set(String::new());
        adding.set(false);
    };

    let save_edit = move |evt: FormEvent| {
        evt.prevent_default();
        let id = edit_id();
        let name = edit_name().trim().to_string();
        let surname = edit_surname().trim().to_string();
        let bio = edit_bio().trim().to_string();
        if id.is_empty() || name.is_empty() {
            return;
        }
        state.write().edit_identity(&id, &name, &surname, &bio);
        edit_open.set(false);
    };

    rsx! {
        div { class: "page",
            header { class: "page-head",
                div { }
                NetPill {}
            }

            // Duży kafelek konta - jak w Messengerze: kto jest zalogowany.
            if section() == 0 {
            section { class: "account-card",
                Avatar {
                    name: identity.name.clone(),
                    seed: identity.seed,
                    size: "lg".to_string(),
                }
                div { class: "account-main",
                    if name_inline() {
                        input {
                            class: "input",
                            r#type: "text",
                            maxlength: "60",
                            value: "{edit_name}",
                            oninput: move |e| edit_name.set(e.value()),
                            onblur: {
                                let id = identity.id.clone();
                                let mut state = state;
                                move |_| {
                                    let name = edit_name().trim().to_string();
                                    if !name.is_empty() {
                                        state.write().edit_identity(&id, &name, "", "");
                                    }
                                    name_inline.set(false);
                                }
                            },
                            onkeydown: {
                                let id = identity.id.clone();
                                let mut state = state;
                                move |e: KeyboardEvent| {
                                    if e.key() == Key::Enter {
                                        let name = edit_name().trim().to_string();
                                        if !name.is_empty() {
                                            state.write().edit_identity(&id, &name, "", "");
                                        }
                                        name_inline.set(false);
                                    }
                                }
                            }
                        }
                    } else {
                        button {
                            class: "account-name",
                            style: "background:none;border:none;padding:0;text-align:left;cursor:pointer;",
                            r#type: "button",
                            onclick: {
                                let identity = identity.clone();
                                move |_| {
                                    edit_id.set(identity.id.clone());
                                    edit_name.set(identity.name.clone());
                                    edit_surname.set(String::new());
                                    edit_bio.set(String::new());
                                    name_inline.set(true);
                                }
                            },
                            "{identity.name}"
                        }
                    }
                }
                div { style: "margin-left:auto; display:flex; gap:8px; align-items:center;",
                    button {
                        class: "btn btn-ghost btn-sm",
                        r#type: "button",
                        aria_label: "QR",
                        title: "QR",
                        onclick: move |_| qr_open.set(true),
                        svg { view_box: "0 0 24 24", width: "18", height: "18", fill: "currentColor",
                            path { d: "M3 3h8v8H3V3zm2 2v4h4V5H5zm8-2h8v8h-8V3zm2 2v4h4V5h-4zM3 13h8v8H3v-8zm2 2v4h4v-4H5zm10 0h2v2h-2v-2zm2 2h2v2h-2v-2zm-2 2h2v2h-2v-2zm4-4h2v4h-2v-4zm0 6h2v2h-2v-2zm-4 0h2v2h-2v-2z" }
                        }
                    }
                    button {
                        class: "btn btn-ghost btn-sm",
                        r#type: "button",
                        onclick: move |_| verify_open.set(true),
                        "Zweryfikuj"
                    }
                    button {
                        class: "btn btn-danger btn-sm",
                        r#type: "button",
                        onclick: {
                            let id = identity.id.clone();
                            move |_| confirm_delete.set(Some(id.clone()))
                        },
                        {tid!("me-identity-delete")}
                    }
                }
            }
            }

            if section() == 0 {
                // Konta jako kółka: klik przełącza tożsamość, ołówek w kafelku
                // wyżej edytuje aktywną, a pełne zarządzanie jest w „Konto”.
                div { class: "identity-circles",
                    for item in identities.clone() {
                        {
                            let active = item.id == identity.id;
                            let id_switch = item.id.clone();
                            rsx! {
                                button {
                                    key: "{item.id}",
                                    class: if active { "identity-circle active" } else { "identity-circle" },
                                    r#type: "button",
                                    aria_pressed: if active { "true" } else { "false" },
                                    onclick: move |_| {
                                        state.write().active_identity = Some(id_switch.clone());
                                    },
                                    Avatar {
                                        name: item.name.clone(),
                                        seed: item.seed,
                                        size: "md".to_string(),
                                    }
                                    span { class: "identity-circle-name", "{item.name}" }
                                }
                            }
                        }
                    }
                    button {
                        class: "identity-circle add",
                        r#type: "button",
                        aria_label: tid!("me-add-identity"),
                        onclick: move |_| adding.set(true),
                        "+"
                    }
                }

                div { class: "settings-hub",
                    for (index, key) in SECTIONS.iter().enumerate() {
                        button {
                            key: "{key}",
                            class: "settings-cat",
                            r#type: "button",
                            onclick: move |_| section.set(index + 1),
                            span { class: "settings-cat-icon", {category_icon(index)} }
                            span { class: "settings-cat-label", {tid!(key)} }
                            span { class: "settings-cat-arrow", "›" }
                        }
                    }
                }
            } else {
                div { class: "settings-head",
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: tid!("common-back"),
                        title: tid!("common-back"),
                        onclick: move |_| section.set(0),
                        "‹"
                    }
                    h2 { class: "settings-head-title", {tid!(SECTIONS[section() - 1])} }
                }
            }

            // ---------- WYGLĄD ----------
            if show(1) {
                // Podgląd na żywo: motyw, akcent, materiał i czcionka
                // składają się na przykładowy czat - jak w Telegramie.
                section { class: "card chat-preview-card",
                    h2 { class: "section-title", {tid!("preview-title")} }
                    div {
                        class: "chat-preview theme-{theme.id()} material-{material}",
                        style: "--accent: {accent_value}; font-size: {font_px}px;",
                        div { class: "preview-head",
                            Avatar {
                                name: identity.name.clone(),
                                seed: identity.seed,
                                size: "sm".to_string(),
                            }
                            span { class: "preview-name", "{identity.name}" }
                            span { class: "preview-dot" }
                        }
                        div { class: "preview-body",
                            div { class: "bubble-row them",
                                div { class: "bubble", {tid!("preview-them")} }
                            }
                            div { class: "bubble-row me",
                                div { class: "bubble bubble-me", {tid!("preview-me")} }
                            }
                        }
                        div { class: "preview-composer",
                            span { class: "preview-input", {tid!("chat-placeholder")} }
                            span { class: "preview-send", "➤" }
                        }
                    }
                }
                section { class: "card",
                    div { class: "theme-grid",
                        for item in Theme::ALL.iter().copied() {
                            button {
                                key: "{item.id()}",
                                class: if item == theme { "theme-swatch active" } else { "theme-swatch" },
                                r#type: "button",
                                aria_pressed: if item == theme { "true" } else { "false" },
                                onclick: move |_| state.write().theme = item,
                                span { class: "theme-preview theme-{item.id()}" }
                                span { class: "theme-name", {tid!(item.name_key())} }
                            }
                        }
                    }
                }
                section { class: "card",
                    h2 { class: "section-title", {tid!("me-material")} }
                    InfoTip { text: tid!("me-material-hint").to_string() }
                    p { class: "muted", {tid!("me-material-hint")} }
                    div { class: "chip-row",
                        for (value, key) in [("", "material-default"), ("matte", "material-matte"), ("glass", "material-glass"), ("frosted", "material-frosted"), ("noir", "material-noir")] {
                            button {
                                key: "{key}",
                                class: if extensions.material.clone().unwrap_or_default() == value { "filter-chip active" } else { "filter-chip" },
                                r#type: "button",
                                onclick: {
                                    let mut state = state;
                                    move |_| {
                                        let mut extensions = state.peek().extensions();
                                        extensions.material = if value.is_empty() { None } else { Some(value.to_string()) };
                                        state.write().set_extensions(&extensions);
                                    }
                                },
                                {tid!(key)}
                            }
                        }
                    }
                }
                section { class: "card",
                    h2 { class: "section-title", {tid!("me-accent")} }
                    InfoTip { text: tid!("me-accent-hint").to_string() }
                    p { class: "muted", {tid!("me-accent-hint")} }
                    div { class: "color-row",
                        input {
                            r#type: "color",
                            class: "color-input",
                            aria_label: tid!("me-accent"),
                            value: "{accent_value}",
                            oninput: move |e| state.write().accent = e.value(),
                        }
                        span { class: "color-value", "{accent_label}" }
                        button {
                            class: "btn btn-ghost btn-sm",
                            r#type: "button",
                            onclick: move |_| state.write().accent = String::new(),
                            {tid!("me-reset")}
                        }
                    }
                }
                section { class: "card",
                    h2 { class: "section-title", {tid!("me-font-size")} }
                    InfoTip { text: tid!("me-font-size-hint").to_string() }
                    p { class: "muted", {tid!("me-font-size-hint")} }
                    div { class: "font-stepper",
                        button {
                            class: "icon-btn",
                            r#type: "button",
                            aria_label: tid!("me-font-smaller"),
                            disabled: font_idx == 0,
                            onclick: move |_| {
                                let index = font_index(state().font_scale).saturating_sub(1);
                                state.write().font_scale = FONT_STEPS[index];
                            },
                            "−"
                        }
                        span { class: "font-value", "{font_px} px" }
                        button {
                            class: "icon-btn",
                            r#type: "button",
                            aria_label: tid!("me-font-bigger"),
                            disabled: font_idx + 1 >= FONT_STEPS.len(),
                            onclick: move |_| {
                                let index = (font_index(state().font_scale) + 1)
                                    .min(FONT_STEPS.len() - 1);
                                state.write().font_scale = FONT_STEPS[index];
                            },
                            "+"
                        }
                    }
                }
            }

            // ---------- JĘZYK ----------
            if show(2) {
                section { class: "card",
                    h2 { class: "section-title", {tid!("me-language")} }
                    InfoTip { text: tid!("me-language-hint").to_string() }
                    div { class: "lang-list",
                        // Domyślny: język urządzenia (desktop/Android), w nawiasie nazwa.
                        button {
                            key: "default",
                            class: if language.is_none() { "lang-chip active" } else { "lang-chip" },
                            r#type: "button",
                            onclick: move |_| {
                                state.write().language = None;
                                let (code, _) = system_language();
                                if let Ok(id) = code.parse() {
                                    i18n.set_language(id);
                                }
                            },
                            {tid!("language-default", language: system_language().1)}
                        }
                        for (code, native) in LANGUAGES.iter().copied() {
                            button {
                                key: "{code}",
                                class: if language.as_deref() == Some(code) { "lang-chip active" } else { "lang-chip" },
                                r#type: "button",
                                onclick: move |_| {
                                    state.write().language = Some(code.to_string());
                                    if let Ok(id) = code.parse() {
                                        i18n.set_language(id);
                                    }
                                },
                                "{native}"
                            }
                        }
                    }
                    p { class: "hint", {tid!("me-language-hint")} }
                }
            }

            // ---------- PRYWATNOŚĆ ----------
            if show(5) {
                section { class: "card verify-card",
                    div { class: "verify-head",
                        span { class: "info-icon", "✓" }
                        div {
                            h2 { {tid!("me-verification-title")} }
                            span { class: "pill pill-muted", {tid!("me-verification-status")} }
                        }
                    }
                    p { {tid!("me-verification-body")} }
                }

                section { class: "card",
                    h2 { class: "section-title", {tid!("me-controls")} }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("privacy-block-gifs")} }
                            span { class: "row-sub", {tid!("privacy-block-gifs-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: snapshot.block_gifs,
                            onchange: move |e: FormEvent| state.write().block_gifs = e.checked(),
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("privacy-reduce-motion")} }
                            span { class: "row-sub", {tid!("privacy-reduce-motion-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: snapshot.reduce_motion,
                            onchange: move |e: FormEvent| state.write().reduce_motion = e.checked(),
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("privacy-compact")} }
                            span { class: "row-sub", {tid!("privacy-compact-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: snapshot.compact,
                            onchange: move |e: FormEvent| state.write().compact = e.checked(),
                        }
                    }
                }


                {crate::platform::update_card()}


            }

            // ---------- DANE ----------
            if show(6) {
                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("me-stats")} }
                        span { class: "tag", "{format_bytes(total_bytes)}" }
                    }
                    div { class: "stats-list",
                        for (contact, count, bytes) in stats.clone() {
                            div { key: "{contact.id}", class: "stats-row",
                                Avatar { name: contact.name.clone(), seed: contact.seed, size: "sm".to_string() }
                                div { class: "row-main",
                                    span { class: "row-name", "{contact.name}" }
                                    span { class: "row-sub",
                                        {tid!("me-stats-line", count: count as i64, size: format_bytes(bytes))}
                                    }
                                }
                            }
                        }
                    }
                    p { class: "hint", {tid!("me-stats-hint")} }
                }
                WalletCard {}
                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("transfer-title")} }
                    }
                    p { class: "muted", {tid!("transfer-hint")} }
                    div { class: "actions",
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            onclick: move |_| export_all.set(true),
                            {tid!("transfer-export-all")}
                        }
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            onclick: move |_| import_open.set(true),
                            {tid!("transfer-import")}
                        }
                    }
                }
                p { class: "hint center", {tid!("me-about")} }
            }

            if adding() {
                Modal {
                    title: tid!("identity-add-title"),
                    on_close: move |_| adding.set(false),
                    form { class: "form", onsubmit: add,
                        div { class: "field",
                            label { r#for: "identity-name", {tid!("me-name")} }
                            input {
                                id: "identity-name",
                                class: "input",
                                r#type: "text",
                                maxlength: "60",
                                autocomplete: "off",
                                placeholder: tid!("identity-name-ph"),
                                value: "{new_name}",
                                oninput: move |e| new_name.set(e.value()),
                            }
                        }
                        div { class: "form-actions",
                            button {
                                class: "btn btn-ghost",
                                r#type: "button",
                                onclick: move |_| adding.set(false),
                                {tid!("common-cancel")}
                            }
                            button {
                                class: "btn btn-primary",
                                r#type: "submit",
                                disabled: new_name().trim().is_empty(),
                                {tid!("identity-create")}
                            }
                        }
                    }
                }
            }

            if edit_open() {
                Modal {
                    title: tid!("identity-edit-title"),
                    on_close: move |_| edit_open.set(false),
                    form { class: "form", onsubmit: save_edit,
                        div { class: "field",
                            label { r#for: "edit-name", {tid!("me-name")} }
                            input {
                                id: "edit-name",
                                class: "input",
                                r#type: "text",
                                maxlength: "60",
                                autocomplete: "off",
                                value: "{edit_name}",
                                oninput: move |e| edit_name.set(e.value()),
                            }
                        }
                        div { class: "form-actions between",
                            button {
                                class: "btn btn-danger btn-sm",
                                r#type: "button",
                                onclick: move |_| {
                                    confirm_delete.set(Some(edit_id()));
                                    edit_open.set(false);
                                },
                                {tid!("me-identity-delete")}
                            }
                            button {
                                class: "btn btn-primary",
                                r#type: "submit",
                                disabled: edit_name().trim().is_empty(),
                                {tid!("common-save")}
                            }
                        }
                    }
                }
            }

            // ---------- BEZPIECZEŃSTWO ----------
            // ---------- DANE ----------
            if show(6) {
                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("me-stats")} }
                        span { class: "tag", "{format_bytes(total_bytes)}" }
                    }
                    div { class: "stats-list",
                        for (contact, count, bytes) in stats {
                            div { key: "{contact.id}", class: "stats-row",
                                Avatar { name: contact.name.clone(), seed: contact.seed, size: "sm".to_string() }
                                div { class: "row-main",
                                    span { class: "row-name", "{contact.name}" }
                                    span { class: "row-sub",
                                        {tid!("me-stats-line", count: count as i64, size: format_bytes(bytes))}
                                    }
                                }
                            }
                        }
                    }
                    p { class: "hint", {tid!("me-stats-hint")} }
                }
                WalletCard {}
                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("transfer-title")} }
                    }
                    p { class: "muted", {tid!("transfer-hint")} }
                    div { class: "actions",
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            onclick: move |_| export_all.set(true),
                            {tid!("transfer-export-all")}
                        }
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            onclick: move |_| import_open.set(true),
                            {tid!("transfer-import")}
                        }
                    }
                }
                p { class: "hint center", {tid!("me-about")} }
            }

            if adding() {
                Modal {
                    title: tid!("identity-add-title"),
                    on_close: move |_| adding.set(false),
                    form { class: "form", onsubmit: add,
                        div { class: "field",
                            label { r#for: "identity-name", {tid!("me-name")} }
                            input {
                                id: "identity-name",
                                class: "input",
                                r#type: "text",
                                maxlength: "60",
                                autocomplete: "off",
                                placeholder: tid!("identity-name-ph"),
                                value: "{new_name}",
                                oninput: move |e| new_name.set(e.value()),
                            }
                        }
                        div { class: "form-actions",
                            button {
                                class: "btn btn-ghost",
                                r#type: "button",
                                onclick: move |_| adding.set(false),
                                {tid!("common-cancel")}
                            }
                            button {
                                class: "btn btn-primary",
                                r#type: "submit",
                                disabled: new_name().trim().is_empty(),
                                {tid!("identity-create")}
                            }
                        }
                    }
                }
            }

            if edit_open() {
                Modal {
                    title: tid!("identity-edit-title"),
                    on_close: move |_| edit_open.set(false),
                    form { class: "form", onsubmit: save_edit,
                        div { class: "field",
                            label { r#for: "edit-name", {tid!("me-name")} }
                            input {
                                id: "edit-name",
                                class: "input",
                                r#type: "text",
                                maxlength: "60",
                                autocomplete: "off",
                                value: "{edit_name}",
                                oninput: move |e| edit_name.set(e.value()),
                            }
                        }
                        div { class: "form-actions between",
                            button {
                                class: "btn btn-danger btn-sm",
                                r#type: "button",
                                onclick: move |_| {
                                    confirm_delete.set(Some(edit_id()));
                                    edit_open.set(false);
                                },
                                {tid!("me-identity-delete")}
                            }
                            button {
                                class: "btn btn-primary",
                                r#type: "submit",
                                disabled: edit_name().trim().is_empty(),
                                {tid!("common-save")}
                            }
                        }
                    }
                }
            }

            // ---------- BEZPIECZEŃSTWO ----------
            if show(6) {
                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("app-lock")} }
                        InfoTip { text: tid!("app-lock-hint").to_string() }
                    }
                    if extensions.app_pin.is_some() {
                        p { class: "muted", {tid!("app-lock-on")} }
                        span { class: "eyebrow", {tid!("app-lock-timeout")} }
                        div { class: "chip-row",
                            for (secs, label) in [
                                (0u64, tid!("app-lock-off").to_string()),
                                (60, "1 min".to_string()),
                                (300, "5 min".to_string()),
                                (900, "15 min".to_string()),
                            ] {
                                button {
                                    key: "{secs}",
                                    class: if extensions.auto_lock_secs.unwrap_or(0) == secs { "filter-chip active" } else { "filter-chip" },
                                    r#type: "button",
                                    onclick: {
                                        let mut state = state;
                                        move |_| {
                                            let mut extensions = state.peek().extensions();
                                            extensions.auto_lock_secs = if secs == 0 { None } else { Some(secs) };
                                            state.write().set_extensions(&extensions);
                                        }
                                    },
                                    "{label}"
                                }
                            }
                        }
                        button {
                            class: "btn btn-ghost btn-sm",
                            r#type: "button",
                            onclick: {
                                let mut state = state;
                                let mut nav = nav;
                                move |_| {
                                    let snapshot = state();
                                    match crate::store::set_password(&snapshot, None) {
                                        Ok(()) => {
                                            let mut extensions = state.peek().extensions();
                                            extensions.app_pin = None;
                                            extensions.app_pin_len = None;
                                            extensions.auto_lock_secs = None;
                                            state.write().set_extensions(&extensions);
                                            nav.app_locked.set(false);
                                            nav.unlocked.set(true);
                                            pin_msg.set(None);
                                            let _ = document::eval("window.__lockTimeout = 0;");
                                        }
                                        Err(_) => pin_msg.set(Some((false, "db-failed"))),
                                    }
                                }
                            },
                            {tid!("app-pin-remove")}
                        }
                    } else {
                        div { class: "form",
                            p { class: "muted small", {tid!("db-security-hint")} }
                            if let Some((ok, key)) = pin_msg() {
                                div { class: if ok { "ok-note" } else { "error" }, {tid!(key)} }
                            }
                            button {
                                class: "btn btn-soft btn-sm",
                                r#type: "button",
                                onclick: move |_| { pin_msg.set(None); pin_setup_open.set(true); },
                                {tid!("app-pin-set")}
                            }
                        }
                    }
                }

                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("me-security")} }
                        span { class: "tag tag-ok", "E2EE" }
                    }
                    div { class: "sec-list",
                        div { class: "sec-row",
                            span { class: "sec-key", {tid!("me-security-e2ee")} }
                            span { class: "sec-val", "MLS · {tid!(\"me-security-mls\")}" }
                        }
                        div { class: "sec-row",
                            span { class: "sec-key", {tid!("me-security-ciphersuite")} }
                            code { class: "sec-val mono", "{ciphersuite}" }
                        }
                        div { class: "sec-row",
                            span { class: "sec-key", {tid!("me-security-transport")} }
                            span { class: "sec-val", "Nym mixnet (Sphinx)" }
                        }
                        div { class: "sec-row",
                            span { class: "sec-key", {tid!("me-security-groups")} }
                            span { class: "sec-val", "{ready_count} / {peer_count} · {group_count} MLS" }
                        }
                        div { class: "sec-row",
                            span { class: "sec-key", {tid!("me-security-local")} }
                            span { class: "sec-val", {tid!("me-security-local-value")} }
                        }
                    }
                    p { class: "hint", {tid!("me-security-note")} }
                }

                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("me-network")} }
                        NetPill {}
                    }
                    if address.is_empty() {
                        p { class: "muted", {tid!("me-address-none")} }
                    } else {
                        code { class: "address-value small", "{address}" }
                        div { class: "actions",
                            button {
                                class: "btn btn-ghost btn-sm",
                                r#type: "button",
                                onclick: {
                                    let value = invite.clone();
                                    move |_| copy_text(&value)
                                },
                                {tid!("contacts-copy-address")}
                            }
                        }
                    }
                }
                section { class: "card",
                    h2 { class: "section-title", {tid!("me-local-title")} }
                    p { class: "muted", {tid!("me-local-body")} }
                }
            }

            // ---------- FUNKCJONALNOŚĆ ----------
            if show(4) {
                section { class: "card",
                    h2 { class: "section-title", {tid!("functionality-title")} }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-enter-sends")} }
                            span { class: "row-sub", {tid!("a11y-enter-sends-hint")} }
                        }
                        input { r#type: "checkbox", class: "switch", checked: extensions.enter_sends.unwrap_or_else(crate::model::enter_sends_default),
                            onchange: { let mut state = state; move |e: FormEvent| { let mut ext = state.peek().extensions(); ext.enter_sends = Some(e.checked()); state.write().set_extensions(&ext); } }
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-read-aloud")} }
                            span { class: "row-sub", {tid!("a11y-read-aloud-hint")} }
                        }
                        input { r#type: "checkbox", class: "switch", checked: extensions.read_aloud.unwrap_or(false),
                            onchange: { let mut state = state; move |e: FormEvent| { let mut ext = state.peek().extensions(); ext.read_aloud = Some(e.checked()); state.write().set_extensions(&ext); } }
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("privacy-notifications")} }
                            span { class: "row-sub", {tid!("privacy-notifications-hint")} }
                        }
                        input { r#type: "checkbox", class: "switch", checked: extensions.notifications.unwrap_or(true),
                            onchange: { let mut state = state; move |e: FormEvent| { let mut ext = state.peek().extensions(); ext.notifications = Some(e.checked()); state.write().set_extensions(&ext); } }
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("privacy-reduce-motion")} }
                            span { class: "row-sub", {tid!("privacy-reduce-motion-hint")} }
                        }
                        input { r#type: "checkbox", class: "switch", checked: snapshot.reduce_motion,
                            onchange: move |e: FormEvent| state.write().reduce_motion = e.checked(),
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("privacy-block-gifs")} }
                            span { class: "row-sub", {tid!("privacy-block-gifs-hint")} }
                        }
                        input { r#type: "checkbox", class: "switch", checked: snapshot.block_gifs,
                            onchange: move |e: FormEvent| state.write().block_gifs = e.checked(),
                        }
                    }
                }

                section { class: "card",
                    h2 { class: "section-title", "⚙️ " {tid!("compression-title")} }
                    p { class: "muted small", {tid!("compression-sub")} }
                    label { class: "toggle-row",
                        div { class: "row-main", span { class: "row-name", {tid!("compression-global-off")} } span { class: "row-sub", {tid!("compression-global-off-hint")} } }
                        input { r#type: "checkbox", class: "switch", checked: extensions.compression_global_off.unwrap_or(false),
                            onchange: { let mut state = state; move |e: FormEvent| { let mut ext = state.peek().extensions(); ext.compression_global_off = Some(e.checked()); state.write().set_extensions(&ext); } }
                        }
                    }
                    div { style: "height:8px;" }
                    div { class: "row-name", "📸 " {tid!("compression-images")} }
                    label { class: "toggle-row",
                        div { class: "row-main", span { class: "row-name", {tid!("compression-images-enable")} } span { class: "row-sub", {tid!("compression-images-enable-hint")} } }
                        input { r#type: "checkbox", class: "switch", checked: extensions.image_compression_enabled.unwrap_or(true),
                            onchange: { let mut state = state; move |e: FormEvent| { let mut ext = state.peek().extensions(); ext.image_compression_enabled = Some(e.checked()); state.write().set_extensions(&ext); } }
                        }
                    }
                    div { class: "row", style: "flex-wrap:wrap; gap:8px; margin-top:8px;",
                        {
                            let current = extensions.image_compression_profile.clone().unwrap_or_else(|| "lossless_webp".to_string());
                            let options = [("lossless_webp", tid!("compression-profile-lossless").to_string(), "0% strat, ~30% mniej"),("webp80", tid!("compression-profile-webp80").to_string(), "94% mniej miejsca"),("avif", tid!("compression-profile-avif").to_string(), ">95% mniej, wolne")];
                            rsx! { for (value,label,hint) in options { button { class: if current == value { "filter-chip active" } else { "filter-chip" }, r#type:"button", title:"{hint}", onclick: { let mut state=state; let value=value.to_string(); move |_| { let mut ext=state.peek().extensions(); ext.image_compression_profile=Some(value.clone()); ext.image_compression_enabled=Some(true); state.write().set_extensions(&ext); } }, "{label}" } } }
                        }
                    }
                    div { style: "height:10px;" }
                    div { class: "row-name", "📹 " {tid!("compression-video")} " — " {tid!("compression-video-hint")} }
                    div { class: "row", style: "flex-wrap:wrap; gap:8px; margin-top:8px;",
                        {
                            let current = extensions.video_compression_profile.clone().unwrap_or_else(|| "balanced".to_string());
                            let options = [("quality", tid!("compression-video-quality").to_string(), "CRF 18"),("balanced", tid!("compression-video-balanced").to_string(), "CRF 28"),("savings", tid!("compression-video-savings").to_string(), "CRF 32")];
                            rsx! { for (value,label,hint) in options { button { class: if current == value { "filter-chip active" } else { "filter-chip" }, r#type:"button", title:"{hint}", onclick: { let mut state=state; let value=value.to_string(); move |_| { let mut ext=state.peek().extensions(); ext.video_compression_profile=Some(value.clone()); ext.video_compression_enabled=Some(true); state.write().set_extensions(&ext); } }, "{label}" } } }
                        }
                    }
                    div { style: "height:10px;" }
                    div { class: "row-name", "📄 " {tid!("compression-other")} " — " {tid!("compression-other-hint")} }
                    div { class: "row", style: "flex-wrap:wrap; gap:8px; margin-top:8px;",
                        {
                            let current = extensions.other_compression_profile.clone().unwrap_or_else(|| "zstd".to_string());
                            let options = [("zstd", tid!("compression-other-zstd").to_string(), "90-99%"),("off", tid!("compression-other-off").to_string(), "off")];
                            rsx! { for (value,label,hint) in options { button { class: if current == value { "filter-chip active" } else { "filter-chip" }, r#type:"button", title:"{hint}", onclick: { let mut state=state; let value=value.to_string(); move |_| { let mut ext=state.peek().extensions(); ext.other_compression_profile=Some(value.clone()); ext.other_compression_enabled=Some(value!="off"); state.write().set_extensions(&ext); } }, "{label}" } } }
                        }
                    }
                }
            }

            // ---------- O APLIKACJI ----------
            // ---------- DOSTĘPNOŚĆ ----------
            if show(3) {
                section { class: "card",
                    h2 { class: "section-title", {tid!("me-accessibility")} }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-enter-sends")} }
                            span { class: "row-sub", {tid!("a11y-enter-sends-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: extensions.enter_sends.unwrap_or_else(crate::model::enter_sends_default),
                            onchange: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let mut extensions = state.peek().extensions();
                                    extensions.enter_sends = Some(e.checked());
                                    state.write().set_extensions(&extensions);
                                }
                            },
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-read-aloud")} }
                            span { class: "row-sub", {tid!("a11y-read-aloud-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: extensions.read_aloud.unwrap_or(false),
                            onchange: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let mut extensions = state.peek().extensions();
                                    extensions.read_aloud = Some(e.checked());
                                    state.write().set_extensions(&extensions);
                                }
                            },
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-high-contrast")} }
                            span { class: "row-sub", {tid!("a11y-high-contrast-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: extensions.high_contrast.unwrap_or(false),
                            onchange: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let mut extensions = state.peek().extensions();
                                    extensions.high_contrast = Some(e.checked());
                                    state.write().set_extensions(&extensions);
                                }
                            },
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-secure-screen")} }
                            span { class: "row-sub", {tid!("a11y-secure-screen-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: extensions.secure_screen.unwrap_or(true),
                            onchange: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let mut extensions = state.peek().extensions();
                                    extensions.secure_screen = Some(e.checked());
                                    state.write().set_extensions(&extensions);
                                    crate::store::apply_secure_screen(e.checked());
                                }
                            },
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-notifications")} }
                            span { class: "row-sub", {tid!("a11y-notifications-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: extensions.notifications.unwrap_or(true),
                            onchange: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let mut extensions = state.peek().extensions();
                                    extensions.notifications = Some(e.checked());
                                    state.write().set_extensions(&extensions);
                                }
                            },
                        }
                    }
                    if is_android {
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            onclick: move |_| {
                                // Powiadomienie testowe przez natywny most (Kotlin).
                                spawn(async move {
                                    let _ = document::eval(
                                        "window.FearlessAndroid && window.FearlessAndroid.testNotify(\"FearlessChat\", \"Test\", \"test\");",
                                    )
                                    .await;
                                });
                            },
                            {tid!("notify-test")}
                        }
                    }
                    label { class: "toggle-row",
                        div { class: "row-main",
                            span { class: "row-name", {tid!("a11y-large-targets")} }
                            span { class: "row-sub", {tid!("a11y-large-targets-hint")} }
                        }
                        input {
                            r#type: "checkbox",
                            class: "switch",
                            checked: extensions.large_targets.unwrap_or(false),
                            onchange: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let mut extensions = state.peek().extensions();
                                    extensions.large_targets = Some(e.checked());
                                    state.write().set_extensions(&extensions);
                                }
                            },
                        }
                    }
                }
            }

            if show(8) {
                section { class: "card",
                    h2 { class: "section-title", {tid!("about-title")} }
                    p { class: "row-sub", {tid!("about-desc")} }
                    p { class: "row-sub", { format!("Wersja: {}", env!("CARGO_PKG_VERSION")) } }
                    p { class: "row-sub", { format!("Platforma: {}", crate::platform::name()) } }
                    div { class: "row", style: "gap:8px; margin-top:10px; flex-wrap:wrap;",
                        a { class: "btn btn-ghost btn-sm", href: "https://github.com/Secure-Your-Soul/FearlessChat", target: "_blank", "GitHub" }
                        a { class: "btn btn-ghost btn-sm", href: "https://github.com/Secure-Your-Soul/FearlessChat/issues", target: "_blank", "Zgłoś problem" }
                    }
                }

                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("feedback-title")} }
                    }
                    p { class: "muted", {tid!("feedback-hint")} }
                    button {
                        class: "btn btn-soft",
                        r#type: "button",
                        onclick: move |_| feedback_open.set(true),
                        {tid!("feedback-open")}
                    }
                }

                if feedback_open() {
                    Modal {
                        title: tid!("feedback-title"),
                        on_close: move |_| feedback_open.set(false),
                        div { class: "form",
                            div { class: "field",
                                span { class: "eyebrow", {tid!("feedback-type")} }
                                div { class: "chip-row",
                                    for (value, key) in [("bug", "feedback-type-bug"), ("feature", "feedback-type-feature"), ("other", "feedback-type-other")] {
                                        button {
                                            key: "{key}",
                                            class: if feedback_kind() == value { "filter-chip active" } else { "filter-chip" },
                                            r#type: "button",
                                            onclick: move |_| feedback_kind.set(value.to_string()),
                                            {tid!(key)}
                                        }
                                    }
                                }
                            }
                            div { class: "field",
                                label { r#for: "feedback-subject", {tid!("feedback-subject")} }
                                input {
                                    id: "feedback-subject",
                                    class: "input",
                                    r#type: "text",
                                    maxlength: "120",
                                    value: "{feedback_subject}",
                                    oninput: move |e| feedback_subject.set(e.value()),
                                }
                            }
                            div { class: "field",
                                label { r#for: "feedback-body", {tid!("feedback-body")} }
                                textarea {
                                    id: "feedback-body",
                                    class: "input textarea",
                                    rows: "5",
                                    value: "{feedback_body}",
                                    oninput: move |e| feedback_body.set(e.value()),
                                }
                            }
                            label { class: "toggle-row",
                                div { class: "row-main",
                                    span { class: "row-name", {tid!("feedback-diagnostics")} }
                                    span { class: "row-sub", {tid!("feedback-diagnostics-hint")} }
                                }
                                input {
                                    r#type: "checkbox",
                                    class: "switch",
                                    checked: feedback_diag(),
                                    onchange: move |e: FormEvent| feedback_diag.set(e.checked()),
                                }
                            }
                            div { class: "form-actions",
                                button {
                                    class: "btn btn-ghost",
                                    r#type: "button",
                                    onclick: move |_| feedback_open.set(false),
                                    {tid!("common-cancel")}
                                }
                                button {
                                    class: "btn btn-primary",
                                    r#type: "button",
                                    disabled: feedback_subject().trim().is_empty(),
                                    onclick: move |_| {
                                        let subject = feedback_subject().trim().to_string();
                                        if subject.is_empty() {
                                            return;
                                        }
                                        let label = match feedback_kind().as_str() {
                                            "bug" => "bug",
                                            "feature" => "enhancement",
                                            _ => "question",
                                        };
                                        let mut body = feedback_body();
                                        if feedback_diag() {
                                            body.push_str(&format!(
                                                "\n\n---\nVersion: {}\nPlatform: {}\nLanguage: {}",
                                                env!("CARGO_PKG_VERSION"),
                                                crate::platform::name(),
                                                state.peek().language.clone().unwrap_or_else(|| "system".to_string()),
                                            ));
                                        }
                                        let url = format!(
                                            "https://github.com/Secure-Your-Soul/FearlessChat/issues/new?title={}&body={}&labels={}",
                                            url_encode(&subject),
                                            url_encode(body.trim()),
                                            label,
                                        );
                                        crate::platform::open_external(&url);
                                        feedback_open.set(false);
                                    },
                                    {tid!("feedback-open-github")}
                                }
                            }
                        }
                    }
                }

                section { class: "card",
                    div { class: "section-head",
                        h2 { class: "section-title", {tid!("feedback-title")} }
                    }
                    p { class: "muted", {tid!("feedback-hint")} }
                    button {
                        class: "btn btn-soft",
                        r#type: "button",
                        onclick: move |_| feedback_open.set(true),
                        {tid!("feedback-open")}
                    }
                }

                if feedback_open() {
                    Modal {
                        title: tid!("feedback-title"),
                        on_close: move |_| feedback_open.set(false),
                        div { class: "form",
                            div { class: "field",
                                span { class: "eyebrow", {tid!("feedback-type")} }
                                div { class: "chip-row",
                                    for (value, key) in [("bug", "feedback-type-bug"), ("feature", "feedback-type-feature"), ("other", "feedback-type-other")] {
                                        button {
                                            key: "{key}",
                                            class: if feedback_kind() == value { "filter-chip active" } else { "filter-chip" },
                                            r#type: "button",
                                            onclick: move |_| feedback_kind.set(value.to_string()),
                                            {tid!(key)}
                                        }
                                    }
                                }
                            }
                            div { class: "field",
                                label { r#for: "feedback-subject", {tid!("feedback-subject")} }
                                input {
                                    id: "feedback-subject",
                                    class: "input",
                                    r#type: "text",
                                    maxlength: "120",
                                    value: "{feedback_subject}",
                                    oninput: move |e| feedback_subject.set(e.value()),
                                }
                            }
                            div { class: "field",
                                label { r#for: "feedback-body", {tid!("feedback-body")} }
                                textarea {
                                    id: "feedback-body",
                                    class: "input textarea",
                                    rows: "5",
                                    value: "{feedback_body}",
                                    oninput: move |e| feedback_body.set(e.value()),
                                }
                            }
                            label { class: "toggle-row",
                                div { class: "row-main",
                                    span { class: "row-name", {tid!("feedback-diagnostics")} }
                                    span { class: "row-sub", {tid!("feedback-diagnostics-hint")} }
                                }
                                input {
                                    r#type: "checkbox",
                                    class: "switch",
                                    checked: feedback_diag(),
                                    onchange: move |e: FormEvent| feedback_diag.set(e.checked()),
                                }
                            }
                            div { class: "form-actions",
                                button {
                                    class: "btn btn-ghost",
                                    r#type: "button",
                                    onclick: move |_| feedback_open.set(false),
                                    {tid!("common-cancel")}
                                }
                                button {
                                    class: "btn btn-primary",
                                    r#type: "button",
                                    disabled: feedback_subject().trim().is_empty(),
                                    onclick: move |_| {
                                        let subject = feedback_subject().trim().to_string();
                                        if subject.is_empty() {
                                            return;
                                        }
                                        let label = match feedback_kind().as_str() {
                                            "bug" => "bug",
                                            "feature" => "enhancement",
                                            _ => "question",
                                        };
                                        let mut body = feedback_body();
                                        if feedback_diag() {
                                            body.push_str(&format!(
                                                "\n\n---\nVersion: {}\nPlatform: {}\nLanguage: {}",
                                                env!("CARGO_PKG_VERSION"),
                                                crate::platform::name(),
                                                state.peek().language.clone().unwrap_or_else(|| "system".to_string()),
                                            ));
                                        }
                                        let url = format!(
                                            "https://github.com/Secure-Your-Soul/FearlessChat/issues/new?title={}&body={}&labels={}",
                                            url_encode(&subject),
                                            url_encode(body.trim()),
                                            label,
                                        );
                                        crate::platform::open_external(&url);
                                        feedback_open.set(false);
                                    },
                                    {tid!("feedback-open-github")}
                                }
                            }
                        }
                    }
                }
            }

            // ---------- POMOC ----------
            if show(7) {
                section { class: "card",
                    h2 { class: "section-title", {tid!("help-title")} }
                    p { class: "row-sub", "• Nie widzisz wiadomości? Sprawdź status sieci (Nym) i czy kontakt ma poprawny adres." }
                    p { class: "row-sub", "• Problemy z głosówką? Sprawdź uprawnienia mikrofonu i odtwórz wiadomość ponownie." }
                    p { class: "row-sub", {tid!("help-3")} }
                    p { class: "row-sub", {tid!("help-4")} }
                }
            }

            // ---------- DEVELOPER MODE ----------
            if show(9) {
                section { class: "card",
                    h2 { class: "section-title", {tid!("devmode-title")} }
                    p { class: "muted small", {tid!("devmode-sub")} }
                    {crate::devlog::settings_card()}
                }
            }

            if qr_open() {
                Modal {
                    title: "QR".to_string(),
                    on_close: move |_| { qr_open.set(false); qr_scan.set(false); },
                    div { class: "form", style: "align-items:center; gap:12px;",
                        div { class: "chip-row", style: "justify-content:center;",
                            button {
                                class: if !qr_scan() { "filter-chip active" } else { "filter-chip" },
                                r#type: "button",
                                onclick: move |_| qr_scan.set(false),
                                "Mój kod"
                            }
                            button {
                                class: if qr_scan() { "filter-chip active" } else { "filter-chip" },
                                r#type: "button",
                                onclick: move |_| {
                                    qr_scan.set(true);
                                    // Start camera QR scan (BarcodeDetector).
                                    spawn(async move {
                                        let mut eval = document::eval(r#"
                                            (async () => {
                                                try {
                                                    await new Promise(r=>setTimeout(r, 200));
                                                    const video = document.getElementById('qr-scan-video');
                                                    if (!video) return dioxus.send('');
                                                    const stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' } });
                                                    video.srcObject = stream;
                                                    await video.play();
                                                    if (!('BarcodeDetector' in window)) { dioxus.send('NO_DETECTOR'); return; }
                                                    const det = new BarcodeDetector({ formats: ['qr_code'] });
                                                    for (let i=0;i<600;i++) {
                                                        const codes = await det.detect(video).catch(()=>[]);
                                                        if (codes && codes.length) {
                                                            const v = codes[0].rawValue || '';
                                                            stream.getTracks().forEach(t=>t.stop());
                                                            return dioxus.send(v);
                                                        }
                                                        await new Promise(r=>setTimeout(r, 250));
                                                    }
                                                    stream.getTracks().forEach(t=>t.stop());
                                                    dioxus.send('');
                                                } catch(e) { dioxus.send('ERR'); }
                                            })();
                                        "#);
                                        if let Ok(val) = eval.recv::<String>().await {
                                            if !val.is_empty() && val != "NO_DETECTOR" && val != "ERR" {
                                                crate::clipboard::copy_text(&val);
                                                let _ = document::eval(&format!("alert('Zeskanowano: {}')", val.replace('"', "")));
                                            }
                                        }
                                    });
                                },
                                "Skanuj"
                            }
                        }

                        if qr_scan() {
                            div { style: "width:min(280px,80vw); aspect-ratio:1; background:#000; border-radius:16px; overflow:hidden;",
                                video { id: "qr-scan-video", style: "width:100%;height:100%;object-fit:cover;" }
                            }
                            p { class: "muted small", "Skieruj aparat na kod QR." }
                        } else {
                            QRCode { payload: invite.clone(), size_px: 240, hint: "Kliknij QR, aby skopiować".to_string() }
                            p { class: "muted small", "Udostępnij ten kod QR, aby ktoś dodał Cię do znajomych." }
                            div { class: "row", style: "gap:8px; flex-wrap:wrap; justify-content:center;",
                                button {
                                    class: "btn btn-soft btn-sm",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let _ = document::eval(r#"
                                            (() => { const svg = document.querySelector('.qr-box svg'); if(!svg) return;
                                              const s = new XMLSerializer().serializeToString(svg);
                                              const blob = new Blob([s], {type:'image/svg+xml'});
                                              const a = document.createElement('a');
                                              a.href = URL.createObjectURL(blob);
                                              a.download = 'fearlesschat-qr.svg';
                                              document.body.appendChild(a); a.click(); a.remove();
                                            })();
                                        "#);
                                    },
                                    "Zapisz QR"
                                }
                            }
                        }
                    }
                }
            }

            if verify_open() {
                Modal {
                    title: "Dowód tożsamości".to_string(),
                    on_close: move |_| verify_open.set(false),
                    div { class: "form",
                        p { class: "muted small", "To jest publiczna tożsamość tego profilu. Porównaj ją z kontaktem poza aplikacją." }
                        div { class: "field",
                            span { class: "eyebrow", "Nazwa" }
                            p { "{identity.name}" }
                        }
                        div { class: "field",
                            span { class: "eyebrow", "Publiczny klucz (MLS)" }
                            pre { class: "devlog", style: "white-space:pre-wrap; word-break:break-all;", {if identity.mls_key.is_empty() { "Brak".to_string() } else { identity.mls_key.iter().map(|b| format!("{b:02x}")).collect::<String>() } } }
                        }
                        div { class: "field",
                            span { class: "eyebrow", "ID profilu" }
                            pre { class: "devlog", style: "white-space:pre-wrap; word-break:break-all;", "{identity.id}" }
                        }
                    }
                }
            }

            if pin_setup_open() {
                PinSetupModal {
                    on_close: move |_| pin_setup_open.set(false),
                    on_saved: move |_| { pin_setup_open.set(false); pin_msg.set(Some((true, "common-saved"))); },
                }
            }

            if export_all() {
                ExportModal {
                    contact_id: None,
                    contact_name: String::new(),
                    on_close: move |_| export_all.set(false),
                }
            }

            if import_open() {
                ImportModal { on_close: move |_| import_open.set(false) }
            }

            if let Some(identity_id) = confirm_delete() {
                {
                    let name = state
                        .read()
                        .identities
                        .iter()
                        .find(|i| i.id == identity_id)
                        .map(|i| i.name.clone())
                        .unwrap_or_default();
                    rsx! {
                        Modal {
                            title: tid!("me-identity-delete"),
                            on_close: move |_| confirm_delete.set(None),
                            p { class: "modal-text",
                                {tid!("me-identity-delete-confirm", name: name)}
                            }
                            div { class: "form-actions",
                                button {
                                    class: "btn btn-ghost",
                                    r#type: "button",
                                    onclick: move |_| confirm_delete.set(None),
                                    {tid!("common-cancel")}
                                }
                                button {
                                    class: "btn btn-danger",
                                    r#type: "button",
                                    onclick: move |_| {
                                        state.write().remove_identity(&identity_id);
                                        confirm_delete.set(None);
                                    },
                                    {tid!("common-delete")}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
/// Ustawianie PIN-u jak w Matrixie: najpierw wpisz, potem powtórz (ta sama klawiatura).
#[component]
fn PinSetupModal(on_close: EventHandler<()>, on_saved: EventHandler<()>) -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut step = use_signal(|| 1u8); // 1 = enter, 2 = repeat
    let mut first = use_signal(String::new);
    let mut pin = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);

    let mut press = move |digit: &str| {
        if pin().chars().count() >= 8 { return; }
        pin.write().push_str(digit);
        error.set(None);
        let entered = pin();
        if entered.chars().count() >= 4 {
            // Czekamy na pełną długość? Użytkownik potwierdza przyciskiem OK,
            // ale też akceptujemy 4-8; dla wygody: auto-przejście dopiero po OK.
        }
    };

    let submit = move |_| {
        let entered = pin();
        if entered.len() < 4 || !entered.chars().all(|c| c.is_ascii_digit()) {
            error.set(Some(tid!("app-pin-too-short").to_string()));
            return;
        }
        if step() == 1 {
            first.set(entered);
            pin.set(String::new());
            step.set(2);
            error.set(None);
        } else {
            if entered != first() {
                error.set(Some(tid!("app-pin-mismatch").to_string()));
                pin.set(String::new());
                step.set(1);
                first.set(String::new());
                return;
            }
            let mut snapshot = state();
            crate::media::inline_all(&mut snapshot);
            let mut extensions = snapshot.extensions();
            extensions.app_pin = Some(crate::store::hash_pin(&entered));
            extensions.app_pin_len = Some(entered.len());
            extensions.auto_lock_secs = extensions.auto_lock_secs.or(Some(300));
            snapshot.set_extensions(&extensions);
            match crate::store::set_password(&snapshot, Some(&entered)) {
                Ok(()) => {
                    let _ = crate::store::save(&snapshot, crate::store::next_save_seq());
                    state.set(snapshot);
                    on_saved.call(());
                }
                Err(_) => error.set(Some(tid!("db-failed").to_string())),
            }
        }
    };

    let title = if step() == 1 { tid!("app-pin-set") } else { tid!("app-pin-confirm") };
    rsx! {
        Modal { title: "{title}", on_close: move |_| on_close.call(()),
            div { class: "pin-setup",
                p { class: "muted small",
                    if step() == 1 { {tid!("lock-sub")} } else { {tid!("app-pin-confirm")} }
                }
                div { class: "pin-dots", aria_label: "PIN",
                    for index in 0..pin().chars().count().max(4) {
                        span { key: "{index}", class: if index < pin().chars().count() { "pin-dot filled" } else { "pin-dot" } }
                    }
                }
                if let Some(err) = error() {
                    p { class: "error", "{err}" }
                }
                div { class: "pin-pad",
                    for digit in ["1","2","3","4","5","6","7","8","9"] {
                        button { key: "{digit}", class: "pin-key", r#type: "button", onclick: move |_| press(digit), "{digit}" }
                    }
                    button { class: "pin-key ghost", r#type: "button", aria_label: "Backspace", onclick: move |_| { pin.write().pop(); error.set(None); }, "⌫" }
                    button { class: "pin-key", r#type: "button", onclick: move |_| press("0"), "0" }
                    button { class: "pin-key primary", r#type: "button", aria_label: "OK", onclick: submit, "OK" }
                }
            }
        }
    }
}
