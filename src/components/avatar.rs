use dioxus::prelude::*;

/// Awatar bez pobierania obrazków z sieci: gradient + pierwsza litera imienia.
/// Dzięki temu lista kontaktów nie zdradza zewnętrznym serwerom, z kim rozmawiamy.
#[component]
pub fn Avatar(name: String, seed: u64, #[props(default = "md".to_string())] size: String) -> Element {
    let class = format!("{} avatar {}", super::avatar_class(seed), size);
    rsx! {
        div { class: "{class}", aria_hidden: "true", {super::initial(&name)} }
    }
}
