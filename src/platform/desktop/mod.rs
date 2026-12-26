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
        let _ = tokio::task::spawn_blocking(move || post(&title, &body)).await;
        #[cfg(not(feature = "native"))]
        let _ = (title, body);
    });
}

/// Czytanie na głos przez systemowy silnik TTS.
pub fn speak(text: &str) {
    let text = text.trim().to_string();
    if text.is_empty() {
        return;
    }
    #[cfg(feature = "native")]
    std::thread::spawn(move || speak_blocking(&text));
    #[cfg(not(feature = "native"))]
    let _ = text;
}

#[cfg(feature = "native")]
fn speak_blocking(text: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("say").arg(text).status();
        return;
    }
    #[cfg(target_os = "windows")]
    {
        // SAPI przez PowerShell (jest na każdym Windowsie).
        let escaped = text.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Speech; $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Speak('{}')",
            escaped
        );
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status();
        return;
    }
    #[cfg(target_os = "linux")]
    {
        // speech-dispatcher (najczęstszy), potem espeak-ng/espeak.
        let try_cmds: &[(&str, &[&str])] = &[
            ("spd-say", &["--wait", "--"]),
            ("espeak-ng", &[]),
            ("espeak", &[]),
        ];
        for (cmd, args) in try_cmds {
            let mut c = std::process::Command::new(cmd);
            c.args(*args).arg(text);
            if let Ok(status) = c.status() {
                if status.success() {
                    return;
                }
            }
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = text;
    }
}

#[cfg(not(feature = "native"))]
fn speak_blocking(_text: &str) {}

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
