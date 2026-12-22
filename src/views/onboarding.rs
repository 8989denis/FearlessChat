use crate::model::State;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Pierwsze uruchomienie: tworzymy pierwszą tożsamość lokalną.
#[component]
pub fn Onboarding() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut name = use_signal(String::new);
    let can_create = !name().trim().is_empty();

    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        let value = name().trim().to_string();
        if value.is_empty() {
            return;
        }
        state.write().add_identity(&value);
    };

    rsx! {
        div { class: "onboarding",
            div { class: "onboarding-card",
                div { class: "brand-mark", "S" }
                span { class: "pill pill-accent", {tid!("onboarding-badge")} }
                h1 { class: "onboarding-title", {tid!("onboarding-title")} }
                p { class: "onboarding-sub", {tid!("onboarding-sub")} }

                form { class: "form", onsubmit: submit,
                    div { class: "field",
                        label { r#for: "onboarding-name", {tid!("onboarding-name")} }
                        input {
                            id: "onboarding-name",
                            class: "input",
                            r#type: "text",
                            placeholder: tid!("onboarding-name-ph"),
                            maxlength: "60",
                            autocomplete: "off",
                            autofocus: true,
                            value: "{name}",
                            oninput: move |e| name.set(e.value()),
                        }
                    }
                    button {
                        class: "btn btn-primary btn-block",
                        r#type: "submit",
                        disabled: !can_create,
                        {tid!("onboarding-create")}
                    }
                }

                p { class: "hint center", {tid!("onboarding-note")} }
            }
        }
    }
}
