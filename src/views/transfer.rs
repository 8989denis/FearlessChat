use crate::components::{Avatar, Modal};
use crate::model::State;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Pobiera bajty jako plik przez przeglądarkę.
fn download_bytes(name: &str, bytes: &[u8]) {
    let b64 = STANDARD.encode(bytes);
    let js = format!(
        r#"
        (() => {{
            const bin = atob("{b64}");
            const arr = new Uint8Array(bin.length);
            for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
            const blob = new Blob([arr], {{ type: "application/octet-stream" }});
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = {name:?};
            document.body.appendChild(a);
            a.click();
            setTimeout(() => URL.revokeObjectURL(url), 0);
            a.remove();
        }})();
        "#
    );
    let _ = document::eval(&js);
}

/// Zawartość eksportu: wszystkie rozmowy albo tylko wybrana.
fn export_subset(state: &State, contact_id: Option<&str>) -> State {
    match contact_id {
        None => state.clone(),
        Some(cid) => State {
            identities: state.identities.clone(),
            active_identity: state.active_identity.clone(),
            contacts: state.contacts.iter().filter(|c| c.id == cid).cloned().collect(),
            messages: state.messages.iter().filter(|m| m.contact_id == cid).cloned().collect(),
            story_messages: state
                .story_messages
                .iter()
                .filter(|s| s.contact_id == cid)
                .cloned()
                .collect(),
            ..State::default()
        },
    }
}

/// Eksport rozmów do pliku binarnego (opcjonalnie z hasłem).
#[component]
pub fn ExportModal(
    /// `None` = wszystkie rozmowy, `Some` = jedna rozmowa.
    contact_id: Option<String>,
    contact_name: String,
    on_close: EventHandler<()>,
) -> Element {
    let state = use_context::<Signal<State>>();
    let mut password = use_signal(String::new);
    let mut done = use_signal(|| false);

    let file_name = if contact_id.is_some() {
        format!("{}.db", if contact_name.is_empty() { "chat".to_string() } else { contact_name.replace(' ', "-") })
    } else {
        format!("{}-all.db", crate::APP_NAME)
    };

    let export_scope = contact_id.clone();
    let export = move |_| {
        let snapshot = state();
        let subset = export_subset(&snapshot, export_scope.as_deref());
        let pw = password();
        let pw = if pw.trim().is_empty() { None } else { Some(pw) };
        if let Some(bytes) = crate::store::encode_export(&subset, pw.as_deref()) {
            download_bytes(&file_name, &bytes);
            done.set(true);
        }
    };

    rsx! {
        Modal {
            title: tid!("transfer-export"),
            on_close: move |_| on_close.call(()),
            div { class: "form",
                div { class: "field",
                    span { class: "eyebrow",
                        if contact_id.is_some() { {tid!("transfer-scope-chat")} } else { {tid!("transfer-scope-all")} }
                    }
                    if contact_id.is_some() {
                        p { class: "muted", "{contact_name}" }
                    }
                }
                div { class: "field",
                    label { r#for: "export-password", {tid!("transfer-password")} }
                    input {
                        id: "export-password",
                        class: "input",
                        r#type: "password",
                        autocomplete: "new-password",
                        value: "{password}",
                        oninput: move |e| password.set(e.value()),
                    }
                    p { class: "hint", {tid!("transfer-password-hint")} }
                }
                if done() {
                    p { class: "ok-note", {tid!("transfer-export-done")} }
                }
                div { class: "form-actions",
                    button {
                        class: "btn btn-ghost",
                        r#type: "button",
                        onclick: move |_| on_close.call(()),
                        {tid!("common-close")}
                    }
                    button {
                        class: "btn btn-primary",
                        r#type: "button",
                        onclick: export,
                        {tid!("transfer-download")}
                    }
                }
            }
        }
    }
}

/// Import: odczyt binarnego pliku, wybór rozmów i scalenie z bieżącą bazą.
#[component]
pub fn ImportModal(on_close: EventHandler<()>) -> Element {
    let mut state = use_context::<Signal<State>>();
    let file_bytes = use_signal(Vec::<u8>::new);
    let file_name = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut decoded = use_signal(|| Option::<State>::None);
    let mut selected = use_signal(Vec::<String>::new);
    let mut error = use_signal(String::new);
    let mut imported_count = use_signal(|| Option::<usize>::None);

    // Czytamy przez referencję - `decoded()` klonowałby całą zaimportowaną bazę
    // (z mediami) przy każdym renderze.
    let chats: Vec<(String, String, usize)> = match &*decoded.read() {
        Some(db) => db
            .contacts
            .iter()
            .filter(|c| !c.is_self)
            .map(|c| {
                (
                    c.id.clone(),
                    c.name.clone(),
                    db.messages.iter().filter(|m| m.contact_id == c.id).count(),
                )
            })
            .collect(),
        None => Vec::new(),
    };

    let read_file = move |evt: FormEvent| {
        let files = evt.files();
        spawn(async move {
            let mut bytes_signal = file_bytes;
            let mut name_signal = file_name;
            let mut decoded = decoded;
            let mut selected = selected;
            let mut imported_count = imported_count;
            for file in files {
                name_signal.set(file.name());
                if let Ok(bytes) = file.read_bytes().await {
                    bytes_signal.set(bytes.to_vec());
                    decoded.set(None);
                    selected.set(Vec::new());
                    imported_count.set(None);
                }
            }
        });
    };

    let decode = move |_| {
        let bytes = file_bytes();
        if bytes.is_empty() {
            error.set(tid!("transfer-no-file").to_string());
            return;
        }
        let pw = password();
        let pw = if pw.trim().is_empty() { None } else { Some(pw) };
        match crate::store::decode_export(&bytes, pw.as_deref()) {
            Some(db) => {
                let ids: Vec<String> = db
                    .contacts
                    .iter()
                    .filter(|c| !c.is_self)
                    .map(|c| c.id.clone())
                    .collect();
                selected.set(ids);
                decoded.set(Some(db));
                error.set(String::new());
            }
            None => error.set(tid!("transfer-bad-password").to_string()),
        }
    };

    let do_import = move |_| {
        let Some(db) = decoded() else {
            return;
        };
        let Some(identity_id) = state().active_identity_id().cloned() else {
            return;
        };
        let count = selected().len();
        state.write().merge_import(db, &selected(), &identity_id);
        imported_count.set(Some(count));
        decoded.set(None);
        selected.set(Vec::new());
    };

    rsx! {
        Modal {
            title: tid!("transfer-import-title"),
            on_close: move |_| on_close.call(()),
            div { class: "form",
                div { class: "field",
                    label { r#for: "import-file", {tid!("transfer-file")} }
                    input {
                        id: "import-file",
                        class: "input",
                        r#type: "file",
                        accept: ".db,application/octet-stream",
                        onchange: read_file,
                    }
                    if !file_name().is_empty() {
                        p { class: "hint", "{file_name} · {file_bytes.read().len()} B" }
                    }
                }
                div { class: "field",
                    label { r#for: "import-password", {tid!("transfer-password")} }
                    input {
                        id: "import-password",
                        class: "input",
                        r#type: "password",
                        autocomplete: "off",
                        value: "{password}",
                        oninput: move |e| password.set(e.value()),
                    }
                }
                if !error().is_empty() {
                    div { class: "error", "{error}" }
                }
                if let Some(count) = imported_count() {
                    p { class: "ok-note", {tid!("transfer-done", count: count as i64)} }
                }
                div { class: "actions",
                    button {
                        class: "btn btn-soft btn-sm",
                        r#type: "button",
                        onclick: decode,
                        {tid!("transfer-decode")}
                    }
                }
                if decoded.read().is_some() {
                    div { class: "field",
                        span { class: "eyebrow", {tid!("transfer-pick-chats")} }
                        div { class: "member-list",
                            for (id, name, count) in chats {
                                {
                                    let cid = id.clone();
                                    rsx! {
                                        label { key: "{id}", class: "check-row",
                                            input {
                                                r#type: "checkbox",
                                                checked: selected.read().contains(&id),
                                                onchange: move |e: FormEvent| {
                                                    if e.checked() {
                                                        let already = selected.peek().contains(&cid);
                                                        if !already {
                                                            selected.write().push(cid.clone());
                                                        }
                                                    } else {
                                                        selected.write().retain(|x| x != &cid);
                                                    }
                                                },
                                            }
                                            Avatar { name: name.clone(), seed: 7, size: "sm".to_string() }
                                            span { "{name}" }
                                            span { class: "tag", "{count}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "form-actions",
                    button {
                        class: "btn btn-ghost",
                        r#type: "button",
                        onclick: move |_| on_close.call(()),
                        {tid!("common-close")}
                    }
                    button {
                        class: "btn btn-primary",
                        r#type: "button",
                        disabled: decoded.read().is_none() || selected.read().is_empty(),
                        onclick: do_import,
                        {tid!("transfer-import-selected")}
                    }
                }
            }
        }
    }
}