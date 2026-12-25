use dioxus::prelude::*;

/// Awatar: zdjęcie/wideo jeśli jest, inaczej gradient + pierwsza litera imienia.
/// Bez pobierania z sieci - tylko lokalne dane (data URL / ścieżka lokalna).
#[component]
pub fn Avatar(
    name: String,
    seed: u64,
    #[props(default = "md".to_string())] size: String,
    /// Kropka aktywności w rogu awatara.
    #[props(default = false)]
    online: bool,
    /// Opcjonalny avatar (data URL obrazu lub wideo).
    #[props(default)]
    avatar: String,
) -> Element {
    let class = format!("{} avatar {}", super::avatar_class(seed), size);
    let is_video = avatar.starts_with("data:video/") || avatar.starts_with("vid:");
    let src = avatar
        .strip_prefix("img:")
        .or_else(|| avatar.strip_prefix("vid:"))
        .unwrap_or(&avatar)
        .to_string();
    let has_media = !avatar.trim().is_empty();
    rsx! {
        div { class: "avatar-wrap", aria_hidden: "true",
            if has_media {
                if is_video {
                    video {
                        class: "{class} avatar-media",
                        src: "{src}",
                        autoplay: true,
                        muted: true,
                        r#loop: true,
                        playsinline: true,
                        preload: "auto",
                        "webkit-playsinline": "true",
                    }
                } else {
                    img {
                        class: "{class} avatar-media",
                        src: "{src}",
                        alt: "{name}",
                        loading: "lazy",
                        decoding: "async",
                    }
                }
            } else {
                div { class: "{class}", {super::initial(&name)} }
            }
            if online {
                span { class: "online-dot" }
            }
        }
    }
}
