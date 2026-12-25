use crate::components::Avatar;
use crate::model::State;
use crate::state::STORY_VIEWER;
use dioxus::prelude::*;

/// Awatar z obwódką relacji: gdy kontakt ma aktywne relacje, kółko dostaje
/// gradientową obwódkę, a dotknięcie otwiera podgląd zamiast czatu.
#[component]
pub fn StoryAvatar(
    contact_id: String,
    name: String,
    seed: u64,
    #[props(default = "md".to_string())] size: String,
    #[props(default = false)] online: bool,
    #[props(default)] avatar: String,
) -> Element {
    let state = use_context::<Signal<State>>();
    let has_story = state.read().active_stories(&contact_id).iter().any(|s| crate::components::story_frame(&s.body).is_some());
    let cid = contact_id.clone();
    rsx! {
        div {
            class: if has_story { "avatar-story" } else { "avatar-plain" },
            onclick: move |e: Event<MouseData>| {
                if has_story {
                    // Wiersz czatu też ma onclick - nie otwieramy czatu.
                    e.stop_propagation();
                    *STORY_VIEWER.write() = Some((cid.clone(), 0));
                }
            },
            Avatar { name, seed, size, online, avatar }
        }
    }
}
