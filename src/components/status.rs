use crate::state::NetStatus;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Pigułka statusu połączenia z mixnetem. Nie udaje „online”, jeśli nie wiemy.
#[component]
pub fn NetPill() -> Element {
    let status = crate::state::NET_STATUS();
    let (dot, label) = match &status {
        NetStatus::Ready => ("dot dot-ok", tid!("net-ready").to_string()),
        NetStatus::Starting => ("dot dot-wait", tid!("net-starting").to_string()),
        NetStatus::Connecting => ("dot dot-wait", tid!("net-connecting").to_string()),
        NetStatus::Error(_) => ("dot dot-err", tid!("net-error").to_string()),
        NetStatus::WebPreview => ("dot dot-idle", tid!("net-preview").to_string()),
    };
    let title = match &status {
        NetStatus::Error(detail) => detail.clone(),
        _ => label.clone(),
    };
    rsx! {
        span {
            class: "net-pill",
            title: "{title}",
            span { class: "{dot}" }
            span { "{label}" }
        }
    }
}
