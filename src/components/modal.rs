use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Prosty modal: przyciemnione tło, kliknięcie w tło zamyka, kliknięcie
/// wewnątrz nie propaguje zdarzenia. Zamykanie klawiszem Esc obsługuje
/// przeglądarka/WebView przez `onkeydown` na wewnętrznym kontenerze.
#[component]
pub fn Modal(
    title: String,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| on_close.call(()),
            div {
                class: "modal",
                role: "dialog",
                aria_modal: "true",
                onclick: move |e| e.stop_propagation(),
                div { class: "modal-head",
                    h3 { "{title}" }
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: tid!("modal-close"),
                        title: tid!("modal-close"),
                        onclick: move |_| on_close.call(()),
                        "✕"
                    }
                }
                {children}
            }
        }
    }
}
