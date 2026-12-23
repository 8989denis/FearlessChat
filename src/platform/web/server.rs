//! Relay mixnetu dla wersji web.
//!
//! Przeglądarka nie może sama trzymać klienta Nym, więc ten mały serwer
//! (axum) robi to za nią i wystawia lokalne API:
//!
//! - `POST /api/send` – wyślij kopertę przez mixnet,
//! - `GET  /api/events` – strumień SSE z odebranymi kopertami i adresem,
//! - `GET  /api/address` – adres Nym relay-a,
//! - reszta ścieżek – zbudowana strona web (`--web-dir`).
//!
//! Wkompilowany tylko z feature "server" (i nigdy do wasm) - aplikacja
//! desktop/mobile ma własny mixnet i tego modułu nie używa.
//!
//! ```bash
//! cargo run --release --features server -- --relay --web-dir target/dx/FearlessChat/release/web/public
//! ```

use axum::extract::State as AxumState;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use futures::StreamExt;
use nym_sdk::mixnet::{MixnetClientBuilder, MixnetMessageSender, Recipient, StoragePaths};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc};
use tower_http::services::ServeDir;

/// Wersja binarnego formatu koperty (musi się zgadzać z aplikacją).
const ENVELOPE_VERSION: u8 = 2;

/// Rodzaje ładunku – te same co w aplikacji (postcard koduje numer wariantu,
/// więc wartości MUSZĄ być identyczne).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
enum Kind {
    Hello = 1,
    Welcome = 2,
    Mls = 3,
    Ping = 4,
    Invite = 5,
}

impl Kind {
    fn from_u8(value: u8) -> Option<Kind> {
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

/// Binarna koperta transportu – kopia z aplikacji (ten sam format postcard).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Envelope {
    v: u8,
    kind: Kind,
    from: String,
    name: String,
    ts: i64,
    payload: Vec<u8>,
}

impl Envelope {
    fn new(kind: Kind, from: &str, name: &str, payload: Vec<u8>) -> Self {
        Self {
            v: ENVELOPE_VERSION,
            kind,
            from: from.to_string(),
            name: name.to_string(),
            ts: chrono::Utc::now().timestamp(),
            payload,
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        postcard::to_allocvec(self).unwrap_or_default()
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        postcard::from_bytes(bytes).ok()
    }
}

/// Polecenie dla zadania mixnetu.
struct Outgoing {
    to: String,
    kind: Kind,
    payload: Vec<u8>,
    from_name: String,
}

#[derive(Clone)]
struct AppState {
    /// Odebrane koperty jako gotowe JSON-y do SSE.
    events: broadcast::Sender<String>,
    commands: mpsc::UnboundedSender<Outgoing>,
    address: Arc<std::sync::Mutex<String>>,
}

/// Żądanie z przeglądarki: ładunek w base64.
#[derive(Deserialize)]
struct SendRequest {
    to: String,
    kind: u8,
    payload: String,
    #[serde(default)]
    from_name: String,
}

/// Uruchamia relay (wywoływane z main przy `--relay`).
pub fn run() {
    let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("nie mogę uruchomić runtime: {error}");
            return;
        }
    };
    runtime.block_on(async_main());
}

async fn async_main() {
    let mut web_dir: Option<PathBuf> = None;
    let mut storage_dir: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--web-dir" => web_dir = args.next().map(PathBuf::from),
            "--storage" => storage_dir = args.next().map(PathBuf::from),
            other => {
                eprintln!("nieznany argument: {other}");
                std::process::exit(2);
            }
        }
    }
    let storage_dir = storage_dir.unwrap_or_else(|| PathBuf::from("relay-data"));

    let (events, _) = broadcast::channel::<String>(256);
    let (commands, cmd_rx) = mpsc::unbounded_channel::<Outgoing>();
    let address = Arc::new(std::sync::Mutex::new(String::new()));
    let state = AppState {
        events: events.clone(),
        commands,
        address: address.clone(),
    };

    // Mixnet działa w osobnym zadaniu – UI serwera nigdy na niego nie czeka.
    tokio::spawn(run_mixnet(storage_dir, cmd_rx, events, address));

    let mut app = Router::new()
        .route("/api/send", post(send))
        .route("/api/events", get(sse))
        .route("/api/address", get(get_address))
        .with_state(state);
    if let Some(dir) = web_dir {
        app = app.fallback_service(ServeDir::new(dir));
    }

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:8080").await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("nie mogę nasłuchiwać na 127.0.0.1:8080: {error}");
            return;
        }
    };
    println!("relay mixnetu: http://127.0.0.1:8080");
    let _ = axum::serve(listener, app).await;
}

async fn run_mixnet(
    storage_dir: PathBuf,
    mut cmd_rx: mpsc::UnboundedReceiver<Outgoing>,
    events: broadcast::Sender<String>,
    address: Arc<std::sync::Mutex<String>>,
) {
    if let Err(error) = std::fs::create_dir_all(&storage_dir) {
        eprintln!("katalog magazynu: {error}");
        return;
    }
    // Niespójna baza surbów po nagłym zamknięciu psuje start - zaczynamy czysto.
    for name in [
        "persistent_reply_store.sqlite",
        "persistent_reply_store.sqlite-wal",
        "persistent_reply_store.sqlite-shm",
    ] {
        let _ = std::fs::remove_file(storage_dir.join(name));
    }
    let Ok(paths) = StoragePaths::new_from_dir(&storage_dir) else {
        eprintln!("magazyn Nym nie dał się otworzyć");
        return;
    };
    let Ok(builder) = MixnetClientBuilder::new_with_default_storage(paths).await else {
        eprintln!("nie udało się zbudować klienta Nym");
        return;
    };
    let Ok(disconnected) = builder.build() else {
        eprintln!("nie udało się zbudować klienta Nym");
        return;
    };
    let Ok(mut client) = disconnected.connect_to_mixnet().await else {
        eprintln!("brak połączenia z mixnetem");
        return;
    };
    let my_address = client.nym_address().to_string();
    if let Ok(mut guard) = address.lock() {
        *guard = my_address.clone();
    }
    println!("adres relay-a: {my_address}");

    loop {
        tokio::select! {
            Some(message) = client.next() => {
                let Some(envelope) = Envelope::parse(&message.message) else {
                    continue;
                };
                let event = serde_json::json!({
                    "type": "incoming",
                    "from": envelope.from,
                    "name": envelope.name,
                    "kind": envelope.kind as u8,
                    "payload": STANDARD.encode(&envelope.payload),
                    "ts": envelope.ts,
                });
                let _ = events.send(event.to_string());
            }
            Some(outgoing) = cmd_rx.recv() => {
                let Ok(recipient) = outgoing.to.trim().parse::<Recipient>() else {
                    continue;
                };
                let bytes = Envelope::new(
                    outgoing.kind,
                    &my_address,
                    &outgoing.from_name,
                    outgoing.payload,
                )
                .to_bytes();
                let _ = client.send_plain_message(recipient, bytes).await;
            }
        }
    }
}

async fn get_address(AxumState(state): AxumState<AppState>) -> String {
    state
        .address
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

async fn send(AxumState(state): AxumState<AppState>, Json(request): Json<SendRequest>) -> &'static str {
    let Some(kind) = Kind::from_u8(request.kind) else {
        return "bad kind";
    };
    let Ok(payload) = STANDARD.decode(request.payload) else {
        return "bad payload";
    };
    let _ = state.commands.send(Outgoing {
        to: request.to,
        kind,
        payload,
        from_name: request.from_name,
    });
    "ok"
}

async fn sse(
    AxumState(state): AxumState<AppState>,
) -> Sse<impl futures::Stream<Item = Result<Event, Infallible>>> {
    let mut receiver = state.events.subscribe();
    // Adres od razu na starcie strumienia (może być jeszcze pusty).
    let address = state
        .address
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default();
    let first = Event::default().data(
        serde_json::json!({ "type": "address", "address": address }).to_string(),
    );
    let rest = async_stream::stream! {
        loop {
            match receiver.recv().await {
                Ok(data) => yield Ok(Event::default().data(data)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    };
    let stream = futures::stream::once(async move { Ok(first) }).chain(rest);
    Sse::new(stream).keep_alive(KeepAlive::default())
}
