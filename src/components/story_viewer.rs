use crate::components::{Modal, story_frame};
use crate::model::{State, StoryMessage, now};
use crate::state::STORY_VIEWER;
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Podgląd relacji - wspólny dla paska relacji i obwódek na awatarach.
/// Segmenty postępu, poprzednia/następna i usuwanie własnych relacji.
#[component]
pub fn StoryViewer() -> Element {
    let mut state = use_context::<Signal<State>>();
    let viewing = STORY_VIEWER();
    let Some((contact_id, index)) = viewing else {
        return rsx! {};
    };
    // Czytamy przez referencję - bez kopiowania całego stanu z mediami.
    let snapshot = state.read();
    let contact = snapshot.contact(&contact_id).cloned();
    let name = contact.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    let is_self = contact.as_ref().map(|c| c.is_self).unwrap_or(false);
    let items: Vec<StoryMessage> = snapshot
        .active_stories(&contact_id)
        .into_iter()
        .filter(|s| story_frame(&s.body).is_some())
        .cloned()
        .collect();
    let total = items.len();
    if total == 0 {
        return rsx! {};
    }
    let index = index.min(total - 1);
    let story = items[index].clone();
    let ring_prev = contact_id.clone();
    let ring_next = contact_id.clone();
    let ring_delete = contact_id.clone();

    // Obejrzana relacja przygasa na pasku (własnych nie oznaczamy).
    let viewed_id = story.id.clone();
    use_effect(use_reactive!(|(viewed_id, is_self)| {
        if !is_self {
            let mut state = state;
            state.write().mark_story_seen(&viewed_id);
        }
    }));

    // Wymuś odtworzenie wideo (WebView czasem ignoruje sam atrybut autoplay).
    let play_key = format!("{}:{}", story.id, index);
    use_effect(use_reactive!(|play_key| {
        let _ = play_key;
        spawn(async move {
            let _ = document::eval(
                "setTimeout(() => { const v = document.querySelector('.story-view-media video'); if (v) { v.muted = true; v.play().catch(() => {}); } }, 60);",
            )
            .await;
        });
    }));

    rsx! {
        Modal {
            title: if is_self { tid!("story-yours") } else { name.clone() },
            on_close: move |_| *STORY_VIEWER.write() = None,
            div { class: "story-view",
                div { class: "story-progress",
                    for position in 0..total {
                        div {
                            class: if position <= index { "story-seg done" } else { "story-seg" },
                        }
                    }
                }
                if let Some((kind, url)) = story_frame(&story.body) {
                    div { class: "story-view-media",
                        if kind == "img" {
                            img { src: "{url}", alt: "" }
                        } else {
                            video { src: "{url}", autoplay: true, muted: true, r#loop: true, playsinline: true, preload: "auto" }
                        }
                    }
                }
                p { class: "hint",
                    // ttl i ts pochodzą od nadawcy - nasycone działanie nie przepełni i64.
                    {tid!("story-expires-in", time: crate::views::time_left(story.ts.saturating_add(story.ttl as i64).saturating_sub(now())))}
                }
                div { class: "story-nav",
                    button {
                        class: "btn btn-ghost btn-sm",
                        r#type: "button",
                        disabled: index == 0,
                        onclick: move |_| {
                            if index > 0 {
                                *STORY_VIEWER.write() = Some((ring_prev.clone(), index - 1));
                            }
                        },
                        "‹"
                    }
                    span { class: "hint", "{index + 1} / {total}" }
                    button {
                        class: "btn btn-ghost btn-sm",
                        r#type: "button",
                        disabled: index + 1 >= total,
                        onclick: move |_| {
                            if index + 1 < total {
                                *STORY_VIEWER.write() = Some((ring_next.clone(), index + 1));
                            }
                        },
                        "›"
                    }
                }
            }
            div { class: "form-actions",
                if is_self {
                    button {
                        class: "btn btn-danger",
                        r#type: "button",
                        onclick: move |_| {
                            state.write().remove_story(&story.id);
                            let next = if index + 1 < total {
                                Some(index)
                            } else if index > 0 {
                                Some(index - 1)
                            } else {
                                None
                            };
                            *STORY_VIEWER.write() = next.map(|position| (ring_delete.clone(), position));
                        },
                        {tid!("common-delete")}
                    }
                }
                button {
                    class: "btn btn-ghost",
                    r#type: "button",
                    onclick: move |_| *STORY_VIEWER.write() = None,
                    {tid!("common-close")}
                }
            }
        }
    }
}
