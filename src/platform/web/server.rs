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

use axum::extract::{DefaultBodyLimit, State as AxumState};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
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
    /// Sekret tej sesji relay-a: bez niego API nie przyjmie żądania.
    token: String,
    web_dir: Option<PathBuf>,
}

/// Losowy token sesji (hex). Bez niego inne programy na komputerze nie mogą
/// podszyć się pod stronę i użyć mixnetu.
fn new_token() -> String {
    let mut bytes = [0u8; 16];
    if getrandom::fill(&mut bytes).is_err() {
        // Awaryjnie czas + pid; relay i tak słucha tylko na 127.0.0.1.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        bytes[..8].copy_from_slice(&(nanos as u64).to_le_bytes());
        bytes[8..12].copy_from_slice(&std::process::id().to_le_bytes());
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Żądanie musi mieć ciasteczko z tokenem, a Origin (jeśli jest) - lokalny.
fn authorized(headers: &HeaderMap, token: &str) -> bool {
    if let Some(origin) = headers.get(header::ORIGIN).and_then(|value| value.to_str().ok()) {
        let local = origin.starts_with("http://127.0.0.1:") || origin.starts_with("http://localhost:");
        if !local {
            return false;
        }
    }
    headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(|cookies| {
            cookies
                .split(';')
                .any(|part| part.trim() == format!("relay_token={token}"))
        })
        .unwrap_or(false)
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
        token: new_token(),
        web_dir: web_dir.clone(),
    };

    // Mixnet działa w osobnym zadaniu – UI serwera nigdy na niego nie czeka.
    tokio::spawn(run_mixnet(storage_dir, cmd_rx, events, address));

    let mut app: Router<AppState> = Router::new()
        .route("/api/send", post(send))
        .route("/api/events", get(sse))
        .route("/api/address", get(get_address))
        // Koperta grupy/pliku może być duża, ale bez przesady.
        .layer(DefaultBodyLimit::max(8 * 1024 * 1024));
    if let Some(dir) = web_dir {
        app = app
            .route("/", get(index))
            .route("/index.html", get(index))
            .fallback_service(ServeDir::new(dir));
    }
    let app = app.with_state(state);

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

/// Strona główna: przy okazji ustawia ciasteczko z tokenem sesji (HttpOnly),
/// którym autoryzują się późniejsze żądania API.
async fn index(AxumState(state): AxumState<AppState>) -> Response {
    let Some(dir) = &state.web_dir else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(html) = std::fs::read_to_string(dir.join("index.html")) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let cookie = format!(
        "relay_token={}; Path=/; HttpOnly; SameSite=Strict",
        state.token
    );
    (
        [
            (header::SET_COOKIE, cookie),
            (header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
        ],
        html,
    )
        .into_response()
}

async fn get_address(AxumState(state): AxumState<AppState>, headers: HeaderMap) -> Response {
    if !authorized(&headers, &state.token) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    state
        .address
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
        .into_response()
}

async fn send(
    AxumState(state): AxumState<AppState>,
    headers: HeaderMap,
    Json(request): Json<SendRequest>,
) -> Response {
    if !authorized(&headers, &state.token) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(kind) = Kind::from_u8(request.kind) else {
        return (StatusCode::BAD_REQUEST, "bad kind").into_response();
    };
    let Ok(payload) = STANDARD.decode(request.payload) else {
        return (StatusCode::BAD_REQUEST, "bad payload").into_response();
    };
    let _ = state.commands.send(Outgoing {
        to: request.to,
        kind,
        payload,
        from_name: request.from_name,
    });
    "ok".into_response()
}

async fn sse(
    AxumState(state): AxumState<AppState>,
    headers: HeaderMap,
) -> Response {
    if !authorized(&headers, &state.token) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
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
                Ok(data) => yield Ok::<_, Infallible>(Event::default().data(data)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    };
    let stream = futures::stream::once(async move { Ok(first) }).chain(rest);
    Sse::new(stream).keep_alive(KeepAlive::default()).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn kind_numbers_match_the_app_protocol() {
        for kind in [Kind::Hello, Kind::Welcome, Kind::Mls, Kind::Ping, Kind::Invite] {
            assert_eq!(Kind::from_u8(kind as u8), Some(kind));
        }
        assert_eq!(Kind::from_u8(0), None);
        assert_eq!(Kind::from_u8(6), None);
    }

    #[test]
    fn envelope_roundtrips_through_postcard() {
        let envelope = Envelope::new(Kind::Mls, "adres", "Denis", vec![1, 2, 3, 255]);
        let parsed = Envelope::parse(&envelope.to_bytes()).expect("koperta wraca z bajtów");
        assert_eq!(parsed, envelope);
        assert_eq!(parsed.v, ENVELOPE_VERSION);
    }

    #[test]
    fn envelope_rejects_garbage() {
        assert!(Envelope::parse(&[]).is_none());
        assert!(Envelope::parse(&[0xff; 32]).is_none());
    }

    #[test]
    fn tokens_are_unique_hex() {
        let a = new_token();
        let b = new_token();
        assert_eq!(a.len(), 32, "16 bajtów jako hex");
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    fn headers(origin: Option<&'static str>, cookie: Option<&'static str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, HeaderValue::from_static(origin));
        }
        if let Some(cookie) = cookie {
            headers.insert(header::COOKIE, HeaderValue::from_static(cookie));
        }
        headers
    }

    #[test]
    fn api_needs_the_session_cookie() {
        let token = "abc123";
        assert!(authorized(&headers(None, Some("relay_token=abc123")), token));
        assert!(!authorized(&headers(None, None), token));
        assert!(!authorized(&headers(None, Some("relay_token=wrong")), token));
        assert!(authorized(
            &headers(None, Some("a=1; relay_token=abc123; b=2")),
            token
        ));
    }

    #[test]
    fn api_rejects_foreign_origins() {
        let token = "abc123";
        let cookie = Some("relay_token=abc123");
        assert!(authorized(&headers(Some("http://127.0.0.1:8080"), cookie), token));
        assert!(authorized(&headers(Some("http://localhost:3000"), cookie), token));
        assert!(!authorized(&headers(Some("https://evil.example"), cookie), token));
        assert!(!authorized(
            &headers(Some("http://127.0.0.1.evil.example"), cookie),
            token
        ));
    }
}
