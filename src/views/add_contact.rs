use crate::components::Modal;
use crate::model::State;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Skaner QR: podgląd kamery na pełnym ekranie, wynik przez `dioxus.send`.
/// Używa `BarcodeDetector` z WebView (bez nowych zależności); gdy go brak,
/// zwraca `unsupported` i UI pokazuje komunikat.
const QR_SCAN_JS: &str = r#"
(async () => {
    let overlay;
    const cleanup = () => {
        if (window.__qrStream) window.__qrStream.getTracks().forEach((track) => track.stop());
        window.__qrStream = null;
        if (overlay) overlay.remove();
    };
    try {
        if (!('BarcodeDetector' in window)) { dioxus.send('unsupported'); return; }
        const stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' } });
        window.__qrStream = stream;
        overlay = document.createElement('div');
        overlay.className = 'qr-scan-overlay';
        const video = document.createElement('video');
        video.playsInline = true;
        video.muted = true;
        video.srcObject = stream;
        overlay.appendChild(video);
        const hint = document.createElement('div');
        hint.className = 'qr-scan-hint';
        hint.textContent = 'QR';
        overlay.appendChild(hint);
        overlay.addEventListener('click', cleanup);
        document.body.appendChild(overlay);
        await video.play();
        const detector = new BarcodeDetector({ formats: ['qr_code'] });
        for (let i = 0; i < 300; i++) {
            if (!window.__qrStream) return;
            const codes = await detector.detect(video);
            if (codes && codes.length) {
                dioxus.send('qr:' + codes[0].rawValue);
                cleanup();
                return;
            }
            await new Promise((resolve) => setTimeout(resolve, 100));
        }
        cleanup();
        dioxus.send('timeout');
    } catch (error) {
        cleanup();
        dioxus.send('error');
    }
})();
"#;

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
    let mut scan_error = use_signal(|| false);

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
                    div { class: "address-row",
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
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            aria_label: tid!("qr-scan"),
                            title: tid!("qr-scan"),
                            onclick: move |_| {
                                spawn(async move {
                                    let mut address = address;
                                    let mut scan_error = scan_error;
                                    let mut eval = document::eval(QR_SCAN_JS);
                                    while let Ok(message) = eval.recv::<String>().await {
                                        if let Some(value) = message.strip_prefix("qr:") {
                                            address.set(value.to_string());
                                            scan_error.set(false);
                                        } else {
                                            scan_error.set(true);
                                        }
                                        break;
                                    }
                                });
                            },
                            "⛶ " {tid!("qr-scan")}
                        }
                    }
                    p { class: "hint", {tid!("contact-address-hint")} }
                    if scan_error() {
                        p { class: "error", {tid!("qr-scan-error")} }
                    }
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
