//! iOS: aplikacja jeszcze nie jest budowana na iOS - zaślepka, żeby interfejs
//! platform był kompletny, gdy pojawi się most Swift.

use dioxus::prelude::*;

/// Powiadomienie na iOS (do zrobienia razem z mostem Swift/UNUserNotificationCenter).
pub fn notify(title: &str, body: &str) {
    let _ = (title, body);
    spawn(async move {});
}
