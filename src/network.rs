//! Warstwa transportowa.
//!
//! Prywatne wiadomości idą przez **Nym mixnet** — natywnie, w osobnym wątku
//! z własnym runtime Tokio. W przeglądarce nie ma mixnetu: aplikacja działa
//! w trybie podglądu (wiadomości zostają lokalnie).
//!
//! Transport nie zna treści: przenosi binarną kopertę (`postcard`) z rodzajem
//! i ładunkiem. Szyfrowanie i handshake MLS obsługuje `crypto`/`messaging`.
//! `from` w kopercie to adres Nym nadawcy (do odpowiedzi), a nie tożsamość
//! kryptograficzna — tę uwierzytelnia MLS.

use serde::{Deserialize, Serialize};


/// Wersja binarnego formatu koperty.
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub const ENVELOPE_VERSION: u8 = 2;

/// Rodzaje ładunku w kopercie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Kind {
    /// Nasz KeyPackage MLS.
    Hello = 1,
    /// Welcome do grupy MLS.
    Welcome = 2,
    /// Zaszyfrowana wiadomość MLS.
    Mls = 3,
    /// Krótki sygnał obecności: „jestem online”, odpowiedź „pong”.
    Ping = 4,
    /// Zaproszenie do grupy/kanału z Welcome MLS - czeka na decyzję.
    Invite = 5,
}

impl Kind {
    /// Rodzaj z numeru (most web/relay przekazuje go jako liczbę).
    #[cfg_attr(feature = "native", allow(dead_code))]
    pub fn from_u8(value: u8) -> Option<Kind> {
        match value {
            1 => Some(Kind::Hello),
            2 => Some(Kind::Welcome),
            3 => Some(Kind::Mls),
            4 => Some(Kind::Ping),
            5 => Some(Kind::Invite),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub struct Envelope {
    pub v: u8,
    pub kind: Kind,
    /// Adres Nym nadawcy (do odpowiedzi).
    pub from: String,
    pub name: String,
    pub ts: i64,
    pub payload: Vec<u8>,
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
impl Envelope {
    pub fn new(kind: Kind, from: &str, name: &str, payload: Vec<u8>) -> Self {
        Self {
            v: ENVELOPE_VERSION,
            kind,
            from: from.to_string(),
            name: name.to_string(),
            ts: crate::model::now(),
            payload,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        postcard::to_allocvec(self).unwrap_or_default()
    }

    /// Rozpoznaje kopertę FearlessChat. Zwraca `None` dla obcych danych.
    pub fn parse(bytes: &[u8]) -> Option<Envelope> {
        let envelope: Envelope = postcard::from_bytes(bytes).ok()?;
        (envelope.v == ENVELOPE_VERSION).then_some(envelope)
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub enum NetCommand {
    Send {
        /// Id wiadomości w lokalnej historii (None dla wiadomości handshake).
        message_id: Option<String>,
        to: String,
        kind: Kind,
        payload: Vec<u8>,
        from_name: String,
    },
}

#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub enum NetEvent {
    Address(String),
    Status(String),
    Incoming {
        from: Option<String>,
        name: Option<String>,
        kind: Kind,
        payload: Vec<u8>,
        ts: Option<i64>,
    },
    Sent(Option<String>),
    Failed(Option<String>, String),
}

#[cfg(feature = "native")]
mod native {
    use super::{Envelope, NetCommand, NetEvent};
    use futures::StreamExt;
    use nym_sdk::mixnet::{MixnetClientBuilder, MixnetMessageSender, Recipient, StoragePaths};
    use std::path::PathBuf;
    use tokio::sync::mpsc;

    pub async fn run_nym_backend(
        storage_dir: PathBuf,
        mut cmd_rx: mpsc::UnboundedReceiver<NetCommand>,
        event_tx: mpsc::UnboundedSender<NetEvent>,
    ) {
        let _ = event_tx.send(NetEvent::Status("Przygotowywanie magazynu…".into()));

        if let Err(e) = std::fs::create_dir_all(&storage_dir) {
            let _ = event_tx.send(NetEvent::Status(format!("Błąd katalogu: {e}")));
            return;
        }

        // Po nagłym zamknięciu (panika, kill -9, uśpienie telefonu) Nym
        // zostawia niespójną bazę surbów i przy starcie loguje błąd. Surby
        // nie są potrzebne do zwykłej wysyłki wiadomości, więc startujemy
        // z czystą bazą zamiast straszyć użytkownika.
        for name in [
            "persistent_reply_store.sqlite",
            "persistent_reply_store.sqlite-wal",
            "persistent_reply_store.sqlite-shm",
        ] {
            let _ = std::fs::remove_file(storage_dir.join(name));
        }

        let storage_paths = match StoragePaths::new_from_dir(&storage_dir) {
            Ok(paths) => paths,
            Err(e) => {
                let _ = event_tx.send(NetEvent::Status(format!("Błąd magazynu: {e}")));
                return;
            }
        };

        let _ = event_tx.send(NetEvent::Status("Budowanie klienta Nym…".into()));
        let builder = match MixnetClientBuilder::new_with_default_storage(storage_paths).await {
            Ok(b) => b,
            Err(e) => {
                let _ = event_tx.send(NetEvent::Status(format!("Błąd klienta: {e}")));
                return;
            }
        };

        let disconnected = match builder.build() {
            Ok(c) => c,
            Err(e) => {
                let _ = event_tx.send(NetEvent::Status(format!("Błąd budowy: {e}")));
                return;
            }
        };

        let _ = event_tx.send(NetEvent::Status("Łączenie z mixnetem…".into()));
        let mut client = match disconnected.connect_to_mixnet().await {
            Ok(c) => c,
            Err(e) => {
                let _ = event_tx.send(NetEvent::Status(format!("Błąd połączenia: {e}")));
                return;
            }
        };

        let my_address = client.nym_address().to_string();
        let _ = event_tx.send(NetEvent::Address(my_address.clone()));
        let _ = event_tx.send(NetEvent::Status("Połączono z mixnetem".into()));

        loop {
            tokio::select! {
                Some(msg) = client.next() => {
                    if let Some(envelope) = Envelope::parse(&msg.message) {
                        let _ = crate::state::NET_BYTES_RECEIVED.fetch_add(
                            envelope.payload.len() as u64,
                            std::sync::atomic::Ordering::Relaxed,
                        );
                        let _ = event_tx.send(NetEvent::Incoming {
                            from: Some(envelope.from),
                            name: Some(envelope.name),
                            kind: envelope.kind,
                            payload: envelope.payload,
                            ts: Some(envelope.ts),
                        });
                    }
                }
                Some(cmd) = cmd_rx.recv() => {
                    match cmd {
                        NetCommand::Send { message_id, to, kind, payload, from_name } => {
                            let recipient = to.trim().parse::<Recipient>();
                            match recipient {
                                Ok(recipient) => {
                                    let bytes = Envelope::new(kind, &my_address, &from_name, payload)
                                        .to_bytes();
                                    let _ = crate::state::NET_BYTES_SENT.fetch_add(
                                        bytes.len() as u64,
                                        std::sync::atomic::Ordering::Relaxed,
                                    );
                                    match client.send_plain_message(recipient, bytes).await {
                                        Ok(()) => {
                                            let _ = event_tx.send(NetEvent::Sent(message_id));
                                        }
                                        Err(e) => {
                                            let _ = event_tx.send(NetEvent::Failed(
                                                message_id,
                                                format!("Mixnet: {e}"),
                                            ));
                                        }
                                    }
                                }
                                Err(_) => {
                                    let _ = event_tx.send(NetEvent::Failed(
                                        message_id,
                                        "Niepoprawny adres Nym".into(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(feature = "native")]
pub use native::run_nym_backend;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_roundtrip() {
        let env = Envelope::new(Kind::Mls, "nymt1abc", "Ola", vec![1, 2, 3, 255]);
        let parsed = Envelope::parse(&env.to_bytes()).unwrap();
        assert_eq!(parsed, env);
    }

    #[test]
    fn foreign_data_is_ignored() {
        assert!(Envelope::parse(b"zwykly tekst").is_none());
        assert!(Envelope::parse(&[]).is_none());
        assert!(Envelope::parse(br#"{"app":"soulschat","v":2}"#).is_none());
    }
}
