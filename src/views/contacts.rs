use crate::clipboard::copy_text;
use crate::components::{Avatar, Modal, NetPill, QRCode, VerifiedBadge};
use crate::model::{Contact, State, short_address};
use crate::nav::{Tab, use_navigation};
use crate::state::NET_ADDRESS;
use crate::views::AddContactModal;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Kontakty aktywnej tożsamości + własny adres Nym i kod QR do zaproszenia.
#[component]
pub fn Contacts() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut adding = use_signal(|| false);
    let mut deleting = use_signal(|| Option::<String>::None);

    let snapshot = state();
    let identity = snapshot.active_identity().cloned();
    let contacts: Vec<Contact> = identity
        .as_ref()
        .map(|i| snapshot.contacts_for(&i.id).into_iter().cloned().collect())
        .unwrap_or_default();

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

    let delete_name = deleting()
        .and_then(|id| snapshot.contact(&id).map(|c| c.name.clone()))
        .unwrap_or_default();

    rsx! {
        div { class: "page",
            header { class: "page-head",
                div {
                    h1 { class: "page-title", {tid!("contacts-title")} }
                    p { class: "page-sub", {tid!("onboarding-badge")} }
                }
                div { class: "page-actions", NetPill {} }
            }

            section { class: "card address-card",
                div { class: "address-info",
                    span { class: "eyebrow", {tid!("contacts-your-address")} }
                    if address.is_empty() {
                        p { class: "muted", {tid!("contacts-address-loading")} }
                    } else {
                        code { class: "address-value", "{address}" }
                        p { class: "hint", {tid!("contacts-your-address-hint")} }
                        div { class: "actions",
                            button {
                                class: "btn btn-primary",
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
                if !invite.is_empty() {
                    div { class: "address-qr",
                        QRCode { payload: invite.clone() }
                    }
                }
            }

            div { class: "section-head",
                h2 { class: "section-title", {tid!("contacts-list-title")} }
                button {
                    class: "btn btn-soft",
                    r#type: "button",
                    onclick: move |_| adding.set(true),
                    "+ " {tid!("contacts-add")}
                }
            }

            if contacts.is_empty() {
                div { class: "empty",
                    div { class: "empty-glyph", "✦" }
                    p { {tid!("contacts-empty")} }
                    button {
                        class: "btn btn-primary",
                        r#type: "button",
                        onclick: move |_| adding.set(true),
                        {tid!("contacts-add")}
                    }
                }
            } else {
                div { class: "list",
                    for contact in contacts {
                        {
                            let cid_open = contact.id.clone();
                            let cid_delete = contact.id.clone();
                            let note = contact.note.clone();
                            let addr = short_address(&contact.address);
                            rsx! {
                                div { key: "{contact.id}", class: "row contact-row",
                                    Avatar { name: contact.name.clone(), seed: contact.seed, size: "md".to_string() }
                                    div { class: "row-main",
                                        div { class: "row-top",
                                            span { class: "row-name", "{contact.name}" }
                                            VerifiedBadge { verified: contact.verified }
                                            if crate::crypto::is_ready(&contact) {
                                                span { class: "tag tag-e2ee", title: "Szyfrowane end-to-end (MLS)", "E2EE" }
                                            }
                                        }
                                        div { class: "row-sub", "{addr}" }
                                        if !note.is_empty() {
                                            div { class: "row-note", "{note}" }
                                        }
                                    }
                                    div { class: "row-actions",
                                        button {
                                            class: "btn btn-soft btn-sm",
                                            r#type: "button",
                                            onclick: move |_| {
                                                state.write().mark_read(&cid_open);
                                                nav.open_chat(cid_open.clone());
                                            },
                                            {tid!("nav-chats")}
                                        }
                                        button {
                                            class: "icon-btn danger",
                                            r#type: "button",
                                            aria_label: tid!("contacts-delete"),
                                            title: tid!("contacts-delete"),
                                            onclick: move |_| deleting.set(Some(cid_delete.clone())),
                                            svg {
                                                view_box: "0 0 24 24",
                                                width: "20",
                                                height: "20",
                                                fill: "none",
                                                stroke: "currentColor",
                                                stroke_width: "2",
                                                stroke_linecap: "round",
                                                path { d: "M4 7h16M9 7V4h6v3m-8 0 1 13h8l1-13M10 11v6M14 11v6" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if adding() {
                AddContactModal {
                    on_close: move |_| adding.set(false),
                    on_created: move |contact_id: String| {
                        adding.set(false);
                        crate::messaging::ensure_handshake(state, &contact_id);
                        nav.go(Tab::Chats);
                        nav.open_chat(contact_id);
                    },
                }
            }

            if let Some(contact_id) = deleting() {
                Modal {
                    title: tid!("contacts-delete"),
                    on_close: move |_| deleting.set(None),
                    p { class: "modal-text",
                        {tid!("contacts-delete-confirm", name: delete_name.clone())}
                    }
                    div { class: "form-actions",
                        button {
                            class: "btn btn-ghost",
                            r#type: "button",
                            onclick: move |_| deleting.set(None),
                            {tid!("common-cancel")}
                        }
                        button {
                            class: "btn btn-danger",
                            r#type: "button",
                            onclick: move |_| {
                                state.write().remove_contact(&contact_id);
                                deleting.set(None);
                            },
                            {tid!("contacts-delete")}
                        }
                    }
                }
            }
        }
    }
}
