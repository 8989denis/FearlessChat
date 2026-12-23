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
        let _ = command;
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

        let storage_dir = crate::store::data_dir()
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
        let _ = (state, nav);
        *NET_STATUS.write() = NetStatus::WebPreview;
    }
}
