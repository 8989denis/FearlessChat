//! Stan sieci i most między wątkiem Nym a UI. Sygnały globalne są tylko
//! do odczytu statusu; właściwe dane (wiadomości) żyją w `State`.

use crate::model::State;
use crate::nav::Navigation;
use crate::network::NetCommand;
use dioxus::prelude::*;

#[cfg(feature = "native")]
use crate::model::Delivery;
#[cfg(feature = "native")]
use crate::network::NetEvent;

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub enum NetStatus {
    Starting,
    Connecting,
    Ready,
    Error(String),
    /// Tryb przeglądarkowy: brak mixnetu, wiadomości tylko lokalnie.
    #[allow(dead_code)]
    WebPreview,
}

pub static NET_STATUS: GlobalSignal<NetStatus> = Signal::global(|| NetStatus::Starting);
pub static NET_ADDRESS: GlobalSignal<String> = Signal::global(String::new);
pub static NET_LAST_ERROR: GlobalSignal<Option<String>> = Signal::global(|| None);
/// Liczniki ruchu sieci w bajtach (ładunki wysłane i odebrane przez mixnet).
pub static NET_BYTES_SENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static NET_BYTES_RECEIVED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Ostatnie odezwanie się kontaktu (unix) - zielona kropka „online”.
pub static PRESENCE: GlobalSignal<std::collections::HashMap<String, i64>> =
    Signal::global(std::collections::HashMap::new);
/// Plik wybrany natywnym mostem: (id pola, ścieżka, nazwa, mime).
pub static PICKED_FILE: GlobalSignal<Option<(String, String, String, String)>> =
    Signal::global(|| None);
/// Postęp wysyłki dużych plików: id wiadomości → (wysłane bajty, całość).
pub static SEND_PROGRESS: GlobalSignal<std::collections::HashMap<String, (u64, u64)>> =
    Signal::global(std::collections::HashMap::new);
/// Otwarte relacje: (id kontaktu, numer relacji). Jeden podgląd dla całej
/// aplikacji - pasek relacji i obwódki na awatarach otwierają to samo.
pub static STORY_VIEWER: GlobalSignal<Option<(String, usize)>> = Signal::global(|| None);

/// Zaproszenie `souls://chat/<adres>` przekazane z linii poleceń przy starcie.
static STARTUP_INVITE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Ustawia deep link z linii poleceń (używane tylko poza Androidem).
#[cfg_attr(target_os = "android", allow(dead_code))]
pub fn set_startup_invite(invite: String) {
    let _ = STARTUP_INVITE.set(invite);
}

pub fn take_startup_invite() -> Option<String> {
    STARTUP_INVITE.get().cloned()
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
impl NetStatus {
    pub fn is_ready(&self) -> bool {
        matches!(self, NetStatus::Ready)
    }
}

#[cfg(feature = "native")]
static CMD_TX: std::sync::OnceLock<tokio::sync::mpsc::UnboundedSender<NetCommand>> =
    std::sync::OnceLock::new();

/// Wysyła komendę do wątku sieciowego. Zwraca `false`, jeśli sieć nie wystartowała
/// (np. tryb web) — wtedy wiadomość zostaje lokalnie jako `Delivery::Local`.
pub fn send_mixnet_command(command: NetCommand) -> bool {
    #[cfg(feature = "native")]
    {
        CMD_TX
            .get()
            .map(|tx| tx.send(command).is_ok())
            .unwrap_or(false)
    }
    #[cfg(not(feature = "native"))]
    {
        use base64::Engine as _;
        // Web: przekaż do mostu JS, który woła lokalny relay (axum + Nym).
        #[allow(irrefutable_let_patterns)]
        if let NetCommand::Send { to, kind, payload, from_name, .. } = command {
            let payload = base64::engine::general_purpose::STANDARD.encode(&payload);
            let script = format!(
                "window.__relaySend && window.__relaySend({}, {}, {}, {});",
                crate::clipboard::js_string(&to),
                kind as u8,
                crate::clipboard::js_string(&payload),
                crate::clipboard::js_string(&from_name),
            );
            let _ = dioxus::prelude::document::eval(&script);
            return true;
        }
        false
    }
}

/// Uruchamia sieć raz na cały czas życia aplikacji.
pub fn init_network(state: Signal<State>, nav: Navigation) {
    #[cfg(feature = "native")]
    {
        let mut state = state;
        use std::path::PathBuf;
        use tokio::sync::mpsc;

        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<NetCommand>();
        let (event_tx, mut event_rx) = mpsc::unbounded_channel::<NetEvent>();
        if CMD_TX.set(cmd_tx).is_err() {
            return; // już uruchomione
        }

        // Tryb serwera (relay) nie ma bazy aplikacji - magazyn Nym w katalogu roboczym.
        #[cfg(not(feature = "server"))]
        let data_dir = crate::store::data_dir();
        #[cfg(feature = "server")]
        let data_dir: Option<PathBuf> = None;
        let storage_dir = data_dir
            .map(|dir| dir.join("nym-client"))
            .unwrap_or_else(|| PathBuf::from("./data/nym-client"));

        std::thread::Builder::new()
            .name("nym-mixnet".into())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .worker_threads(1)
                    .thread_name("nym-rt")
                    .build()
                else {
                    return;
                };
                rt.block_on(crate::network::run_nym_backend(storage_dir, cmd_rx, event_tx));
            })
            .ok();

        spawn(async move {
            while let Some(ev) = event_rx.recv().await {
                match ev {
                    NetEvent::Address(addr) => {
                        *NET_ADDRESS.write() = addr.clone();
                        *NET_STATUS.write() = NetStatus::Ready;
                        if state().mixnet_address.as_deref() != Some(addr.as_str()) {
                            state.write().mixnet_address = Some(addr);
                        }
                        crate::messaging::on_network_ready(state);
                    }
                    NetEvent::Status(s) => {
                        if s.contains("Błąd") || s.contains("błąd") {
                            *NET_STATUS.write() = NetStatus::Error(s);
                        } else if !NET_STATUS.read().is_ready() {
                            *NET_STATUS.write() = NetStatus::Connecting;
                        }
                    }
                    NetEvent::Incoming {
                        from,
                        name,
                        kind,
                        payload,
                        ts,
                    } => {
                        crate::messaging::handle_incoming(
                            state, nav, from, name, kind, payload, ts,
                        );
                    }
                    NetEvent::Sent(message_id) => {
                        if let Some(id) = message_id {
                            state.write().set_delivery(&id, Delivery::Sent);
                        }
                        *NET_LAST_ERROR.write() = None;
                    }
                    NetEvent::Failed(message_id, reason) => {
                        if let Some(id) = message_id {
                            state.write().set_delivery(&id, Delivery::Failed);
                        }
                        *NET_LAST_ERROR.write() = Some(reason);
                    }
                }
            }
        });
    }

    #[cfg(not(feature = "native"))]
    {
        use base64::Engine as _;
        let mut state = state;
        // Web: mixnet przez lokalny serwer relay - most JS do HTTP/SSE.
        dioxus::prelude::spawn(async move {
            let mut eval = dioxus::prelude::document::eval(WEB_RELAY_JS);
            while let Ok(message) = eval.recv::<String>().await {
                let mut parts = message.split('\u{1}');
                match parts.next() {
                    Some("address") => {
                        let address = parts.next().unwrap_or_default().to_string();
                        if address.is_empty() {
                            continue;
                        }
                        *NET_ADDRESS.write() = address.clone();
                        if state().mixnet_address.as_deref() != Some(address.as_str()) {
                            state.write().mixnet_address = Some(address);
                        }
                        *NET_STATUS.write() = NetStatus::Ready;
                    }
                    Some("status") => {
                        *NET_STATUS.write() = if parts.next() == Some("ready") {
                            NetStatus::Ready
                        } else {
                            NetStatus::WebPreview
                        };
                    }
                    Some("incoming") => {
                        let from = parts.next().map(str::to_string);
                        let name = parts.next().map(str::to_string);
                        let kind = parts
                            .next()
                            .and_then(|value| value.parse::<u8>().ok())
                            .and_then(crate::network::Kind::from_u8);
                        let payload = parts
                            .next()
                            .and_then(|value| base64::engine::general_purpose::STANDARD.decode(value).ok())
                            .unwrap_or_default();
                        let ts = parts.next().and_then(|value| value.parse::<i64>().ok());
                        if let Some(kind) = kind {
                            crate::messaging::handle_incoming(
                                state, nav, from, name, kind, payload, ts,
                            );
                        }
                    }
                    _ => {}
                }
            }
        });
        *NET_STATUS.write() = NetStatus::WebPreview;
    }
}

/// Most JS wersji web: wysyłka do lokalnego relay-a (axum + Nym) i strumień
/// SSE z odebranymi kopertami. Pola rozdziela znak `\u{1}`.
#[cfg(not(feature = "native"))]
const WEB_RELAY_JS: &str = r#"
(() => {
    if (window.__relayBound) return;
    window.__relayBound = true;
    window.__relaySend = (to, kind, payload, fromName) => {
        fetch('/api/send', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ to, kind, payload, from_name: fromName }),
        }).catch(() => {});
    };
    const source = new EventSource('/api/events');
    source.onopen = () => dioxus.send('status\u0001ready');
    source.onerror = () => dioxus.send('status\u0001error');
    source.onmessage = (event) => {
        try {
            const data = JSON.parse(event.data);
            if (data.type === 'address') {
                dioxus.send('address\u0001' + data.address);
            } else if (data.type === 'incoming') {
                dioxus.send(
                    'incoming\u0001' + data.from + '\u0001' + data.name + '\u0001' +
                    data.kind + '\u0001' + data.payload + '\u0001' + data.ts
                );
            }
        } catch (e) {}
    };
})();
"#;
