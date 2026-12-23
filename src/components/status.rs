use crate::state::{NET_BYTES_RECEIVED, NET_BYTES_SENT, NetStatus};
use dioxus::prelude::*;
use dioxus_i18n::tid;
use std::sync::atomic::Ordering;

/// Czytelny rozmiar ruchu: B / K / M.
fn rate(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} K", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} M", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// Pigułka statusu połączenia z mixnetem i ruchu sieci. Nie udaje „online”,
/// jeśli nie wiemy.
#[component]
pub fn NetPill() -> Element {
    let status = crate::state::NET_STATUS();
    let mut rates = use_signal(|| (0u64, 0u64));

    // Co sekundę różnica liczników bajtów = bieżące ↓/↑ na sekundę.
    use_hook(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                if (window.__netPillTimer) clearInterval(window.__netPillTimer);
                window.__netPillTimer = setInterval(() => dioxus.send('tick'), 1000);
                "#,
            );
            let mut last_sent = NET_BYTES_SENT.load(Ordering::Relaxed);
            let mut last_received = NET_BYTES_RECEIVED.load(Ordering::Relaxed);
            while eval.recv::<String>().await.is_ok() {
                let sent = NET_BYTES_SENT.load(Ordering::Relaxed);
                let received = NET_BYTES_RECEIVED.load(Ordering::Relaxed);
                rates.set((sent - last_sent, received - last_received));
                last_sent = sent;
                last_received = received;
            }
        });
    });

    // Timer JS żyje poza drzewem komponentów - przy odmontowaniu trzeba go
    // zatrzymać, inaczej `dioxus.send` leci co sekundę do zamkniętego kanału.
    use_drop(|| {
        let _ = document::eval(
            "if (window.__netPillTimer) { clearInterval(window.__netPillTimer); window.__netPillTimer = null; }",
        );
    });

    let (dot, label) = match &status {
        NetStatus::Ready => ("dot dot-ok", tid!("net-ready").to_string()),
        NetStatus::Starting => ("dot dot-wait", tid!("net-starting").to_string()),
        NetStatus::Connecting => ("dot dot-wait", tid!("net-connecting").to_string()),
        NetStatus::Error(_) => ("dot dot-err", tid!("net-error").to_string()),
        NetStatus::WebPreview => ("dot dot-idle", tid!("net-preview").to_string()),
    };
    let title = match &status {
        NetStatus::Error(detail) => detail.clone(),
        _ => label.clone(),
    };
    let (sent, received) = rates();
    rsx! {
        span {
            class: "net-pill",
            title: "{title}",
            span { class: "{dot}" }
            span { "{label}" }
            if matches!(status, NetStatus::Ready) {
                span { class: "net-stats", "↓ {rate(received)}/s ↑ {rate(sent)}/s" }
            }
        }
    }
}
