// Style i ikona są wkompilowane w binarkę — aplikacja działa offline, bez
// pobierania czegokolwiek z sieci (poza samym mixnetem).

pub const FAVICON_BYTES: &[u8] = include_bytes!("../assets/favicon.ico");
pub const APP_CSS: &str = include_str!("../assets/styling/app.css");

/// Ikony aplikacji (menu systemowe / pasek zadań) – te same, co w bundlu.
/// Używane tylko przy rejestracji wpisu .desktop na Linuksie.
#[cfg(target_os = "linux")]
pub const ICON_256: &[u8] = include_bytes!("../assets/icons/256x256.png");
#[cfg(target_os = "linux")]
pub const ICON_512: &[u8] = include_bytes!("../assets/icons/512x512.png");
