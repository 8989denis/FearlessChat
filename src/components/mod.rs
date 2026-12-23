mod avatar;
mod badge;
mod icon;
mod markdown;
mod modal;
mod qr_code;
mod status;
mod story_avatar;
mod story_viewer;

pub use avatar::Avatar;
pub use badge::VerifiedBadge;
pub use icon::icon;
pub use markdown::Markdown;
pub use modal::Modal;
pub use qr_code::QRCode;
pub use status::NetPill;
pub use story_avatar::StoryAvatar;
pub use story_viewer::StoryViewer;

/// Media w treści historii: `img:<url>` albo `vid:<url>` (bez zmiany modelu).
pub fn story_frame(body: &str) -> Option<(&'static str, &str)> {
    if let Some(url) = body.strip_prefix("img:") {
        Some(("img", url))
    } else if let Some(url) = body.strip_prefix("vid:") {
        Some(("vid", url))
    } else {
        None
    }
}

/// Pierwsza litera imienia do awatara awaryjnego.
pub fn initial(name: &str) -> String {
    name.trim()
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

/// Klasa gradientu awatara (0–5) wyznaczona z seeda.
pub fn avatar_class(seed: u64) -> String {
    format!("avatar av-{}", seed % 6)
}
