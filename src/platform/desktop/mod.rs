//! Platformy desktopowe: Linux, macOS, Windows.

#[cfg(target_os = "linux")]
pub mod linux;

/// Natywne powiadomienie systemu: Linux freedesktop/D-Bus (tak samo GNOME,
/// KDE, XFCE…), macOS Centrum powiadomień, Windows toast.
pub fn notify(title: &str, body: &str) {
    let title = title.to_string();
    let body = body.to_string();
    // Powiadomienie idzie z wątku UI, a wywołanie systemowe może czekać -
    // robimy je w tle, żeby aplikacja się nie zacinała.
    dioxus::prelude::spawn(async move {
        #[cfg(feature = "native")]
        tokio::task::spawn_blocking(move || post(&title, &body));
    });
}

/// Rzeczywiste wywołanie systemu (blokujące).
#[cfg(feature = "native")]
fn post(title: &str, body: &str) {
    let mut notification = notify_rust::Notification::new();
    notification
        .appname(crate::APP_NAME)
        .summary(title)
        .body(body);
    #[cfg(target_os = "linux")]
    {
        // Ikona aplikacji: plik hicolor instalowany przy starcie (main.rs),
        // a w ostateczności nazwa z motywu ikon.
        let icon = notification_icon();
        notification.icon(&icon);
        notification.hint(notify_rust::Hint::DesktopEntry("souls".into()));
    }
    let _ = notification.show();
}

/// Ikona aplikacji dla powiadomień na Linuksie.
#[cfg(target_os = "linux")]
fn notification_icon() -> String {
    if let Some(home) = std::env::var_os("HOME") {
        let path = std::path::PathBuf::from(home)
            .join(".local/share/icons/hicolor/256x256/apps/souls.png");
        if path.exists() {
            return path.to_string_lossy().to_string();
        }
    }
    "souls".to_string()
}
