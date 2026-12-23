use crate::components::Modal;
use crate::model::State;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Odczytuje treść kodu QR ze zdjęcia (PNG/JPG/…).
fn decode_qr(bytes: &[u8]) -> Option<String> {
    let image = image::load_from_memory(bytes).ok()?.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(image);
    let grids = prepared.detect_grids();
    let (_, content) = grids.first()?.decode().ok()?;
    Some(content)
}

/// Wspólny modal dodawania kontaktu (używany w Czatach i w Kontaktach).
#[component]
pub fn AddContactModal(
    on_close: EventHandler<()>,
    on_created: EventHandler<String>,
    #[props(default)] initial_address: String,
) -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut name = use_signal(String::new);
    let mut address = use_signal(|| initial_address);
    let mut note = use_signal(String::new);
    let mut error = use_signal(|| Option::<&'static str>::None);
    let mut qr_error = use_signal(|| false);

    // Plik z natywnego wyboru (most w Shell) - dekodujemy z niego kod QR.
    use_effect(move || {
        let Some((purpose, path, _, _)) = crate::state::PICKED_FILE() else {
            return;
        };
        if purpose != "contact-qr-file" {
            return;
        }
        *crate::state::PICKED_FILE.write() = None;
        spawn(async move {
            let mut address = address;
            let mut qr_error = qr_error;
            let mut error = error;
            let bytes = crate::views::read_picked_file(path.clone()).await;
            // Kopia w katalogu aplikacji nie jest już potrzebna.
            let _ = std::fs::remove_file(&path);
            let Some(bytes) = bytes else {
                return;
            };
            match decode_qr(&bytes) {
                Some(text) => {
                    address.set(crate::model::clean_invite(&text));
                    error.set(None);
                    qr_error.set(false);
                }
                None => qr_error.set(true),
            }
        });
    });

    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        error.set(None);
        let Some(identity_id) = state().active_identity_id().cloned() else {
            return;
        };
        let name_val = name().trim().to_string();
        let name_val = if name_val.is_empty() {
            "Kontakt".to_string()
        } else {
            name_val
        };
        let result = state
            .write()
            .create_contact(&identity_id, &name_val, &address(), &note());
        match result {
            Ok(contact_id) => on_created.call(contact_id),
            Err(code) => error.set(Some(code)),
        }
    };

    rsx! {
        Modal { title: tid!("contact-add-title"), on_close,
            form { class: "form", onsubmit: submit,
                div { class: "field",
                    label { r#for: "contact-name", {tid!("contact-name")} }
                    input {
                        id: "contact-name",
                        class: "input",
                        r#type: "text",
                        placeholder: tid!("contact-name-ph"),
                        maxlength: "60",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }
                div { class: "field",
                    label { r#for: "contact-address", {tid!("contact-address")} }
                    input {
                        id: "contact-address",
                        class: "input",
                        r#type: "text",
                        placeholder: tid!("contact-address-ph"),
                        autocomplete: "off",
                        spellcheck: "false",
                        value: "{address}",
                        oninput: move |e| {
                            address.set(e.value());
                            error.set(None);
                        },
                    }
                    // Zaproszenie z obrazka z kodem QR (galeria, zrzut ekranu).
                    label { class: "btn btn-ghost btn-sm attach-btn",
                        {tid!("contact-qr-load")}
                        input {
                            id: "contact-qr-file",
                            class: "attach-input",
                            r#type: "file",
                            accept: "image/*",
                            onchange: move |evt: FormEvent| {
                                let files = evt.files();
                                spawn(async move {
                                    for file in files {
                                        let Ok(bytes) = file.read_bytes().await else {
                                            continue;
                                        };
                                        match decode_qr(&bytes) {
                                            Some(text) => {
                                                address.set(crate::model::clean_invite(&text));
                                                error.set(None);
                                                qr_error.set(false);
                                            }
                                            None => qr_error.set(true),
                                        }
                                    }
                                });
                            },
                        }
                    }
                    if qr_error() {
                        div { class: "error", {tid!("contact-qr-invalid")} }
                    }
                    p { class: "hint", {tid!("contact-address-hint")} }
                }
                div { class: "field",
                    label { r#for: "contact-note", {tid!("contacts-note")} }
                    input {
                        id: "contact-note",
                        class: "input",
                        r#type: "text",
                        placeholder: tid!("contact-note-ph"),
                        maxlength: "120",
                        value: "{note}",
                        oninput: move |e| note.set(e.value()),
                    }
                }
                if let Some(code) = error() {
                    div { class: "error",
                        if code == "duplicate" {
                            {tid!("contact-err-duplicate")}
                        } else {
                            {tid!("contact-err-invalid")}
                        }
                    }
                }
                div { class: "form-actions",
                    button {
                        class: "btn btn-ghost",
                        r#type: "button",
                        onclick: move |_| on_close.call(()),
                        {tid!("common-cancel")}
                    }
                    button { class: "btn btn-primary", r#type: "submit", {tid!("contacts-add")} }
                }
            }
        }
    }
}
