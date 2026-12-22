use crate::model::State;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Numer karty z zapisu: grupowanie po 4 i maskowanie (ostatnie 4 widoczne).
fn masked_number(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    let last4: String = digits.chars().skip(digits.len().saturating_sub(4)).collect();
    format!("•••• •••• •••• {last4}")
}

/// Karta portfela w zakładce „Ja”: własne karty użytkownika (lokalnie)
/// plus informacja o płatnościach. Świadomie nie pokazujemy salda ani
/// przycisków „wyślij”, dopóki nie ma działającej integracji i decyzji prawnej.
#[component]
pub fn WalletCard() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut adding = use_signal(|| false);
    let mut saved = use_signal(|| false);
    let mut label = use_signal(String::new);
    let mut number = use_signal(String::new);
    let mut expiry = use_signal(String::new);
    let cards = state().wallet_cards.clone();

    let save = move |evt: FormEvent| {
        evt.prevent_default();
        let digits: String = number().chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() < 12 {
            return;
        }
        let raw_label = label().trim().to_string();
        let card_label = if raw_label.is_empty() {
            tid!("wallet-card-default").to_string()
        } else {
            raw_label
        };
        let payload = STANDARD.encode(format!("{}|{}", digits, expiry().trim()));
        state.write().wallet_cards.push(crate::model::WalletCard {
            label: card_label,
            data_base64: payload,
        });
        label.set(String::new());
        number.set(String::new());
        expiry.set(String::new());
        adding.set(false);
        saved.set(true);
    };

    rsx! {
        section { class: "card",
            div { class: "section-head",
                h2 { class: "section-title", {tid!("wallet-row")} }
                button {
                    class: "btn btn-soft btn-sm",
                    r#type: "button",
                    onclick: move |_| adding.set(!adding()),
                    "+ " {tid!("wallet-add-card")}
                }
            }

            if cards.is_empty() {
                p { class: "hint", {tid!("wallet-cards-empty")} }
            } else {
                div { class: "list",
                    for (index, card) in cards.iter().enumerate() {
                        {
                            let decoded = STANDARD
                                .decode(&card.data_base64)
                                .ok()
                                .and_then(|bytes| String::from_utf8(bytes).ok())
                                .unwrap_or_default();
                            let (num, exp) = decoded.split_once('|').unwrap_or((decoded.as_str(), ""));
                            rsx! {
                                div { key: "{index}", class: "row",
                                    span { class: "file-glyph", "💳" }
                                    div { class: "row-main",
                                        span { class: "row-name", "{card.label}" }
                                        span { class: "row-sub", "{masked_number(num)} · {exp}" }
                                    }
                                    button {
                                        class: "icon-btn danger",
                                        r#type: "button",
                                        aria_label: tid!("common-delete"),
                                        title: tid!("common-delete"),
                                        onclick: move |_| {
                                            state.write().wallet_cards.remove(index);
                                        },
                                        "✕"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if saved() {
                div { class: "ok-note toast",
                    span { {tid!("common-saved")} }
                    button {
                        class: "toast-close",
                        r#type: "button",
                        onclick: move |_| saved.set(false),
                        "✕"
                    }
                }
            }

            if adding() {
                form { class: "form", onsubmit: save,
                    div { class: "field",
                        label { r#for: "card-label", {tid!("wallet-card-label")} }
                        input {
                            id: "card-label",
                            class: "input",
                            r#type: "text",
                            maxlength: "30",
                            autocomplete: "off",
                            value: "{label}",
                            oninput: move |e| label.set(e.value()),
                        }
                    }
                    div { class: "field",
                        label { r#for: "card-number", {tid!("wallet-card-number")} }
                        input {
                            id: "card-number",
                            class: "input",
                            r#type: "text",
                            inputmode: "numeric",
                            maxlength: "19",
                            autocomplete: "off",
                            placeholder: "4242 4242 4242 4242",
                            value: "{number}",
                            oninput: move |e| number.set(e.value()),
                        }
                    }
                    div { class: "field",
                        label { r#for: "card-expiry", {tid!("wallet-card-expiry")} }
                        input {
                            id: "card-expiry",
                            class: "input",
                            r#type: "text",
                            maxlength: "5",
                            placeholder: "12/29",
                            value: "{expiry}",
                            oninput: move |e| expiry.set(e.value()),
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
                            disabled: number().chars().filter(|c| c.is_ascii_digit()).count() < 12,
                            {tid!("wallet-card-save")}
                        }
                    }
                }
            }

            p { class: "muted", {tid!("wallet-lightning-body")} }
            div { class: "tags",
                span { class: "tag", "Lightning • NWC (NIP-47) / LNURL" }
                span { class: "tag", "KYC / AML" }
            }
            p { class: "hint", {tid!("wallet-legal-body")} }
        }
    }
}