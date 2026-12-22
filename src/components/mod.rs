mod avatar;
mod badge;
mod markdown;
mod modal;
mod qr_code;
mod status;

pub use avatar::Avatar;
pub use badge::VerifiedBadge;
pub use markdown::Markdown;
pub use modal::Modal;
pub use qr_code::QRCode;
pub use status::NetPill;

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
