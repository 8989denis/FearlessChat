//! Model danych aplikacji. Wszystko, co użytkownik widzi, jest lokalne:
//! tożsamości, kontakty i historia rozmów. Format jest wersjonowany
//! (`schema`), żeby przyszłe migracje nie zgubiły danych.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use chrono::TimeZone;

pub type Id = String;

pub const SCHEMA: u32 = 1;

fn counter() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Krótki, lokalny identyfikator. Nie jest sekretem — to nie klucz kryptograficzny.
pub fn new_id(prefix: &str) -> Id {
    format!(
        "{prefix}-{:x}-{:x}",
        chrono::Utc::now().timestamp_millis() as u64,
        counter()
    )
}

/// Pseudolosowy seed gradientu awatara (nie jest kluczem).
pub fn avatar_seed() -> u64 {
    let t = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0) as u64;
    t ^ (counter().wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// Motyw interfejsu. Wartości są zapisywane w bazie, a CSS definiuje je
/// jako klasę `theme-<id>` na korzeniu aplikacji.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    DeepDark,
    Midnight,
    Ocean,
    Forest,
    Sunset,
    Light,
}

impl Theme {
    pub const ALL: &'static [Theme] = &[
        Theme::DeepDark,
        Theme::Midnight,
        Theme::Ocean,
        Theme::Forest,
        Theme::Sunset,
        Theme::Light,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            Theme::DeepDark => "deep-dark",
            Theme::Midnight => "midnight",
            Theme::Ocean => "ocean",
            Theme::Forest => "forest",
            Theme::Sunset => "sunset",
            Theme::Light => "light",
        }
    }

    pub fn name_key(&self) -> &'static str {
        match self {
            Theme::DeepDark => "theme-deep-dark",
            Theme::Midnight => "theme-midnight",
            Theme::Ocean => "theme-ocean",
            Theme::Forest => "theme-forest",
            Theme::Sunset => "theme-sunset",
            Theme::Light => "theme-light",
        }
    }
}

/// Status dostarczenia wiadomości.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Delivery {
    Pending,
    Sent,
    Failed,
    /// Tylko lokalna kopia — tryb web bez mixnetu.
    Local,
}

/// Usługi, które można włączyć w zakładce Odkrywaj. Włączona usługa zmienia
/// dolny pasek (własne ikony), a kliknięcie Odkrywaj wraca do huba.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Service {
    Dating,
    Social,
    Blog,
    News,
    Auctions,
    InPost,
}

impl Service {
    /// Kolejność w hubie: najpierw codzienne (rozmowy, ludzie, treści),
    /// potem handel i przesyłki.
    pub const ALL: &'static [Service] = &[
        Service::Dating,
        Service::Social,
        Service::Blog,
        Service::News,
        Service::Auctions,
        Service::InPost,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            Service::Dating => "dating",
            Service::Social => "social",
            Service::Blog => "blog",
            Service::News => "news",
            Service::Auctions => "auctions",
            Service::InPost => "inpost",
        }
    }

    pub fn name_key(&self) -> &'static str {
        match self {
            Service::Dating => "service-dating",
            Service::Social => "service-social",
            Service::Blog => "service-blog",
            Service::News => "service-news",
            Service::Auctions => "service-auctions",
            Service::InPost => "service-inpost",
        }
    }

    pub fn desc_key(&self) -> &'static str {
        match self {
            Service::Dating => "service-dating-desc",
            Service::Social => "service-social-desc",
            Service::Blog => "service-blog-desc",
            Service::News => "service-news-desc",
            Service::Auctions => "service-auctions-desc",
            Service::InPost => "service-inpost-desc",
        }
    }

    /// SVG icon name for the service (drawn by `components::icon`).
    pub fn icon_name(&self) -> &'static str {
        match self {
            Service::Dating => "heart",
            Service::Social => "feed",
            Service::Blog => "pen",
            Service::News => "news",
            Service::Auctions => "scale",
            Service::InPost => "package",
        }
    }

    /// Czy usługa ma już działającą funkcję (reszta to uczciwe „wkrótce”).
    pub fn ready(&self) -> bool {
        matches!(
            self,
            Service::Dating | Service::Social | Service::Blog | Service::News
        )
    }

    /// The service's own bottom-bar tabs: (SVG icon name, i18n key).
    pub fn tabs(&self) -> &'static [(&'static str, &'static str)] {
        match self {
            Service::Dating => &[
                ("heart", "svc-dating-deck"),
                ("star", "svc-dating-liked"),
                ("contacts", "svc-dating-people"),
                ("info", "svc-about"),
            ],
            Service::Social => &[("feed", "svc-social-feed"), ("info", "svc-about")],
            Service::Blog => &[("pen", "svc-blog-posts"), ("info", "svc-about")],
            Service::News => &[("news", "svc-news-feed"), ("info", "svc-about")],
            Service::Auctions => &[("scale", "svc-auctions-screen"), ("info", "svc-about")],
            Service::InPost => &[("package", "svc-inpost-screen"), ("info", "svc-about")],
        }
    }
}

/// Tożsamość użytkownika w aplikacji.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Identity {
    pub id: Id,
    pub name: String,
    pub surname: String,
    pub bio: String,
    pub seed: u64,
    /// W przyszłości: atestacja od issuera (mObywatel/eIDAS), nie samodzielna flaga.
    pub verified: bool,
    pub created_at: i64,
    /// Publiczny klucz podpisujący MLS — tożsamość kryptograficzna.
    #[serde(default)]
    pub mls_key: Vec<u8>,
    /// Migawka magazynu MLS tej tożsamości (surowe wpisy klucz→wartość).
    #[serde(default)]
    pub mls_storage: Vec<(Vec<u8>, Vec<u8>)>,
}

/// Contact type: separates ordinary contacts from groups and channels.
/// In-memory only: the database keeps the legacy `is_group`/`is_channel`
/// booleans, so adding this enum cannot invalidate existing databases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContactType {
    /// Ordinary one-to-one contact.
    #[default]
    Regular,
    /// MLS group: shared key, messages go to every member.
    Group,
    /// Broadcast channel: only the owner writes, everyone else subscribes.
    Channel,
}

/// Kontakt (osoba w liście czatów).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    pub id: Id,
    pub identity_id: Id,
    pub name: String,
    /// Adres Nym odbiorcy (albo zaproszenie `souls://...`).
    pub address: String,
    pub note: String,
    pub seed: u64,
    pub verified: bool,
    pub unread: u32,
    pub created_at: i64,
    /// Publiczny klucz MLS rozmówcy,poznany z jego KeyPackage.
    #[serde(default)]
    pub mls_peer_key: Vec<u8>,
    /// Ostatni KeyPackage rozmówcy. Potrzebny, żeby dołączyć go do grupy.
    #[serde(default)]
    pub mls_peer_package: Vec<u8>,
    /// Identyfikator grupy MLS w magazynie aktywnej tożsamości.
    #[serde(default)]
    pub mls_group_id: Vec<u8>,
    /// Czy wysłaliśmy już nasz KeyPackage (hello) i czekamy na odpowiedź.
    #[serde(default)]
    pub mls_hello_sent: bool,
    /// Ostatnie wysłane Welcome — można je wysłać ponownie.
    #[serde(default)]
    pub mls_welcome: Vec<u8>,
    /// Rozmowa ze sobą (notatki) — wiadomości nie opuszczają urządzenia.
    #[serde(default)]
    pub is_self: bool,
    /// Identyfikator tła czatu (pusty = domyślne).
    #[serde(default)]
    pub wallpaper: String,
    /// Group conversation (fan-out to members; each leg encrypted separately).
    /// Legacy: read from old databases, new code uses [`Contact::kind`].
    #[serde(default)]
    pub is_group: bool,
    /// Broadcast channel (like Telegram): subscribers see the content.
    /// Legacy: read from old databases, new code uses [`Contact::kind`].
    #[serde(default)]
    pub is_channel: bool,
    /// Wspólny klucz grupy/kanału - ten sam po obu stronach.
    #[serde(default)]
    pub group_key: String,
    /// Lokalne id kontaktów-członków grupy (do wysyłki Welcome).
    #[serde(default)]
    pub members: Vec<Id>,
    /// Adresy Nym członków grupy - znane każdemu członkowi, by mógł pisać.
    #[serde(default)]
    pub member_addresses: Vec<String>,
    /// Właściciel kanału (id kontaktu nadawcy); pusty = to ja.
    #[serde(default)]
    pub owner: String,
}

impl Contact {
    /// Effective contact type, derived from the stored flags.
    /// Kept as an enum so call sites never juggle two booleans.
    pub fn kind(&self) -> ContactType {
        if self.is_channel {
            ContactType::Channel
        } else if self.is_group {
            ContactType::Group
        } else {
            ContactType::Regular
        }
    }

    pub fn is_group(&self) -> bool {
        self.kind() == ContactType::Group
    }

    pub fn is_channel(&self) -> bool {
        self.kind() == ContactType::Channel
    }

    /// A group or a channel (a collective conversation).
    pub fn is_collective(&self) -> bool {
        matches!(self.kind(), ContactType::Group | ContactType::Channel)
    }

}

/// Załącznik plikowy w wiadomości (małe pliki — mixnet ma ograniczoną przepustowość).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub name: String,
    pub mime: String,
    pub data: Vec<u8>,
}

impl Attachment {
    /// Referencja do pliku na dysku: `(rozmiar, hash)` – patrz moduł `media`.
    /// Duże media nie siedzą w bazie, tylko w katalogu `media/`.
    pub fn external_ref(&self) -> Option<(u64, &str)> {
        let data = self.data.as_slice();
        if data.len() == 6 + 8 + 64 && data.starts_with(crate::media::MEDIA_MAGIC) {
            let size = u64::from_le_bytes(data[6..14].try_into().ok()?);
            let hash = std::str::from_utf8(&data[14..]).ok()?;
            Some((size, hash))
        } else {
            None
        }
    }

    /// Rzeczywisty rozmiar załącznika (bez wczytywania pliku z dysku).
    pub fn size_bytes(&self) -> u64 {
        self.external_ref()
            .map(|(size, _)| size)
            .unwrap_or(self.data.len() as u64)
    }

    pub fn size_label(&self) -> String {
        format_bytes(self.size_bytes())
    }
}

/// Grupa MLS powiązana z kontaktem.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MlsGroup {
    pub contact_id: Id,
    pub group_id: Vec<u8>,
    pub created_at: i64,
}

/// Zapisane dane wrażliwe tożsamości (nr dowodu, dane karty itp.) - base64.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SensitiveData {
    pub label: String, // np. "Dowód osobisty", "Karta płatnicza"
    pub data: Vec<u8>, // base64 encoded
}

/// Własny kolor akcentu (hex, np. "#ff8800"); pusty = kolor motywu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct WalletCard {
    pub label: String,
    pub data_base64: String,
}

/// Wiadomość story (tylko lokalna, wygasa w czasie).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryMessage {
    pub id: Id,
    pub contact_id: Id,
    pub body: String,
    pub ts: i64,
    /// Czas życia w sekundach (np. 86400 = 24h, 172800 = 48h, 604800 = 7d).
    pub ttl: u64,
}

/// Najdłuższy czas życia relacji przyjmowanej od obcego (7 dni).
pub const MAX_STORY_TTL: u64 = 7 * 24 * 60 * 60;
/// Zapas na zegar nadawcy (jego „teraz” może być z przodu).
const STORY_CLOCK_SKEW: i64 = 300;

/// Koniec życia relacji - bez przepełnienia `i64` (ts i ttl mogą przyjść
/// od obcego, a stare bazy mogły zapisać ogromne wartości).
fn story_expiry(story: &StoryMessage) -> i64 {
    story
        .ts
        .saturating_add(i64::try_from(story.ttl).unwrap_or(i64::MAX))
}

/// Wiadomość czatu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: Id,
    pub identity_id: Id,
    pub contact_id: Id,
    pub outgoing: bool,
    pub body: String,
    pub ts: i64,
    pub delivery: Delivery,
    /// Opcjonalny załącznik plikowy.
    #[serde(default)]
    pub attachment: Option<Attachment>,
    /// Grupa: członkowie, do których już wysłano tę wiadomość.
    #[serde(default)]
    pub sent_to: Vec<Id>,
}

impl Default for ChatMessage {
    fn default() -> Self {
        Self {
            id: new_id("msg"),
            identity_id: String::new(),
            contact_id: String::new(),
            outgoing: false,
            body: String::new(),
            ts: now(),
            delivery: Delivery::Pending,
            attachment: None,
            sent_to: Vec::new(),
        }
    }
}

/// Klucz porównania wiadomości przy imporcie (bez id i stanu dostarczenia).
type ImportKey = (Id, i64, bool, String, Option<(String, String, usize)>);

/// Serwer społeczności (jak w Discordzie): nazwa i kanały należące do niego.
/// Kanały to zwykłe kontakty-grupy/kanały MLS, więc każdy kanał ma własne
/// szyfrowanie i członków; serwer tylko je porządkuje.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunityServer {
    pub id: Id,
    pub identity_id: Id,
    pub name: String,
    pub channels: Vec<Id>,
    pub created_at: i64,
}

/// Cache zdekodowanego `State::ext`. Nie jest częścią danych: nie trafia do
/// bazy (`serde(skip)`) i nie wpływa na porównanie stanów (`PartialEq`).
#[derive(Clone, Debug, Default)]
pub struct ExtCache(std::sync::OnceLock<std::sync::Arc<Extensions>>);

impl PartialEq for ExtCache {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl ExtCache {
    fn get(&self, ext: &[u8]) -> &Extensions {
        self.0
            .get_or_init(|| std::sync::Arc::new(rmp_serde::from_slice(ext).unwrap_or_default()))
            .as_ref()
    }
}

/// Stan aplikacji.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub schema: u32,
    pub identities: Vec<Identity>,
    pub active_identity: Option<Id>,
    pub contacts: Vec<Contact>,
    pub messages: Vec<ChatMessage>,
    /// Adres mixnetu tego urządzenia (nie jest per-tożsamość).
    pub mixnet_address: Option<String>,
    /// Polubienia w podglądzie Iskry (tylko lokalnie, oznaczone jako demo).
    pub liked_demo: Vec<String>,
    /// Wybrany motyw interfejsu.
    #[serde(default)]
    pub theme: Theme,
    /// Wybrany język (np. "pl-PL"); `None` = język systemowy.
    #[serde(default)]
    pub language: Option<String>,
    /// Usługi włączone w hubie Odkrywaj.
    #[serde(default)]
    pub enabled_services: Vec<Service>,
    /// Własny kolor akcentu (hex, np. "#ff8800"); pusty = kolor motywu.
    #[serde(default)]
    pub accent: String,
    /// Zablokowane profile w podglądzie Iskry (nie wracają w talii).
    #[serde(default)]
    pub blocked_demo: Vec<String>,
    /// Historie story (tylko lokalne, po czasie znikają).
    #[serde(default)]
    pub story_messages: Vec<StoryMessage>,
    /// Grupy MLS powiązane z kontaktami.
    #[serde(default)]
    pub ml_groups: Vec<MlsGroup>,
    /// Portfel: zapisane karty płatnicze (zaszyfrowane).
    #[serde(default)]
    pub wallet_cards: Vec<WalletCard>,
    /// Zaszyfrowane dane wrażliwe tożsamości.
    #[serde(default)]
    pub sensitive_data: Vec<SensitiveData>,
    /// Blokuj GIF-y od obcych (ochrona przed atakami przez media).
    #[serde(default)]
    pub block_gifs: bool,
    /// Ogranicz animacje (oszczędzanie baterii).
    #[serde(default)]
    pub reduce_motion: bool,
    /// Kompaktowy układ (więcej treści na ekranie).
    #[serde(default)]
    pub compact: bool,
    /// Skala czcionki w procentach (90, 100, 110, 125).
    #[serde(default)]
    pub font_scale: u8,
    /// Serwery społeczności i ich kanały.
    #[serde(default)]
    pub servers: Vec<CommunityServer>,
    /// Rozszerzenia stanu (MessagePack) – patrz [`Extensions`]. Na końcu
    /// struktury celowo: brak tego pola w starej bazie czyta się jako puste.
    /// Zmieniaj przez [`State::set_extensions`] - pole ma towarzyszący cache.
    #[serde(default)]
    pub ext: Vec<u8>,
    /// Cache zdekodowanego `ext` - tylko w pamięci, nigdy w bazie.
    #[serde(skip)]
    pub ext_cache: ExtCache,
}

/// Rozszerzenia stanu, których nie da się dopisać wprost do struktur Postcard
/// (format jest bez samoopisu – nowe pole w środku zepsułoby stare bazy).
/// Trzymamy je jako MessagePack w [`State::ext`]: MessagePack jest
/// samoopisujący, więc kolejne pola dokładamy z `#[serde(default)]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Extensions {
    /// id wiadomości → informacja o cytowanej wiadomości.
    #[serde(default)]
    pub replies: std::collections::HashMap<Id, ReplyInfo>,
    /// id wiadomości → czas edycji (znacznik „edytowano”).
    #[serde(default)]
    pub edited: std::collections::HashMap<Id, i64>,
    /// Czy Enter wysyła wiadomość (None = domyślnie zależnie od platformy).
    #[serde(default)]
    pub enter_sends: Option<bool>,
    /// Czytanie wiadomości na głos (osoby niewidome).
    #[serde(default)]
    pub read_aloud: Option<bool>,
    /// Wysoki kontrast.
    #[serde(default)]
    pub high_contrast: Option<bool>,
    /// Większe cele dotykowe.
    #[serde(default)]
    pub large_targets: Option<bool>,
    /// Blokada zrzutów ekranu (FLAG_SECURE); None = włączona.
    #[serde(default)]
    pub secure_screen: Option<bool>,
    /// Powiadomienia o nowych wiadomościach; None = włączone.
    #[serde(default)]
    pub notifications: Option<bool>,
    /// Globalne wyłączenie kompresji (wszystkie pliki). None = false.
    #[serde(default)]
    pub compression_global_off: Option<bool>,
    /// Kompresja obrazów włączona. None = true.
    #[serde(default)]
    pub image_compression_enabled: Option<bool>,
    /// Profil kompresji obrazów: "lossless_webp" | "webp80" | "avif". None = lossless_webp.
    #[serde(default)]
    pub image_compression_profile: Option<String>,
    /// Kompresja wideo włączona (ustawienie; kompresja wideo może być niedostępna). None = true.
    #[serde(default)]
    pub video_compression_enabled: Option<bool>,
    /// Profil wideo: "quality" | "balanced" | "savings". None = balanced.
    #[serde(default)]
    pub video_compression_profile: Option<String>,
    /// Kompresja innych plików (tekst/kod) włączona. None = true.
    #[serde(default)]
    pub other_compression_enabled: Option<bool>,
    /// Profil innych plików: "zstd" | "off". None = zstd.
    #[serde(default)]
    pub other_compression_profile: Option<String>,
    /// Legacy: stare pole kompresji obrazów ("off", "webp_lossless", "auto").
    #[serde(default)]
    pub image_compression: Option<String>,
    /// Kompresja avatara profilowego do WebP lossless. None = true.
    #[serde(default)]
    pub avatar_compression_enabled: Option<bool>,
    /// Materiał powierzchni: None = obecny, "matte" = matowy, "glass" = liquid glass.
    #[serde(default)]
    pub material: Option<String>,
    /// Zaproszenia do grup/kanałów czekające na decyzję.
    #[serde(default)]
    pub invites: Vec<GroupInvite>,
    /// Znikające wiadomości: id kontaktu → czas życia w sekundach.
    #[serde(default)]
    pub disappearing: std::collections::HashMap<Id, u64>,
    /// Zablokowane kontakty - ich wiadomości są odrzucane.
    #[serde(default)]
    pub blocked: Vec<Id>,
    /// Skrót PIN-u blokady aplikacji (None = brak blokady).
    #[serde(default)]
    pub app_pin: Option<String>,
    /// Długość PIN-u (None = brak PIN-u; potrzebna, by nie liczyć KDF
    /// przy każdym wciśnięciu w sztyfie PIN-u).
    #[serde(default)]
    pub app_pin_len: Option<usize>,
    /// Automatyczna blokada po bezczynności w sekundach (None/0 = nigdy).
    #[serde(default)]
    pub auto_lock_secs: Option<u64>,
    /// Ostatnia aktywność od kontaktu (sekundy) - podstawa statusu online.
    /// Extensions to nazwana mapa MessagePack z `serde(default)` na każdym
    /// polu, więc dodanie kolejnego pola nie psuje odczytu starszych baz.
    #[serde(default)]
    pub presence: std::collections::HashMap<Id, i64>,
    /// Obejrzane relacje (story): obwódka przygasa po obejrzeniu.
    #[serde(default)]
    pub seen_stories: Vec<Id>,
    /// Avatary tożsamości (id tożsamości -> data URL). Trzymane w extensions,
    /// bo dodanie pola do Identity zepsułoby postcardowy format bazy.
    #[serde(default)]
    pub identity_avatars: std::collections::HashMap<Id, String>,
}

/// Zaproszenie do grupy albo kanału: przychodzi mixnetem, czeka w
/// powiadomieniach, aż użytkownik je przyjmie albo odrzuci.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupInvite {
    pub id: Id,
    /// Nazwa grupy u nadawcy (do informacji).
    pub group_id: Id,
    pub name: String,
    pub channel: bool,
    /// Wspólny klucz grupy (rozpoznaje grupę w wiadomościach).
    pub key: String,
    /// Adresy członków - grupa od razu wie, dokąd pisać.
    pub addresses: Vec<String>,
    pub from_name: String,
    /// Welcome MLS (base64) - dołączenie po zaakceptowaniu.
    pub welcome: String,
}

/// Domyślne zachowanie Enter: na komputerze wysyła, na telefonie robi nową
/// linię (klawiatura ekranowa ma osobny przycisk wysyłania).
pub fn enter_sends_default() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios"))
}

/// Efektywny tryb kompresji obrazów z ustawień.
pub fn image_compression_mode(ext: &Extensions) -> String {
    if ext.compression_global_off.unwrap_or(false) {
        return "off".to_string();
    }
    if !ext.image_compression_enabled.unwrap_or(true) {
        return "off".to_string();
    }
    if let Some(old) = ext.image_compression.as_deref() {
        if ext.image_compression_profile.is_none() {
            return match old {
                "off" => "off",
                "auto" => "auto",
                _ => "webp_lossless",
            }
            .to_string();
        }
    }
    match ext.image_compression_profile.as_deref().unwrap_or("lossless_webp") {
        "avif" => "auto".to_string(),
        "webp80" => "webp80".to_string(),
        "off" => "off".to_string(),
        _ => "webp_lossless".to_string(),
    }
}

/// Co wiadomość cytuje – do wyświetlenia bloku odpowiedzi nad treścią.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReplyInfo {
    /// Id cytowanej wiadomości.
    pub to: Id,
    /// Nazwa nadawcy cytowanej wiadomości.
    pub name: String,
    /// Skrót cytowanej treści.
    pub snippet: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            identities: Vec::new(),
            active_identity: None,
            contacts: Vec::new(),
            messages: Vec::new(),
            mixnet_address: None,
            liked_demo: Vec::new(),
            theme: Theme::default(),
            language: None,
            enabled_services: Vec::new(),
            accent: String::new(),
            blocked_demo: Vec::new(),
            story_messages: Vec::new(),
            ml_groups: Vec::new(),
            wallet_cards: Vec::new(),
            sensitive_data: Vec::new(),
            block_gifs: false,
            reduce_motion: false,
            compact: false,
            font_scale: 100,
            servers: Vec::new(),
            ext: Vec::new(),
            ext_cache: ExtCache::default(),
        }
    }
}

impl State {
    /// Rozszerzenia stanu; uszkodzony blob traktujemy jako puste.
    pub fn extensions(&self) -> Extensions {
        self.extensions_ref().clone()
    }

    /// Rozszerzenia bez kopiowania: `ext` dekodujemy najwyżej raz na stan.
    pub fn extensions_ref(&self) -> &Extensions {
        self.ext_cache.get(&self.ext)
    }

    pub fn set_extensions(&mut self, extensions: &Extensions) {
        match rmp_serde::to_vec_named(extensions) {
            Ok(bytes) => {
                self.ext = bytes;
                // Świeżo zakodowane dane od razu w cache - bez ponownego parsowania.
                self.ext_cache = ExtCache(std::sync::OnceLock::from(std::sync::Arc::new(
                    extensions.clone(),
                )));
            }
            Err(_) => {
                self.ext.clear();
                self.ext_cache = ExtCache::default();
            }
        }
    }

    /// Zapisuje informację, że wiadomość `message_id` jest odpowiedzią na inną.
    pub fn set_reply(&mut self, message_id: &str, reply: ReplyInfo) {
        let mut extensions = self.extensions();
        extensions.replies.insert(message_id.to_string(), reply);
        self.set_extensions(&extensions);
    }

    /// Edytuje treść wiadomości i oznacza ją jako edytowaną.
    pub fn edit_message(&mut self, message_id: &str, body: &str) -> bool {
        let Some(message) = self.messages.iter_mut().find(|m| m.id == message_id) else {
            return false;
        };
        message.body = body.to_string();
        let mut extensions = self.extensions();
        extensions.edited.insert(message_id.to_string(), now());
        self.set_extensions(&extensions);
        true
    }

    pub fn active_identity(&self) -> Option<&Identity> {
        self.active_identity
            .as_ref()
            .and_then(|id| self.identities.iter().find(|i| &i.id == id))
            .or_else(|| self.identities.first())
    }

    pub fn active_identity_id(&self) -> Option<&Id> {
        self.active_identity().map(|i| &i.id)
    }

    pub fn contacts_for(&self, identity_id: &str) -> Vec<&Contact> {
        // Jedno przejście po wiadomościach zamiast skanowania ich dla każdego
        // kontaktu osobno (O(C x M) → O(C + M)).
        let mut latest: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::new();
        for message in &self.messages {
            let entry = latest
                .entry(message.contact_id.as_str())
                .or_insert(message.ts);
            *entry = (*entry).max(message.ts);
        }
        let mut list: Vec<&Contact> = self
            .contacts
            .iter()
            .filter(|c| c.identity_id == identity_id)
            .collect();
        list.sort_by_key(|c| {
            std::cmp::Reverse(latest.get(c.id.as_str()).copied().unwrap_or(0))
        });
        list
    }

    pub fn contact(&self, id: &str) -> Option<&Contact> {
        self.contacts.iter().find(|c| c.id == id)
    }

    pub fn messages_for(&self, contact_id: &str) -> Vec<&ChatMessage> {
        let mut list: Vec<&ChatMessage> = self
            .messages
            .iter()
            .filter(|m| m.contact_id == contact_id)
            .collect();
        list.sort_by_key(|m| m.ts);
        list
    }

    pub fn add_identity(&mut self, name: &str) -> Id {
        let identity = Identity {
            id: new_id("id"),
            name: name.trim().to_string(),
            surname: String::new(),
            bio: String::new(),
            seed: avatar_seed(),
            verified: false,
            created_at: now(),
            mls_key: Vec::new(),
            mls_storage: Vec::new(),
        };
        let id = identity.id.clone();
        self.identities.push(identity);
        self.active_identity = Some(id.clone());
        self.ensure_self_contact(&id);
        id
    }

    /// Kontakt „tylko ty” (notatki do siebie) dla tożsamości. Wiadomości w nim
    /// nie opuszczają urządzenia. Tworzony automatycznie, jeśli nie istnieje.
    pub fn ensure_self_contact(&mut self, identity_id: &str) -> Id {
        // Stare bazy mogły zapisać notatnik bez flagi `is_self`: rozpoznajemy go
        // po pustym adresie (grupy i kanały mają własne flagi, więc ich nie ruszamy).
        if let Some(contact) = self
            .contacts
            .iter_mut()
            .find(|c| {
                c.identity_id == identity_id
                    && (c.is_self
                        || (c.address.is_empty() && !c.is_collective()))
            })
        {
            contact.is_self = true;
            // Stare bazy trzymały „✎ imię” - ołówek zbędny.
            if let Some(stripped) = contact.name.strip_prefix("✎ ") {
                contact.name = stripped.to_string();
            }
            return contact.id.clone();
        }
        let name = self
            .identities
            .iter()
            .find(|i| i.id == identity_id)
            .map(|i| i.name.clone())
            .unwrap_or_else(|| "Me".to_string());
        let contact = Contact {
            id: new_id("ct"),
            identity_id: identity_id.to_string(),
            name,
            address: String::new(),
            note: String::new(),
            seed: avatar_seed(),
            verified: false,
            unread: 0,
            created_at: now(),
            mls_peer_key: Vec::new(),
            mls_peer_package: Vec::new(),
            mls_group_id: Vec::new(),
            mls_hello_sent: false,
            mls_welcome: Vec::new(),
            is_self: true,
            wallpaper: String::new(),
            is_group: false,
            is_channel: false,
            group_key: String::new(),
            members: Vec::new(),
            member_addresses: Vec::new(),
            owner: String::new(),
        };
        let id = contact.id.clone();
        self.contacts.push(contact);
        id
    }

    /// Tworzy lokalną grupę albo kanał nadawczy z wybranymi członkami.
    /// Wiadomości są rozsyłane do każdego członka osobnym szyfrowanym odcinkiem.
    pub fn create_group_contact(
        &mut self,
        identity_id: &str,
        name: &str,
        members: Vec<Id>,
        member_addresses: Vec<String>,
        channel: bool,
    ) -> Id {
        let contact = Contact {
            id: new_id("ct"),
            identity_id: identity_id.to_string(),
            name: name.trim().to_string(),
            address: String::new(),
            note: String::new(),
            seed: avatar_seed(),
            verified: false,
            unread: 0,
            created_at: now(),
            mls_peer_key: Vec::new(),
            mls_peer_package: Vec::new(),
            mls_group_id: Vec::new(),
            mls_hello_sent: false,
            mls_welcome: Vec::new(),
            is_self: false,
            wallpaper: String::new(),
            is_group: !channel,
            is_channel: channel,
            group_key: new_id("grp"),
            members,
            member_addresses,
            owner: String::new(),
        };
        let id = contact.id.clone();
        self.contacts.push(contact);
        id
    }

    /// Znajduje grupę/kanał po wspólnym kluczu (dla odebranych wiadomości).
    pub fn group_by_key(&self, identity_id: &str, key: &str) -> Option<&Contact> {
        self.contacts.iter().find(|c| {
            c.identity_id == identity_id && c.is_collective() && c.group_key == key
        })
    }

    /// Dodaj wiadomość story z TTL (czas życia w sekundach).
    /// Story znika po upływie ttl sekund od wysłania. Zwraca id relacji.
    pub fn add_story_message(&mut self, contact_id: &str, body: &str, ttl: u64) -> Id {
        let story = StoryMessage {
            id: new_id("story"),
            contact_id: contact_id.to_string(),
            body: body.trim().to_string(),
            ts: now(),
            ttl,
        };
        let story_id = story.id.clone();
        self.add_message(contact_id, contact_id, body, false, Delivery::Sent, None);
        self.story_messages.push(story);
        story_id
    }

    /// Zapisuje relację odebraną od kontaktu (bez duplikatów - po id nadawcy).
    /// Czas i TTL pochodzą od obcego: obcinamy je do sensownych granic, żeby
    /// wygaśnięcie nie mogło się przepełnić ani zawiesić.
    pub fn add_received_story(&mut self, contact_id: &str, id: &str, body: &str, ts: i64, ttl: u64) {
        if self.story_messages.iter().any(|s| s.id == id) {
            return;
        }
        let ts = ts.clamp(0, now().saturating_add(STORY_CLOCK_SKEW).max(0));
        let ttl = ttl.min(MAX_STORY_TTL);
        self.story_messages.push(StoryMessage {
            id: id.to_string(),
            contact_id: contact_id.to_string(),
            body: body.to_string(),
            ts,
            ttl,
        });
    }

    /// Usuń wygasłe historie story (wywoływane periodycznie).
    pub fn cleanup_expired_stories(&mut self, now: i64) {
        self.story_messages.retain(|s| story_expiry(s) > now);
    }





    /// Czy kontakt należy do grupy MLS.
    pub fn has_group(&self, contact_id: &str) -> bool {
        self.ml_groups.iter().any(|g| g.contact_id == contact_id)
    }

    /// Edytuj tożsamość - zmień nazwisko i bio.
    pub fn edit_identity(&mut self, id: &str, name: &str, surname: &str, bio: &str) {
        if let Some(identity) = self.identities.iter_mut().find(|i| i.id == id) {
            identity.name = name.trim().to_string();
            identity.surname = surname.trim().to_string();
            identity.bio = bio.trim().to_string();
        }
    }

    /// Dodawaj wrażliwe dane do tożsamości (base64).
    #[allow(dead_code)]
    pub fn add_sensitive_data(&mut self, label: &str, data: Vec<u8>) {
        self.sensitive_data.push(SensitiveData {
            label: label.to_string(),
            data,
        });
    }

    /// Usuń wrażliwe dane po etykiecie.
    #[allow(dead_code)]
    pub fn remove_sensitive_data(&mut self, label: &str) {
        self.sensitive_data.retain(|d| d.label != label);
    }



    /// Wiadomości wychodzące, które czekają na ustanowienie E2EE albo wysyłkę.
    pub fn pending_for(&self, contact_id: &str) -> Vec<&ChatMessage> {
        self.messages
            .iter()
            .filter(|m| m.contact_id == contact_id && m.outgoing && m.delivery == Delivery::Pending)
            .collect()
    }

    /// Zmień stan dostarczenia wiadomości.
    pub fn set_delivery(&mut self, message_id: &str, delivery: Delivery) {
        if let Some(message) = self.messages.iter_mut().find(|m| m.id == message_id) {
            message.delivery = delivery;
        }
    }

    /// Treść wiadomości.
    pub fn add_message(
        &mut self,
        identity_id: &str,
        contact_id: &str,
        body: &str,
        outgoing: bool,
        delivery: Delivery,
        ts: Option<i64>,
    ) -> Id {
        let message = ChatMessage {
            id: new_id("msg"),
            identity_id: identity_id.to_string(),
            contact_id: contact_id.to_string(),
            outgoing,
            body: body.trim().to_string(),
            ts: ts.unwrap_or_else(now),
            delivery,
            attachment: None,
            sent_to: Vec::new(),
        };
        let id = message.id.clone();
        self.messages.push(message);
        id
    }

    /// Tworzy nowy kontakt.
    pub fn create_contact(
        &mut self,
        identity_id: &str,
        name: &str,
        address: &str,
        note: &str,
    ) -> Result<Id, &'static str> {
        let address = clean_invite(address);
        if address.len() < 16 || address.chars().any(char::is_whitespace) {
            return Err("invalid-address");
        }
        if self
            .contacts
            .iter()
            .any(|c| c.identity_id == identity_id && c.address == address)
        {
            return Err("duplicate");
        }
        let contact = Contact {
            id: new_id("ct"),
            identity_id: identity_id.to_string(),
            name: name.trim().to_string(),
            address,
            note: note.trim().to_string(),
            seed: avatar_seed(),
            verified: false,
            unread: 0,
            created_at: now(),
            mls_peer_key: Vec::new(),
            mls_peer_package: Vec::new(),
            mls_group_id: Vec::new(),
            mls_hello_sent: false,
            mls_welcome: Vec::new(),
            is_self: false,
            wallpaper: String::new(),
            is_group: false,
            is_channel: false,
            group_key: String::new(),
            members: Vec::new(),
            member_addresses: Vec::new(),
            owner: String::new(),
        };
        let id = contact.id.clone();
        self.contacts.push(contact);
        Ok(id)
    }

    /// Odbieranie wiadomości od kontaktu.
    pub fn receive_from_contact(&mut self, contact_id: &str, text: &str, ts: Option<i64>) -> Id {
        let identity_id = self
            .contacts
            .iter()
            .find(|c| c.id == contact_id)
            .map(|c| c.identity_id.clone())
            .unwrap_or_default();
        let id = self.add_message(&identity_id, contact_id, text, false, Delivery::Sent, ts);
        if let Some(c) = self.contacts.iter_mut().find(|c| c.id == contact_id) {
            c.unread = c.unread.saturating_add(1);
        }
        id
    }

    /// Oznacz rozmowę jako przeczytaną./// Oznacz rozmowę jako przeczytaną.
    /// Ktoś jest „online”, gdy dawał znać życia w ostatnich 5 minutach.
    pub fn is_online_contact(&self, contact_id: &str) -> bool {
        let presence = &self.extensions_ref().presence;
        self.contacts
            .iter()
            .find(|c| c.id == contact_id)
            .map(|c| is_online(c, presence))
            .unwrap_or(false)
    }

    /// Zapisuje ostatnią aktywność kontaktu (przy odbiorze czegokolwiek).
    pub fn touch_contact(&mut self, contact_id: &str, ts: i64) {
        let mut extensions = self.extensions();
        let entry = extensions
            .presence
            .entry(contact_id.to_string())
            .or_insert(ts);
        *entry = (*entry).max(ts);
        self.set_extensions(&extensions);
    }

    pub fn mark_read(&mut self, contact_id: &str) {
        if let Some(contact) = self.contacts.iter_mut().find(|c| c.id == contact_id) {
            contact.unread = 0;
        }
    }

    /// Odbieranie załącznika od kontaktu.
    pub fn receive_attachment_from_contact(
        &mut self,
        contact_id: &str,
        attachment: Attachment,
        ts: Option<i64>,
    ) -> Id {
        let identity_id = self
            .contacts
            .iter()
            .find(|c| c.id == contact_id)
            .map(|c| c.identity_id.clone())
            .unwrap_or_default();
        let name = attachment.name.clone();
        let id = self.add_file_message(
            &identity_id,
            contact_id,
            &name,
            false,
            Delivery::Sent,
            attachment,
            ts,
        );
        if let Some(c) = self.contacts.iter_mut().find(|c| c.id == contact_id) {
            c.unread = c.unread.saturating_add(1);
        }
        id
    }

    /// Add a file message.
    #[allow(clippy::too_many_arguments)]
    pub fn add_file_message(
        &mut self,
        identity_id: &str,
        contact_id: &str,
        body: &str,
        outgoing: bool,
        delivery: Delivery,
        attachment: Attachment,
        ts: Option<i64>,
    ) -> Id {
        let message_id = self.add_message(identity_id, contact_id, body, outgoing, delivery, ts);
        if let Some(message) = self.messages.iter_mut().find(|m| m.id == message_id) {
            message.attachment = Some(attachment);
        }
        message_id
    }

    /// Usuń kontakt i jego historię wiadomości - razem ze wszystkimi
    /// odniesieniami (grupy MLS, kanały serwerów, rozszerzenia).
    pub fn remove_contact(&mut self, contact_id: &str) {
        let removed_messages: Vec<Id> = self
            .messages
            .iter()
            .filter(|m| m.contact_id == contact_id)
            .map(|m| m.id.clone())
            .collect();
        self.contacts.retain(|c| c.id != contact_id);
        self.messages.retain(|m| m.contact_id != contact_id);
        // Pozostałe wiadomości nie mogą wskazywać usuniętej osoby.
        for message in &mut self.messages {
            message.sent_to.retain(|id| id.as_str() != contact_id);
        }
        self.story_messages.retain(|s| s.contact_id != contact_id);
        self.ml_groups.retain(|g| g.contact_id != contact_id);
        for server in &mut self.servers {
            server.channels.retain(|id| id.as_str() != contact_id);
        }
        for contact in &mut self.contacts {
            contact.members.retain(|id| id.as_str() != contact_id);
            if contact.owner == contact_id {
                contact.owner.clear();
            }
        }
        let mut extensions = self.extensions();
        for message_id in &removed_messages {
            extensions.replies.remove(message_id);
            extensions.edited.remove(message_id);
        }
        extensions.presence.remove(contact_id);
        extensions.disappearing.remove(contact_id);
        extensions.blocked.retain(|id| id.as_str() != contact_id);
        self.set_extensions(&extensions);
    }

    /// Statystyki wszystkich rozmów w jednym przebiegu:
    /// id kontaktu → (liczba wiadomości, bajty treści + załączników).
    pub fn chat_stats_all(&self) -> std::collections::HashMap<&str, (usize, u64)> {
        let mut stats: std::collections::HashMap<&str, (usize, u64)> =
            std::collections::HashMap::new();
        for message in &self.messages {
            let entry = stats.entry(message.contact_id.as_str()).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += message.body.len() as u64;
            if let Some(attachment) = &message.attachment {
                entry.1 += attachment.size_bytes();
                entry.1 += attachment.name.len() as u64;
            }
        }
        stats
    }

    /// Usuwa tożsamość razem z jej kontaktami, wiadomościami, serwerami
    /// i historiami. Jeśli była aktywna, aktywną zostaje pierwsza pozostała.
    pub fn remove_identity(&mut self, identity_id: &str) {
        let contact_ids: Vec<Id> = self
            .contacts
            .iter()
            .filter(|c| c.identity_id == identity_id)
            .map(|c| c.id.clone())
            .collect();
        // Kontakty czyścimy dokładnie tak samo jak pojedyncze usunięcie.
        for contact_id in contact_ids {
            self.remove_contact(&contact_id);
        }
        self.servers.retain(|s| s.identity_id != identity_id);
        self.identities.retain(|i| i.id != identity_id);
        if self.active_identity.as_deref() == Some(identity_id) {
            self.active_identity = self.identities.first().map(|i| i.id.clone());
        }
    }

    /// Scalenie importu: wybrane kontakty i ich wiadomości dostają nowe id,
    /// żeby nie nadpisać bieżących danych. Ten sam adres (albo klucz grupy) =
    /// dołącz do istniejącej rozmowy, a powtórzony import nie dubluje historii.
    pub fn merge_import(&mut self, imported: State, selected: &[Id], target_identity: &str) {
        use std::collections::HashMap;

        // 1) Mapowanie id z importu → id w bieżącym stanie. Grupy i kanały
        //    mają pusty adres, więc rozpoznajemy je po wspólnym kluczu.
        let mut id_map: HashMap<Id, Id> = HashMap::new();
        let mut created: Vec<Id> = Vec::new();
        for contact in imported.contacts.iter().filter(|c| selected.contains(&c.id)) {
            // Rozmowa „ze sobą” jest lokalna dla urządzenia - nie importujemy jej.
            if contact.is_self
                || (contact.address.is_empty() && !contact.is_group && !contact.is_channel)
            {
                continue;
            }
            let existing = self
                .contacts
                .iter()
                .find(|c| {
                    c.identity_id == target_identity
                        && if !contact.group_key.is_empty() {
                            c.group_key == contact.group_key
                        } else if contact.is_group || contact.is_channel {
                            // Stare grupy bez klucza: ten sam typ i nazwa.
                            c.address.is_empty()
                                && c.is_group == contact.is_group
                                && c.is_channel == contact.is_channel
                                && c.name == contact.name
                        } else {
                            !c.address.is_empty() && c.address == contact.address
                        }
                })
                .map(|c| c.id.clone());
            let target_id = match existing {
                Some(id) => id,
                None => {
                    let mut fresh = contact.clone();
                    fresh.id = new_id("ct");
                    fresh.identity_id = target_identity.to_string();
                    // Klucze MLS/uruchomienia nie przechodzą między urządzeniami.
                    fresh.mls_group_id = Vec::new();
                    fresh.mls_peer_key = Vec::new();
                    fresh.mls_peer_package = Vec::new();
                    fresh.mls_welcome = Vec::new();
                    fresh.mls_hello_sent = false;
                    let id = fresh.id.clone();
                    self.contacts.push(fresh);
                    created.push(id.clone());
                    id
                }
            };
            id_map.insert(contact.id.clone(), target_id);
        }
        // Skład nowo utworzonych grup wskazywał id z importu - mapujemy je.
        for contact_id in &created {
            if let Some(contact) = self.contacts.iter_mut().find(|c| &c.id == contact_id) {
                let members: Vec<Id> = contact
                    .members
                    .iter()
                    .filter_map(|id| id_map.get(id).cloned())
                    .collect();
                contact.members = members;
            }
        }

        // 2) Licznik istniejących wiadomości: powtórzony import tego samego
        //    eksportu niczego nie dubluje (ten sam kontakt, czas, kierunek,
        //    treść i załącznik).
        let mut existing: HashMap<ImportKey, usize> = HashMap::new();
        for message in &self.messages {
            *existing.entry(Self::import_key(message)).or_insert(0) += 1;
        }
        let mut additions: Vec<ChatMessage> = Vec::new();
        let mut unread: HashMap<Id, u32> = HashMap::new();
        for contact in imported.contacts.iter().filter(|c| selected.contains(&c.id)) {
            let Some(target_id) = id_map.get(&contact.id).cloned() else {
                continue;
            };
            let mut added = 0u32;
            for message in imported.messages.iter().filter(|m| m.contact_id == contact.id) {
                let mut copy = message.clone();
                copy.contact_id = target_id.clone();
                copy.identity_id = target_identity.to_string();
                // sent_to wskazuje kontakty z importu - przenosimy na lokalne id.
                copy.sent_to = copy
                    .sent_to
                    .iter()
                    .filter_map(|id| id_map.get(id).cloned())
                    .collect();
                copy.sent_to.sort();
                copy.sent_to.dedup();
                let key = Self::import_key(&copy);
                if let Some(count) = existing.get_mut(&key)
                    && *count > 0
                {
                    *count -= 1;
                    continue;
                }
                copy.id = new_id("msg");
                additions.push(copy);
                added += 1;
            }
            // Nieznane liczniki doliczamy tylko przy naprawdę nowych wiadomościach
            // (powtórzony import nie mnoży nieprzeczytanych).
            if added > 0 {
                *unread.entry(target_id).or_insert(0) += contact.unread;
            }
        }
        self.messages.extend(additions);
        for (contact_id, count) in unread {
            if let Some(contact) = self.contacts.iter_mut().find(|c| c.id == contact_id) {
                contact.unread = contact.unread.saturating_add(count);
            }
        }
        self.mark_identity_self_contacts(target_identity);
    }

    /// Klucz porównania wiadomości przy imporcie (bez id i stanu dostarczenia).
    fn import_key(message: &ChatMessage) -> ImportKey {
        (
            message.contact_id.clone(),
            message.ts,
            message.outgoing,
            message.body.clone(),
            message
                .attachment
                .as_ref()
                .map(|a| (a.name.clone(), a.mime.clone(), a.data.len())),
        )
    }

    fn mark_identity_self_contacts(&mut self, identity_id: &str) {
        self.ensure_self_contact(identity_id);
    }

    /// Usuwa wiadomości starsze niż czas życia ustawiony dla rozmowy.
    /// Zwraca liczbę usuniętych (żeby nie zapisywać bazy bez potrzeby).
    pub fn expire_messages(&mut self, now: i64) -> usize {
        let settings = self.extensions().disappearing;
        if settings.is_empty() {
            return 0;
        }
        let before = self.messages.len();
        self.messages.retain(|m| {
            let Some(ttl) = settings.get(&m.contact_id) else {
                return true;
            };
            *ttl == 0
                || m.ts
                    .saturating_add(i64::try_from(*ttl).unwrap_or(i64::MAX))
                    > now
        });
        before - self.messages.len()
    }

    /// Aktywne (niewygasłe) historie dla kontaktu.
    pub fn active_stories(&self, contact_id: &str) -> Vec<&StoryMessage> {
        let cutoff = now();
        self.story_messages
            .iter()
            .filter(|s| s.contact_id == contact_id && story_expiry(s) > cutoff)
            .collect()
    }

    /// Tworzy serwer społeczności dla aktywnej tożsamości.
    pub fn create_server(&mut self, identity_id: &str, name: &str) -> Id {
        let server = CommunityServer {
            id: new_id("srv"),
            identity_id: identity_id.to_string(),
            name: name.trim().to_string(),
            channels: Vec::new(),
            created_at: now(),
        };
        let id = server.id.clone();
        self.servers.push(server);
        id
    }

    /// Usuwa serwer; kanały zostają (nie gubimy rozmów), tylko przestają
    /// należeć do serwera.
    pub fn remove_server(&mut self, server_id: &str) {
        self.servers.retain(|s| s.id != server_id);
    }

    /// Dodaje istniejący kanał do serwera.
    pub fn add_server_channel(&mut self, server_id: &str, channel_id: &str) {
        if let Some(server) = self.servers.iter_mut().find(|s| s.id == server_id)
            && !server.channels.contains(&channel_id.to_string()) {
                server.channels.push(channel_id.to_string());
            }
    }

    /// Usuwa wiadomość (razem z załącznikiem) z historii.
    pub fn delete_message(&mut self, message_id: &str) {
        self.messages.retain(|m| m.id != message_id);
    }

    /// Usuwa jedną historię po identyfikatorze.
    pub fn remove_story(&mut self, story_id: &str) {
        self.story_messages.retain(|s| s.id != story_id);
        let mut extensions = self.extensions();
        if extensions.seen_stories.iter().any(|id| id == story_id) {
            extensions.seen_stories.retain(|id| id != story_id);
            self.set_extensions(&extensions);
        }
    }

    /// Oznacza relację jako obejrzaną (obwódka przygasa).
    pub fn mark_story_seen(&mut self, story_id: &str) {
        let mut extensions = self.extensions();
        if !extensions.seen_stories.iter().any(|id| id == story_id) {
            extensions.seen_stories.push(story_id.to_string());
            self.set_extensions(&extensions);
        }
    }

    /// Czy relacja została już obejrzana.
    pub fn story_seen(&self, story_id: &str) -> bool {
        self.extensions().seen_stories.iter().any(|id| id == story_id)
    }
}

/// `souls://chat/<adres>` oraz `souls://<adres>` → sam adres.
pub fn clean_invite(input: &str) -> String {
    let s = input.trim();
    let s = s.strip_prefix("souls://chat/").unwrap_or(s);
    let s = s.strip_prefix("souls://").unwrap_or(s);
    s.trim().trim_end_matches('/').to_string()
}

/// Czytelny rozmiar danych (B / KB / MB / GB).
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB)
    } else if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.1} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn short_address(address: &str) -> String {
    let a = clean_invite(address);
    if a.chars().count() <= 14 {
        return a;
    }
    let head: String = a.chars().take(8).collect();
    let tail: String = a.chars().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect();
    format!("{head}…{tail}")
}

/// Ktoś jest „online”, gdy dawał znać życia w ostatnich 5 minutach
/// (ostatni odebrany ładunek z jego urządzenia).
pub fn is_online(contact: &Contact, presence: &std::collections::HashMap<Id, i64>) -> bool {
    !contact.is_self
        && !contact.is_collective()
        && presence
            .get(&contact.id)
            .is_some_and(|ts| now() - *ts < 300)
}

pub fn format_time(ts: i64) -> String {
    chrono::Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%H:%M").to_string())
        .unwrap_or_else(|| "--:--".to_string())
}

pub fn format_day(ts: i64) -> DayLabel {
    let Some(dt) = chrono::Local.timestamp_opt(ts, 0).single() else {
        return DayLabel::Date(String::new());
    };
    let today = chrono::Local::now().date_naive();
    let day = dt.date_naive();
    if day == today {
        DayLabel::Today
    } else if (today - day).num_days() == 1 {
        DayLabel::Yesterday
    } else {
        DayLabel::Date(dt.format("%d.%m.%Y").to_string())
    }
}

/// Etykieta separatora dnia w historii rozmowy (tłumaczona w warstwie UI).
pub enum DayLabel {
    Today,
    Yesterday,
    Date(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADDR: &str = "nymt1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq";
    const ADDR2: &str = "nymt2rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr";

    fn state_with_identity() -> (State, Id) {
        let mut state = State::default();
        let id = state.add_identity("Alex");
        (state, id)
    }

    #[test]
    fn invite_is_cleaned() {
        assert_eq!(clean_invite("souls://chat/abc"), "abc");
        assert_eq!(clean_invite(" souls://abc/ "), "abc");
        assert_eq!(clean_invite("abc"), "abc");
    }

    #[test]
    fn contact_validation() {
        let (mut state, id) = state_with_identity();
        assert_eq!(state.create_contact(&id, "Ola", "short", ""), Err("invalid-address"));
        assert_eq!(state.create_contact(&id, "Ola", "with space inside address", ""), Err("invalid-address"));
        assert!(state.create_contact(&id, "Ola", ADDR, "notatka").is_ok());
        assert_eq!(state.create_contact(&id, "Ola 2", ADDR, ""), Err("duplicate"));
    }

    #[test]
    fn messages_are_per_contact() {
        let (mut state, id) = state_with_identity();
        let c1 = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        let c2 = state.create_contact(&id, "Kasia", ADDR2, "").unwrap();
        state.add_message(&id, &c1, "cześć", true, Delivery::Pending, Some(10));
        state.add_message(&id, &c2, "hej", false, Delivery::Sent, Some(20));
        assert_eq!(state.messages_for(&c1).len(), 1);
        assert_eq!(state.messages_for(&c2).len(), 1);
        assert_eq!(state.messages_for(&c1)[0].body, "cześć");
    }

    #[test]
    fn received_message_increments_unread() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        state.receive_from_contact(&cid, "witaj", Some(5));
        let contact = state.contact(&cid).unwrap();
        assert_eq!(contact.unread, 1);
        state.mark_read(&cid);
        assert_eq!(state.contact(&cid).unwrap().unread, 0);
    }

    #[test]
    fn remove_contact_deletes_history() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        state.add_message(&id, &cid, "x", true, Delivery::Sent, None);
        state.remove_contact(&cid);
        assert!(state.contact(&cid).is_none());
        assert!(state.messages_for(&cid).is_empty());
    }

    #[test]
    fn multiple_identities_have_separate_contacts() {
        let (mut state, first) = state_with_identity();
        state.create_contact(&first, "Ola", ADDR, "").unwrap();
        let second = state.add_identity("Praca");
        assert_eq!(state.active_identity_id(), Some(&second));
        // nowa tożsamość ma tylko własną rozmowę „ze sobą”
        assert!(state.contacts_for(&second).iter().all(|c| c.is_self));
        assert_eq!(
            state.contacts_for(&first).iter().filter(|c| !c.is_self).count(),
            1
        );
    }

    #[test]
    fn state_roundtrips_through_binary() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "notatka").unwrap();
        state.add_message(&id, &cid, "hej", true, Delivery::Sent, Some(1));
        let bytes = postcard::to_allocvec(&state).unwrap();
        let back: State = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back, state);
    }

    #[test]
    fn story_message_creation() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        let story_id = state.add_story_message(&cid, "Historia o czymś", 86400);
        assert!(!story_id.is_empty());
        // Sprawdź, że historia została dodana do story_messages
        assert_eq!(state.story_messages.len(), 1);
        assert_eq!(state.story_messages[0].body, "Historia o czymś");
        assert_eq!(state.story_messages[0].ttl, 86400);
    }

    #[test]
    fn remove_identity_cleans_up() {
        let (mut state, first) = state_with_identity();
        let cid = state.create_contact(&first, "Ola", ADDR, "").unwrap();
        state.add_message(&first, &cid, "x", true, Delivery::Sent, None);
        let second = state.add_identity("Praca");
        assert_eq!(state.active_identity_id(), Some(&second));

        // Usunięcie nieaktywnej tożsamości nie zmienia aktywnej.
        state.remove_identity(&second);
        assert_eq!(state.identities.len(), 1);
        assert_eq!(state.active_identity_id(), Some(&first));

        // Usunięcie aktywnej czyści też jej kontakty i wiadomości.
        state.remove_identity(&first);
        assert!(state.identities.is_empty());
        assert!(state.contacts.is_empty());
        assert!(state.messages.is_empty());
        assert!(state.active_identity.is_none());
    }

    #[test]
    fn import_merges_selected_chats() {
        let (mut source, sid) = state_with_identity();
        let c1 = source.create_contact(&sid, "Ola", ADDR, "").unwrap();
        source.add_message(&sid, &c1, "z eksportu", true, Delivery::Sent, Some(1));
        let c2 = source.create_contact(&sid, "Kasia", ADDR2, "").unwrap();
        source.add_message(&sid, &c2, "inna", true, Delivery::Sent, Some(2));

        let (mut target, tid) = state_with_identity();
        target.merge_import(source, &[c1], &tid);
        assert_eq!(target.contacts.iter().filter(|c| c.name == "Ola").count(), 1);
        assert!(target.messages.iter().any(|m| m.body == "z eksportu"));
        assert!(!target.messages.iter().any(|m| m.body == "inna"));
    }

    #[test]
    fn state_expire_stories() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        // Dodaj historię z TTL 1 sekunda
        state.add_story_message(&cid, "Szybka historia", 1);
        // Symulacja czasu - wiadomość powinna być jeszcze ważna
        // (w pełnej wersji wywołano cleanup_expired_stories z now=teraz+2)
        // Teraz usuniemy wygasłe historie
        state.cleanup_expired_stories(now() + 2);
        // Po upływie czasu (2 sekundy po dodaniu przy TTL=1) historia powinna zostać usunięta
        assert_eq!(state.story_messages.len(), 0);
    }

    #[test]
    fn presence_marks_a_contact_online() {
        let mut state = State::default();
        let id = state
            .create_contact("me", "Ala", "souls://chat/abcdefghijklmnop", "")
            .unwrap();
        assert!(!state.is_online_contact(&id), "brak aktywności = offline");
        state.touch_contact(&id, now() - 400);
        assert!(!state.is_online_contact(&id), "stara aktywność = offline");
        state.touch_contact(&id, now());
        assert!(state.is_online_contact(&id), "świeża aktywność = online");
    }

    #[test]
    fn contact_kind_separates_groups_channels_and_people() {
        let (mut state, id) = state_with_identity();
        let person = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        let group = state.create_group_contact(&id, "Ekipa", Vec::new(), Vec::new(), false);
        let channel = state.create_group_contact(&id, "Ogłoszenia", Vec::new(), Vec::new(), true);

        assert_eq!(state.contact(&person).unwrap().kind(), ContactType::Regular);
        assert_eq!(state.contact(&group).unwrap().kind(), ContactType::Group);
        assert_eq!(state.contact(&channel).unwrap().kind(), ContactType::Channel);
        assert!(state.contact(&group).unwrap().is_collective());
        assert!(!state.contact(&person).unwrap().is_collective());

        // The type is derived from the stored flags, so old databases
        // (booleans only) keep working without any migration.
        let mut legacy = state.contact(&channel).unwrap().clone();
        assert_eq!(legacy.kind(), ContactType::Channel);
        legacy.is_group = true;
        legacy.is_channel = false;
        assert!(legacy.is_group && !legacy.is_channel);
        assert_eq!(legacy.kind(), ContactType::Group);
    }

    #[test]
    fn seen_stories_are_tracked_and_cleaned() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        let story = state.add_story_message(&cid, "historia", 86_400);
        assert!(!state.story_seen(&story));
        state.mark_story_seen(&story);
        assert!(state.story_seen(&story));
        state.remove_story(&story);
        assert!(!state.story_seen(&story), "usunięta relacja znika z obejrzanych");
    }

    fn repeated_import_does_not_duplicate_messages() {
        let (mut source, sid) = state_with_identity();
        let c1 = source.create_contact(&sid, "Ola", ADDR, "").unwrap();
        source.add_message(&sid, &c1, "z eksportu", true, Delivery::Sent, Some(1));

        let (mut target, tid) = state_with_identity();
        target.merge_import(source.clone(), &[c1.clone()], &tid);
        target.merge_import(source, &[c1], &tid);
        assert_eq!(
            target.messages.iter().filter(|m| m.body == "z eksportu").count(),
            1
        );
        assert_eq!(target.contacts.iter().filter(|c| c.name == "Ola").count(), 1);
    }

    #[test]
    fn repeated_import_matches_groups_by_key() {
        let (mut source, sid) = state_with_identity();
        let group = source.create_group_contact(&sid, "Ekipa", Vec::new(), Vec::new(), false);
        let (mut target, tid) = state_with_identity();
        target.merge_import(source.clone(), &[group.clone()], &tid);
        target.merge_import(source, &[group], &tid);
        assert_eq!(
            target
                .contacts
                .iter()
                .filter(|c| c.is_group && c.name == "Ekipa")
                .count(),
            1
        );
    }

    #[test]
    fn import_remaps_sent_to() {
        let (mut source, sid) = state_with_identity();
        let a = source.create_contact(&sid, "A", ADDR, "").unwrap();
        let b = source.create_contact(&sid, "B", ADDR2, "").unwrap();
        let group =
            source.create_group_contact(&sid, "G", vec![a.clone(), b.clone()], Vec::new(), false);
        let mid = source.add_message(&sid, &group, "hej", true, Delivery::Pending, Some(5));
        if let Some(message) = source.messages.iter_mut().find(|m| m.id == mid) {
            message.sent_to = vec![a.clone(), b.clone()];
        }

        let (mut target, tid) = state_with_identity();
        target.merge_import(source, &[a, b, group], &tid);
        let message = target.messages.iter().find(|m| m.body == "hej").unwrap();
        assert_eq!(message.sent_to.len(), 2);
        assert!(message.sent_to.iter().all(|id| target.contact(id).is_some()));
    }

    #[test]
    fn remove_contact_cleans_every_collection() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        let mid = state.add_message(&id, &cid, "x", true, Delivery::Sent, None);
        state.ml_groups.push(MlsGroup {
            contact_id: cid.clone(),
            group_id: vec![1],
            created_at: 0,
        });
        let server = state.create_server(&id, "Serwer");
        state.add_server_channel(&server, &cid);
        let mut extensions = state.extensions();
        extensions.replies.insert(
            mid.clone(),
            ReplyInfo {
                to: mid.clone(),
                name: "Ola".into(),
                snippet: "x".into(),
            },
        );
        extensions.edited.insert(mid.clone(), 1);
        extensions.presence.insert(cid.clone(), 1);
        extensions.disappearing.insert(cid.clone(), 60);
        extensions.blocked.push(cid.clone());
        state.set_extensions(&extensions);
        state.add_story_message(&cid, "story", 60);

        state.remove_contact(&cid);

        assert!(state.contact(&cid).is_none());
        assert!(state.ml_groups.is_empty());
        assert!(state.servers.iter().all(|s| !s.channels.contains(&cid)));
        assert!(state.story_messages.is_empty());
        let extensions = state.extensions_ref();
        assert!(!extensions.replies.contains_key(&mid));
        assert!(!extensions.edited.contains_key(&mid));
        assert!(!extensions.presence.contains_key(&cid));
        assert!(!extensions.disappearing.contains_key(&cid));
        assert!(!extensions.blocked.contains(&cid));
    }

    #[test]
    fn remove_identity_removes_its_servers() {
        let (mut state, first) = state_with_identity();
        let cid = state.create_contact(&first, "Ola", ADDR, "").unwrap();
        let server = state.create_server(&first, "Serwer");
        state.add_server_channel(&server, &cid);
        let second = state.add_identity("Praca");
        let other = state.create_server(&second, "Inny");

        state.remove_identity(&first);

        assert!(state.servers.iter().all(|s| s.id != server));
        assert!(state.servers.iter().any(|s| s.id == other));
        assert!(state.contact(&cid).is_none());
    }

    #[test]
    fn remote_story_values_are_clamped() {
        let (mut state, id) = state_with_identity();
        let cid = state.create_contact(&id, "Ola", ADDR, "").unwrap();
        state.add_received_story(&cid, "s1", "body", i64::MAX, u64::MAX);
        let story = &state.story_messages[0];
        assert!(story.ttl <= MAX_STORY_TTL);
        assert_eq!(state.active_stories(&cid).len(), 1);
        state.cleanup_expired_stories(now() + MAX_STORY_TTL as i64 + 600);
        assert!(state.story_messages.is_empty());

        // Stare/uszkodzone wpisy nie mogą wywołać paniki przepełnienia.
        state.story_messages.push(StoryMessage {
            id: "old".into(),
            contact_id: cid.clone(),
            body: String::new(),
            ts: i64::MAX,
            ttl: u64::MAX,
        });
        state.cleanup_expired_stories(now());
        assert_eq!(state.active_stories(&cid).len(), 1);
    }

    #[test]
    fn extensions_cache_is_not_persisted() {
        let mut state = State::default();
        let plain = postcard::to_allocvec(&state).unwrap();
        let _ = state.extensions(); // wypełnia cache
        assert_eq!(postcard::to_allocvec(&state).unwrap(), plain);

        let mut extensions = state.extensions();
        extensions.blocked.push("ct-1".to_string());
        state.set_extensions(&extensions);
        assert_eq!(state.extensions_ref().blocked, vec!["ct-1".to_string()]);
    }

    #[test]
    fn app_pin_len_is_stored_with_the_hash() {
        let mut state = State::default();
        let mut extensions = state.extensions();
        extensions.app_pin = Some(crate::store::hash_pin("1234"));
        extensions.app_pin_len = Some(4);
        state.set_extensions(&extensions);
        assert_eq!(state.extensions().app_pin, extensions.app_pin);
        assert_eq!(state.extensions().app_pin_len, Some(4));
    }
}
