use crate::components::{Avatar, Modal};
use crate::model::State;
use crate::nav::use_navigation;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Zakładka Społeczności: serwery (jak w Discordzie) z kanałami.
///
/// Model uprawnień jest prosty i uczciwy:
/// - właściciel serwera tworzy kanały i usuwa serwer,
/// - kanał „ogłoszenia” (channel) publikuje tylko właściciel kanału,
/// - kanał „tekstowy” (grupa) - piszą wszyscy członkowie.
/// Każdy kanał to zwykła grupa/kanał MLS, więc ma własne szyfrowanie.
#[component]
pub fn Communities() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut selected = use_signal(|| Option::<String>::None);
    let mut creating = use_signal(|| false);
    let mut new_name = use_signal(String::new);
    let mut deleting = use_signal(|| Option::<String>::None);
    let mut channel_creating = use_signal(|| false);
    let mut channel_name = use_signal(String::new);
    let mut channel_announce = use_signal(|| false);

    let snapshot = state();
    let identity = snapshot.active_identity().cloned();
    let identity_id = identity.as_ref().map(|i| i.id.clone()).unwrap_or_default();
    let servers: Vec<crate::model::CommunityServer> = snapshot
        .servers
        .iter()
        .filter(|s| s.identity_id == identity_id)
        .cloned()
        .collect();

    let Some(active) = selected()
        .and_then(|id| servers.iter().find(|s| s.id == id).cloned())
    else {
        // ---------- LISTA SERWERÓW ----------
        return rsx! {
            div { class: "page",
                header { class: "page-head",
                    div {
                        h1 { class: "page-title", {tid!("communities-title")} }
                        p { class: "page-sub", {tid!("communities-lead")} }
                    }
                    button {
                        class: "btn btn-soft btn-sm",
                        r#type: "button",
                        onclick: move |_| creating.set(true),
                        "+ " {tid!("server-new")}
                    }
                }

                if servers.is_empty() {
                    div { class: "empty",
                        div { class: "empty-glyph", "◉" }
                        h2 { {tid!("communities-title")} }
                        p { {tid!("server-empty")} }
                        button {
                            class: "btn btn-primary",
                            r#type: "button",
                            onclick: move |_| creating.set(true),
                            {tid!("server-new")}
                        }
                    }
                } else {
                    div { class: "service-grid",
                        for server in servers {
                            article { key: "{server.id}", class: "service-card",
                                span { class: "service-glyph", "◉" }
                                div { class: "service-body",
                                    h2 { "{server.name}" }
                                    p { {tid!("server-channels-count", count: server.channels.len() as i64)} }
                                    div { class: "service-actions",
                                        span { class: "tag", {tid!("server-owner-tag")} }
                                        button {
                                            class: "btn btn-soft btn-sm",
                                            r#type: "button",
                                            onclick: {
                                                let id = server.id.clone();
                                                move |_| selected.set(Some(id.clone()))
                                            },
                                            {tid!("server-open")}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                p { class: "hint center", {tid!("server-permissions-hint")} }
            }

            if creating() {
                Modal {
                    title: tid!("server-new"),
                    on_close: move |_| creating.set(false),
                    form {
                        class: "form",
                        onsubmit: move |evt: FormEvent| {
                            evt.prevent_default();
                            let name = new_name().trim().to_string();
                            if name.is_empty() {
                                return;
                            }
                            let id = state.write().create_server(&identity_id, &name);
                            new_name.set(String::new());
                            creating.set(false);
                            selected.set(Some(id));
                        },
                        div { class: "field",
                            label { r#for: "server-name", {tid!("groups-name")} }
                            input {
                                id: "server-name",
                                class: "input",
                                r#type: "text",
                                maxlength: "60",
                                autocomplete: "off",
                                value: "{new_name}",
                                oninput: move |e| new_name.set(e.value()),
                            }
                        }
                        div { class: "form-actions",
                            button {
                                class: "btn btn-ghost",
                                r#type: "button",
                                onclick: move |_| creating.set(false),
                                {tid!("common-cancel")}
                            }
                            button {
                                class: "btn btn-primary",
                                r#type: "submit",
                                disabled: new_name().trim().is_empty(),
                                {tid!("server-create")}
                            }
                        }
                    }
                }
            }
        };
    };

    // ---------- WIDOK SERWERA ----------
    let identity_id = identity.map(|i| i.id).unwrap_or_default();
    // Jedna migawka stanu na cały render - nie klonuj całego State w pętli.
    let channel_rows: Vec<(String, String, bool, u64)> = active
        .channels
        .iter()
        .filter_map(|cid| {
            snapshot.contact(cid).map(|c| {
                (
                    c.id.clone(),
                    c.name.clone(),
                    c.is_channel(),
                    c.seed,
                )
            })
        })
        .collect();

    rsx! {
        div { class: "page",
            header { class: "page-head",
                div { class: "service-head",
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: tid!("common-back"),
                        onclick: move |_| selected.set(None),
                        "‹"
                    }
                    div {
                        h1 { class: "page-title", "{active.name}" }
                        p { class: "page-sub", {tid!("server-channels")} }
                    }
                }
                div { class: "actions",
                    button {
                        class: "btn btn-soft btn-sm",
                        r#type: "button",
                        onclick: move |_| channel_creating.set(true),
                        "+ " {tid!("server-new-channel")}
                    }
                    button {
                        class: "btn btn-danger btn-sm",
                        r#type: "button",
                        onclick: {
                            let id = active.id.clone();
                            move |_| deleting.set(Some(id.clone()))
                        },
                        {tid!("common-delete")}
                    }
                }
            }

            if channel_rows.is_empty() {
                div { class: "empty",
                    div { class: "empty-glyph", "#" }
                    p { {tid!("server-no-channels")} }
                }
            } else {
                div { class: "list",
                    for (id, name, announce, seed) in channel_rows {
                        div { key: "{id}", class: "row chat-row",
                            role: "button",
                            tabindex: "0",
                            onclick: {
                                let id = id.clone();
                                move |_| nav.open_chat(id.clone())
                            },
                            Avatar { name: name.clone(), seed, size: "sm".to_string() }
                            div { class: "row-main",
                                div { class: "row-top",
                                    span { class: "row-name", "# {name}" }
                                    if announce {
                                        span { class: "tag tag-ok", {tid!("server-kind-announce")} }
                                    } else {
                                        span { class: "tag", {tid!("server-kind-text")} }
                                    }
                                }
                                div { class: "row-sub",
                                    if announce { {tid!("server-channel-readonly-hint")} } else { {tid!("server-channel-text-hint")} }
                                }
                            }
                        }
                    }
                }
            }

            p { class: "hint center", {tid!("server-permissions-hint")} }
        }

        if channel_creating() {
            Modal {
                title: tid!("server-new-channel"),
                on_close: move |_| channel_creating.set(false),
                form {
                    class: "form",
                    onsubmit: {
                        let server_id = active.id.clone();
                        move |evt: FormEvent| {
                            evt.prevent_default();
                            let name = channel_name().trim().to_string();
                            if name.is_empty() || identity_id.is_empty() {
                                return;
                            }
                            let announce = channel_announce();
                            let channel_id = state.write().create_group_contact(
                                &identity_id,
                                &name,
                                Vec::new(),
                                Vec::new(),
                                announce,
                            );
                            state.write().add_server_channel(&server_id, &channel_id);
                            channel_name.set(String::new());
                            channel_creating.set(false);
                        }
                    },
                    div { class: "field",
                        label { r#for: "channel-name", {tid!("groups-name")} }
                        input {
                            id: "channel-name",
                            class: "input",
                            r#type: "text",
                            maxlength: "60",
                            autocomplete: "off",
                            value: "{channel_name}",
                            oninput: move |e| channel_name.set(e.value()),
                        }
                    }
                    div { class: "field",
                        span { class: "eyebrow", {tid!("server-channel-kind")} }
                        div { class: "chat-filters",
                            button {
                                class: if !channel_announce() { "filter-chip active" } else { "filter-chip" },
                                r#type: "button",
                                onclick: move |_| channel_announce.set(false),
                                {tid!("server-kind-text")}
                            }
                            button {
                                class: if channel_announce() { "filter-chip active" } else { "filter-chip" },
                                r#type: "button",
                                onclick: move |_| channel_announce.set(true),
                                {tid!("server-kind-announce")}
                            }
                        }
                    }
                    div { class: "form-actions",
                        button {
                            class: "btn btn-ghost",
                            r#type: "button",
                            onclick: move |_| channel_creating.set(false),
                            {tid!("common-cancel")}
                        }
                        button {
                            class: "btn btn-primary",
                            r#type: "submit",
                            disabled: channel_name().trim().is_empty(),
                            {tid!("groups-create")}
                        }
                    }
                }
            }
        }

        if let Some(server_id) = deleting() {
            {
                let name = servers
                    .iter()
                    .find(|s| s.id == server_id)
                    .map(|s| s.name.clone())
                    .unwrap_or_default();
                rsx! {
                    Modal {
                        title: tid!("common-delete"),
                        on_close: move |_| deleting.set(None),
                        p { class: "modal-text", {tid!("server-delete-confirm", name: name)} }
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
                                    state.write().remove_server(&server_id);
                                    deleting.set(None);
                                    selected.set(None);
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