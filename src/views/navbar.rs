use crate::components::icon;
use crate::nav::{Tab, use_navigation};
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Dolna nawigacja. Gdy aktywna jest usługa z huba Odkrywaj, zamiast głównych
/// zakładek pokazuje ikony tej usługi — a przycisk Odkrywaj zawsze wraca
/// do huba z głównymi ikonami.
#[component]
pub fn Navbar() -> Element {
    let mut nav = use_navigation();
    let current = nav.tab();
    // Zamiast „Me” pokazujemy nick aktywnej tożsamości.
    let identity_name = {
        let state = use_context::<Signal<crate::model::State>>();
        let snapshot = state.read();
        snapshot
            .active_identity()
            .map(|identity| identity.name.clone())
            .unwrap_or_default()
    };

    let main_items = [
        (Tab::Chats, "nav-chats", "chats"),
        (Tab::Contacts, "nav-contacts", "contacts"),
        (Tab::Discover, "nav-discover", "discover"),
        (Tab::Communities, "nav-communities", "communities"),
        (Tab::Me, "nav-me", "me"),
    ];

    let discover_icon = main_items[2].2;

    // Pozycja świetlnej kulki: aktywna zakładka w bieżącym zestawie ikon.
    let (glow_index, glow_count) = if let Some(service) = nav.active_service() {
        let tabs = service.tabs();
        let middle = tabs.len() / 2;
        let active = nav.service_tab();
        // Odkrywaj wstawiony na środku przesuwa zakładki za nim o jeden.
        let position = if active < middle { active } else { active + 1 };
        (position, tabs.len() + 1)
    } else {
        let position = main_items
            .iter()
            .position(|(tab, _, _)| *tab == current)
            .unwrap_or(0);
        (position, main_items.len())
    };

    rsx! {
        nav { class: "nav", aria_label: "Główna nawigacja",
            div {
                class: "nav-pill",
                style: "--glow-index: {glow_index}; --glow-count: {glow_count};",
            }

            if let Some(service) = nav.active_service() {
                {
                    // Odkrywaj zawsze na środku paska usługi.
                    let tabs = service.tabs();
                    let mut order: Vec<Option<usize>> = (0..tabs.len()).map(Some).collect();
                    order.insert(tabs.len() / 2, None);
                    rsx! {
                        for slot in order {
                            match slot {
                                Some(index) => rsx! {
                                    button {
                                        key: "svc-{index}",
                                        class: if nav.service_tab() == index { "nav-item active" } else { "nav-item" },
                                        r#type: "button",
                                        onclick: move |_| nav.service_tab.set(index),
                                        span { class: "nav-icon", {icon(tabs[index].0, 24)} }
                                        span { class: "nav-label", {tid!(tabs[index].1)} }
                                    }
                                },
                                None => rsx! {
                                    button {
                                        class: "nav-item nav-discover",
                                        r#type: "button",
                                        onclick: move |_| nav.close_service(),
                                        span { class: "nav-icon", {icon(discover_icon, 24)} }
                                        span { class: "nav-label", {tid!("nav-discover")} }
                                    }
                                },
                            }
                        }
                    }
                }
            } else {
                for (tab, label, icon_name) in main_items {
                    button {
                        key: "{label}",
                        class: if current == tab { "nav-item active" } else { "nav-item" },
                        r#type: "button",
                        aria_current: if current == tab { "page" } else { "false" },
                        onclick: move |_| nav.go(tab),
                        span { class: "nav-icon", {icon(icon_name, 24)} }
                        span { class: "nav-label",
                            if tab == Tab::Me && !identity_name.is_empty() {
                                "{identity_name}"
                            } else {
                                {tid!(label)}
                            }
                        }
                    }
                }
            }
        }
    }
}
