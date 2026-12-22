// Style i ikona są wkompilowane w binarkę — aplikacja działa offline, bez
// pobierania czegokolwiek z sieci (poza samym mixnetem).

pub const FAVICON_BYTES: &[u8] = include_bytes!("../assets/favicon.ico");
pub const APP_CSS: &str = include_str!("../assets/styling/app.css");
