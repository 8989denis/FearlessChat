use dioxus::prelude::*;

/// Awatar bez pobierania obrazków z sieci: gradient + pierwsza litera imienia.
/// Dzięki temu lista kontaktów nie zdradza zewnętrznym serwerom, z kim rozmawiamy.
#[component]
pub fn Avatar(
    name: String,
    seed: u64,
    #[props(default = "md".to_string())] size: String,
    /// Kropka aktywności w rogu awatara.
    #[props(default = false)]
    online: bool,
) -> Element {
    let class = format!("{} avatar {}", super::avatar_class(seed), size);
    rsx! {
        div { class: "avatar-wrap", aria_hidden: "true",
            div { class: "{class}", {super::initial(&name)} }
            if online {
                span { class: "online-dot" }
            }
        }
    }
}
