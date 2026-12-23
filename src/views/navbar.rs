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
        (Tab::Chats, "nav-chats", "M4 5.5A2.5 2.5 0 0 1 6.5 3h11A2.5 2.5 0 0 1 20 5.5v8a2.5 2.5 0 0 1-2.5 2.5H10l-4.2 3.6c-.5.4-1.3.1-1.3-.6V16A2.5 2.5 0 0 1 4 13.5z"),
        (Tab::Contacts, "nav-contacts", "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7Zm7.5 1a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5ZM3 19c0-3 2.7-5 6-5s6 2 6 5v1H3v-1Zm13.5 1v-1c0-1.7-.6-3.2-1.7-4.3.5-.1 1-.2 1.7-.2 2.8 0 5 1.7 5 4.2V20h-5Z"),
        (Tab::Discover, "nav-discover", "M12 21s-7.5-4.6-7.5-10.2A4.3 4.3 0 0 1 12 8a4.3 4.3 0 0 1 7.5 2.8C19.5 16.4 12 21 12 21Z"),
        (Tab::Communities, "nav-communities", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Zm0 2c1.4 1.3 2.4 3.4 2.7 6H9.3C9.6 8.4 10.6 6.3 12 5ZM5.2 11h2.1c.1-2 .7-3.8 1.6-5.1A7 7 0 0 0 5.2 11Zm0 2a7 7 0 0 0 3.7 5.1c-.9-1.3-1.5-3.1-1.6-5.1H5.2Zm4.1 0h5.4c-.3 2.6-1.3 4.7-2.7 6-1.4-1.3-2.4-3.4-2.7-6Zm7.4 0c-.1 2-.7 3.8-1.6 5.1A7 7 0 0 0 18.8 13h-2.1Zm0-2h2.1a7 7 0 0 0-3.7-5.1c.9 1.3 1.5 3.1 1.6 5.1Z"),
        (Tab::Me, "nav-me", "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Zm-7 8c0-3.5 3.1-6 7-6s7 2.5 7 6v1H5v-1Z"),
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
                                        span { class: "nav-glyph", "{tabs[index].0}" }
                                        span { class: "nav-label", {tid!(tabs[index].1)} }
                                    }
                                },
                                None => rsx! {
                                    button {
                                        class: "nav-item nav-discover",
                                        r#type: "button",
                                        onclick: move |_| nav.close_service(),
                                        span { class: "nav-icon",
                                            svg {
                                                view_box: "0 0 24 24",
                                                width: "24",
                                                height: "24",
                                                fill: "currentColor",
                                                "aria-hidden": "true",
                                                path { d: discover_icon }
                                            }
                                        }
                                        span { class: "nav-label", {tid!("nav-discover")} }
                                    }
                                },
                            }
                        }
                    }
                }
            } else {
                for (tab, label, icon) in main_items {
                    button {
                        key: "{label}",
                        class: if current == tab { "nav-item active" } else { "nav-item" },
                        r#type: "button",
                        aria_current: if current == tab { "page" } else { "false" },
                        onclick: move |_| nav.go(tab),
                        span { class: "nav-icon",
                            svg {
                                view_box: "0 0 24 24",
                                width: "24",
                                height: "24",
                                fill: "currentColor",
                                "aria-hidden": "true",
                                path { d: icon }
                            }
                        }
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
