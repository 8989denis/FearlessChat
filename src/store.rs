//! Trwały, lokalny stan aplikacji — **jeden binarny plik bazy**.
//!
//! Format v4: nagłówek `SCDB` + wersja + flaga szyfrowania + treść.
//! - jawna (`0`): Postcard stanu aplikacji (najmniejszy i najszybszy format),
//! - zaszyfrowana (`1`): sól (16 B) + nonce (12 B) + szyfrogram
//!   ChaCha20-Poly1305 z kluczem wyprowadzonym z hasła (iterowane HKDF-SHA256).
//!
//! Stare bazy v3 (MessagePack) są czytane jednorazowo i zapisywane w nowym
//! formacie. Nazwane pola z `#[serde(default)]` pozwalają dodawać pola bez
//! kasowania danych użytkownika (nowe pola dopisujemy na końcu struktur).
//! Cały stan (tożsamości, klucze MLS, kontakty, historia) mieści się w jednym
//! pliku `souls.db`, zapisywanym atomowo (plik tymczasowy + rename).
//!
//! W przeglądarce odpowiednikiem jest jeden wpis `localStorage` z tym samym
//! binarnym ładunkiem (base64, bo localStorage przechowuje tylko napisy).

use crate::model::State;
use openmls::prelude::{AeadType, HashType, OpenMlsCrypto, OpenMlsProvider, OpenMlsRand};
use openmls_rust_crypto::OpenMlsRustCrypto;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// Nagłówek pliku bazy.
const MAGIC: &[u8; 4] = b"SCDB";
/// Wersja formatu — podnieś przy niezgodnej zmianie layoutu i dodaj migrację.
const FORMAT_VERSION: u8 = 5;
/// Poprzednia wersja (Postcard bez pola `ext` na końcu `State`) - odczyt z migracją.
const PREVIOUS_VERSION: u8 = 4;
/// Stara wersja (MessagePack) - tylko odczyt przy migracji.
const LEGACY_VERSION: u8 = 3;
const FLAG_PLAIN: u8 = 0;
const FLAG_ENCRYPTED: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
/// AAD wiąże szyfrogram z wersją formatu; v4 miało własny.
fn aad(version: u8) -> &'static [u8] {
    if version == PREVIOUS_VERSION { b"SCDB4" } else { b"SCDB5" }
}

/// Iteracje KDF: celowo wolne dla hasła, szybkie w testach.
#[cfg(test)]
const KDF_ITERATIONS: u32 = 400;
#[cfg(not(test))]
const KDF_ITERATIONS: u32 = 60_000;

/// Klucz sesji: trzymany tylko w pamięci, nigdy nie zapisywany.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DbKey {
    key: [u8; 32],
    salt: [u8; SALT_LEN],
}

static SESSION: Mutex<Option<DbKey>> = Mutex::new(None);

/// Jeden zapis naraz: zadanie debounce i `set_password` nie mogą pisać do tego
/// samego pliku tymczasowego (współbieżny zapis uszkadzał bazę).
static SAVE_LOCK: Mutex<()> = Mutex::new(());

/// Kolejność zapisów. Numer bierzemy przy planowaniu zapisu, a wewnątrz
/// blokady porównujemy z ostatnio zapisanym: starsze zadanie w tle nie nadpisze
/// nowszego stanu, nawet gdy wykona się później.
static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);
static LAST_SAVED_SEQ: AtomicU64 = AtomicU64::new(0);

fn save_guard() -> std::sync::MutexGuard<'static, ()> {
    SAVE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Numer następnego zapisu (rosnąco). Przekaż go do [`save`].
pub fn next_save_seq() -> u64 {
    SAVE_SEQ.fetch_add(1, Ordering::Relaxed) + 1
}

/// Zapis bazy z numerem kolejności (starszy zapis nie nadpisze nowszego).
/// `Ok(false)` = zapis pominięty, bo nowszy stan już jest na dysku.
pub fn save(state: &State, seq: u64) -> Result<bool, String> {
    let _guard = save_guard();
    save_seq_locked(state, seq)
}

fn session() -> Option<DbKey> {
    SESSION.lock().ok().and_then(|guard| *guard)
}

fn set_session(value: Option<DbKey>) {
    if let Ok(mut guard) = SESSION.lock() {
        *guard = value;
    }
}

/// Wyprowadza klucz z hasła (iterowane HKDF-SHA256 na kryptografii OpenMLS).
fn derive_key(password: &str, salt: &[u8]) -> Option<[u8; 32]> {
    let provider = OpenMlsRustCrypto::default();
    let crypto = provider.crypto();
    let mut block: Vec<u8> = password.as_bytes().to_vec();
    for _ in 0..KDF_ITERATIONS {
        let prk = crypto.hkdf_extract(HashType::Sha2_256, salt, &block).ok()?;
        let expanded = crypto
            .hkdf_expand(HashType::Sha2_256, prk.as_slice(), b"souls.db.key", 32)
            .ok()?;
        block = expanded.as_slice().to_vec();
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&block[..32]);
    Some(key)
}

/// Skrót PIN-u blokady aplikacji: ten sam iterowany KDF co dla bazy, ze stałą
/// solą. PIN chroni tylko bieżącą sesję - dane i tak chroni hasło bazy.
pub fn hash_pin(pin: &str) -> String {
    derive_key(pin, b"FearlessChat.app-lock")
        .map(|key| key.iter().map(|byte| format!("{byte:02x}")).collect())
        .unwrap_or_default()
}

/// Równość ciągów w czasie stałym (dla porównywania skrótów PIN-u).
pub fn ct_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Czy `entered` to PIN pasujący do zapisanego skrótu.
///
/// Zwraca false, gdy długość nie pasuje - wtedy KDF nie jest wyliczane.
/// Liczenie KDF przy każdym wciśnięciu (PIN ma maksymalnie 8 cyfr, a
/// hashing to kilkadziesiąt milisekund w produkcji) blokowałoby ekran
/// blokady na kilkadziesiąt sekund.
pub fn pin_matches(entered: &str, stored: &str, len: usize) -> bool {
    if entered.len() != len || len < 4 || !entered.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let computed = hash_pin(entered);
    ct_eq(&computed, stored)
}

fn encode_with(state: &State, session: Option<DbKey>) -> Option<Vec<u8>> {
    let body = postcard::to_allocvec(state).ok()?;
    let mut out = Vec::with_capacity(body.len() + 40);
    out.extend_from_slice(MAGIC);
    out.push(FORMAT_VERSION);
    match session {
        None => {
            out.push(FLAG_PLAIN);
            out.extend_from_slice(&body);
        }
        Some(db_key) => {
            let provider = OpenMlsRustCrypto::default();
            let nonce = provider.rand().random_vec(NONCE_LEN).ok()?;
            let encrypted = provider
                .crypto()
                .aead_encrypt(
                    AeadType::ChaCha20Poly1305,
                    &db_key.key,
                    &body,
                    &nonce,
                    aad(FORMAT_VERSION),
                )
                .ok()?;
            out.push(FLAG_ENCRYPTED);
            out.extend_from_slice(&db_key.salt);
            out.extend_from_slice(&nonce);
            out.extend_from_slice(&encrypted);
        }
    }
    Some(out)
}

fn decode_with(bytes: &[u8], session: Option<DbKey>) -> Option<State> {
    if bytes.len() < 6 || &bytes[..4] != MAGIC {
        return None;
    }
    match bytes[4] {
        LEGACY_VERSION => rmp_serde::from_slice(&bytes[5..]).ok(),
        PREVIOUS_VERSION | FORMAT_VERSION => decode_body(bytes, bytes[4], session),
        _ => None,
    }
}

/// Odczyt ciała bazy (jawnego albo zaszyfrowanego) w danej wersji formatu.
fn decode_body(bytes: &[u8], version: u8, session: Option<DbKey>) -> Option<State> {
    match bytes[5] {
        FLAG_PLAIN => decode_state(&bytes[6..], version),
        FLAG_ENCRYPTED => {
            let db_key = session?;
            let rest = &bytes[6..];
            if rest.len() < SALT_LEN + NONCE_LEN {
                return None;
            }
            let salt = &rest[..SALT_LEN];
            if salt != db_key.salt {
                return None;
            }
            let nonce = &rest[SALT_LEN..SALT_LEN + NONCE_LEN];
            let ciphertext = &rest[SALT_LEN + NONCE_LEN..];
            let provider = OpenMlsRustCrypto::default();
            let body = provider
                .crypto()
                .aead_decrypt(
                    AeadType::ChaCha20Poly1305,
                    &db_key.key,
                    ciphertext,
                    nonce,
                    aad(version),
                )
                .ok()?;
            decode_state(&body, version)
        }
        _ => None,
    }
}

/// Dekoduje `State` z ciała bazy.
///
/// Format Postcard jest bez samoopisu, więc baza v4 (bez pola `ext` na końcu
/// `State`) ma krótszy układ niż dzisiejsza struktura. Czytamy ją przez jawny
/// [`StateV4`] i wymagamy zużycia całego wejścia. Dopełnianie zerami było
/// niebezpieczne: Postcard nie wymaga zużycia całego bufora, a zera są
/// poprawnym kodowaniem pustych wartości - obcięty albo uszkodzony plik
/// wczytywał się jako częściowy stan i następny zapis utrwalał go jako v5.
fn decode_state(body: &[u8], version: u8) -> Option<State> {
    if version == FORMAT_VERSION {
        return postcard::from_bytes(body).ok();
    }
    let (old, rest) = postcard::take_from_bytes::<StateV4>(body).ok()?;
    if !rest.is_empty() {
        return None;
    }
    Some(old.into())
}

/// Układ bazy v4: dzisiejszy [`State`] bez pola `ext` na końcu (Postcard nie
/// ma nazw pól, więc migracja musi znać dokładnie stary układ).
#[derive(serde::Deserialize)]
struct StateV4 {
    schema: u32,
    identities: Vec<crate::model::Identity>,
    active_identity: Option<crate::model::Id>,
    contacts: Vec<crate::model::Contact>,
    messages: Vec<crate::model::ChatMessage>,
    mixnet_address: Option<String>,
    liked_demo: Vec<String>,
    theme: crate::model::Theme,
    language: Option<String>,
    enabled_services: Vec<crate::model::Service>,
    accent: String,
    blocked_demo: Vec<String>,
    story_messages: Vec<crate::model::StoryMessage>,
    ml_groups: Vec<crate::model::MlsGroup>,
    wallet_cards: Vec<crate::model::WalletCard>,
    sensitive_data: Vec<crate::model::SensitiveData>,
    block_gifs: bool,
    reduce_motion: bool,
    compact: bool,
    font_scale: u8,
    servers: Vec<crate::model::CommunityServer>,
}

impl From<StateV4> for State {
    fn from(old: StateV4) -> Self {
        State {
            schema: old.schema,
            identities: old.identities,
            active_identity: old.active_identity,
            contacts: old.contacts,
            messages: old.messages,
            mixnet_address: old.mixnet_address,
            liked_demo: old.liked_demo,
            theme: old.theme,
            language: old.language,
            enabled_services: old.enabled_services,
            accent: old.accent,
            blocked_demo: old.blocked_demo,
            story_messages: old.story_messages,
            ml_groups: old.ml_groups,
            wallet_cards: old.wallet_cards,
            sensitive_data: old.sensitive_data,
            block_gifs: old.block_gifs,
            reduce_motion: old.reduce_motion,
            compact: old.compact,
            font_scale: old.font_scale,
            servers: old.servers,
            ..State::default()
        }
    }
}

fn encode(state: &State) -> Option<Vec<u8>> {
    encode_with(state, session())
}

fn decode(bytes: &[u8]) -> Option<State> {
    decode_with(bytes, session())
}

/// Czy zapisana baza jest zaszyfrowana hasłem?
pub fn is_encrypted() -> bool {
    raw_bytes()
        .map(|bytes| {
            bytes.len() > 5
                && matches!(bytes[4], PREVIOUS_VERSION | FORMAT_VERSION)
                && bytes[5] == FLAG_ENCRYPTED
        })
        .unwrap_or(false)
}

/// Odczyt i odszyfrowanie ciała bazy (bez dekodowania stanu).
fn decrypt_body(bytes: &[u8], session: &DbKey) -> Option<Vec<u8>> {
    if bytes.len() < 6 || &bytes[..4] != MAGIC {
        return None;
    }
    let version = bytes[4];
    if !matches!(version, PREVIOUS_VERSION | FORMAT_VERSION) {
        return None;
    }
    match bytes[5] {
        FLAG_PLAIN => Some(bytes[6..].to_vec()),
        FLAG_ENCRYPTED => {
            let rest = &bytes[6..];
            if rest.len() < SALT_LEN + NONCE_LEN {
                return None;
            }
            let salt = &rest[..SALT_LEN];
            if salt != session.salt {
                return None;
            }
            let nonce = &rest[SALT_LEN..SALT_LEN + NONCE_LEN];
            let ciphertext = &rest[SALT_LEN + NONCE_LEN..];
            let provider = OpenMlsRustCrypto::default();
            provider
                .crypto()
                .aead_decrypt(
                    AeadType::ChaCha20Poly1305,
                    &session.key,
                    ciphertext,
                    nonce,
                    aad(version),
                )
                .ok()
        }
        _ => None,
    }
}

/// Odblokowuje bazę hasłem. Zwraca `false` dla złego hasła.
/// Poprawne hasło jest akceptowane także wtedy, gdy stan wymaga migracji
/// (odszyfrowanie się udało) - wtedy baza zostanie zaktualizowana przy zapisie.
pub fn unlock(password: &str) -> bool {
    let Some(bytes) = raw_bytes() else {
        return false;
    };
    if bytes.len() < 6 + SALT_LEN + NONCE_LEN
        || !matches!(bytes[4], PREVIOUS_VERSION | FORMAT_VERSION)
        || bytes[5] != FLAG_ENCRYPTED
    {
        return false;
    }
    let salt: [u8; SALT_LEN] = match bytes[6..6 + SALT_LEN].try_into() {
        Ok(value) => value,
        Err(_) => return false,
    };
    let Some(key) = derive_key(password, &salt) else {
        return false;
    };
    let db_key = DbKey { key, salt };
    // Hasło jest poprawne, gdy odszyfrowanie się udało. Dekodowanie stanu może
    // wymagać migracji - to nie blokuje odblokowania.
    if decrypt_body(&bytes, &db_key).is_some() {
        set_session(Some(db_key));
        true
    } else {
        false
    }
}

/// Ustawia (albo usuwa, `None`) hasło do bazy i od razu ją zapisuje.
/// Cała zmiana to jeden krok pod blokadą zapisu: żaden zapis w tle nie wsunie
/// się między zmianę klucza sesji a zapis pliku. Błąd zapisu przywraca
/// poprzedni klucz - UI nie może twierdzić, że baza jest zaszyfrowana, gdy na
/// dysku została stara wersja.
pub fn set_password(state: &State, password: Option<&str>) -> Result<(), String> {
    let _guard = save_guard();
    match password {
        None => {
            let previous = session();
            set_session(None);
            match save_seq_locked(state, next_save_seq()) {
                Ok(_) => Ok(()),
                Err(error) => {
                    set_session(previous);
                    Err(error)
                }
            }
        }
        Some(password) => {
            let provider = OpenMlsRustCrypto::default();
            let salt_vec = provider
                .rand()
                .random_vec(SALT_LEN)
                .map_err(|_| "Nie udało się wylosować soli".to_string())?;
            let salt = <[u8; SALT_LEN]>::try_from(salt_vec.as_slice())
                .map_err(|_| "Nieprawidłowa sól".to_string())?;
            let key = derive_key(password, &salt)
                .ok_or_else(|| "Nie udało się wyprowadzić klucza".to_string())?;
            let previous = session();
            set_session(Some(DbKey { key, salt }));
            // Zaszyfrowana baza jest jednym plikiem: media z dysku wracają do
            // niej przed zapisem (inaczej zostałyby obok jako jawne pliki).
            let mut full = state.clone();
            crate::media::inline_all(&mut full);
            match save_seq_locked(&full, next_save_seq()) {
                Ok(_) => {
                    // Poprzednia wersja pliku w souls.db.bak to jawna baza (przy
                    // pierwszym haśle) albo kopia pod starym hasłem - nie może
                    // zostać na dysku po włączeniu/zmianie hasła.
                    remove_backup();
                    Ok(())
                }
                Err(error) => {
                    set_session(previous);
                    Err(error)
                }
            }
        }
    }
}

/// Czyści klucz z pamięci (baza zostaje zaszyfrowana na dysku).
#[allow(dead_code)]
pub fn lock() {
    set_session(None);
}

/// Czy baza jest odblokowana w tej sesji?
pub fn has_session() -> bool {
    session().is_some()
}

/// Koduje eksport rozmów: binarnie, opcjonalnie z hasłem.
pub fn encode_export(state: &State, password: Option<&str>) -> Option<Vec<u8>> {
    // Eksport jest jednym, samowystarczalnym plikiem: media trzymane na
    // dysku wracają do stanu przed zakodowaniem (potem znów trafią na dysk).
    // Klonujemy tylko wtedy, gdy naprawdę są media na dysku.
    let full = if crate::media::has_external(state) {
        let mut copy = state.clone();
        crate::media::inline_all(&mut copy);
        Some(copy)
    } else {
        None
    };
    let state = full.as_ref().unwrap_or(state);
    match password.filter(|p| !p.is_empty()) {
        None => encode_with(state, None),
        Some(password) => {
            let provider = OpenMlsRustCrypto::default();
            let salt: [u8; SALT_LEN] = provider
                .rand()
                .random_vec(SALT_LEN)
                .ok()?
                .as_slice()
                .try_into()
                .ok()?;
            let key = derive_key(password, &salt)?;
            encode_with(state, Some(DbKey { key, salt }))
        }
    }
}

/// Odczyt eksportu. Hasło potrzebne tylko dla zaszyfrowanego pliku.
pub fn decode_export(bytes: &[u8], password: Option<&str>) -> Option<State> {
    if bytes.len() > 6 + SALT_LEN && bytes[4] == FORMAT_VERSION && bytes[5] == FLAG_ENCRYPTED {
        let password = password.filter(|p| !p.is_empty())?;
        let salt: [u8; SALT_LEN] = bytes[6..6 + SALT_LEN].try_into().ok()?;
        let key = derive_key(password, &salt)?;
        decode_with(bytes, Some(DbKey { key, salt }))
    } else {
        decode_with(bytes, None)
    }
}

/// Surowy zapis bazy (bez odszyfrowania) - do wykrycia stanu i odblokowania.
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn raw_bytes() -> Option<Vec<u8>> {
    std::fs::read(db_path()?).ok()
}

/// Nazwa pliku bazy.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const DB_FILE: &str = "souls.db";

#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
pub fn load() -> State {
    let Some(path) = db_path() else {
        return State::default();
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return State::default();
    };
    match decode(&bytes) {
        Some(state) => state,
        None => {
            // Zaszyfrowanej bazy bez hasła nie ruszamy - czekamy na odblokowanie.
            if is_encrypted() {
                return State::default();
            }
            // Uszkodzony plik? Najpierw próbujemy kopii z poprzedniego zapisu.
            if let Ok(backup) = std::fs::read(path.with_extension("db.bak"))
                && let Some(state) = decode(&backup) {
                    return state;
                }
            // Dopiero wtedy: nie nadpisujemy po cichu, zostawiamy jako `.corrupt`.
            let _ = std::fs::rename(&path, path.with_extension("db.corrupt"));
            State::default()
        }
    }
}

/// Zapis do pliku bazy (wywołujący trzyma [`SAVE_LOCK`]).
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn save_seq_locked(state: &State, seq: u64) -> Result<bool, String> {
    // Starsze zadanie debounce nie nadpisze nowszego zapisu.
    if seq < LAST_SAVED_SEQ.load(Ordering::Relaxed) {
        return Ok(false);
    }
    let Some(path) = db_path() else {
        return Err("Brak katalogu danych aplikacji".to_string());
    };
    save_locked(&path, state)?;
    LAST_SAVED_SEQ.store(seq, Ordering::Relaxed);
    Ok(true)
}

/// Zapis do wskazanego pliku. Wywołujący trzyma [`SAVE_LOCK`].
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn save_locked(path: &std::path::Path, state: &State) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("Nie można utworzyć katalogu danych: {error}"))?;
    }
    let bytes =
        encode(state).ok_or_else(|| "Nie udało się zakodować bazy".to_string())?;
    // Unikalna nazwa pliku tymczasowego: nawet bez blokady dwa zapisy nie
    // trafią do tego samego pliku.
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    let tmp = path.with_extension(format!(
        "db.tmp.{}.{}",
        std::process::id(),
        TMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    // 1) zapis do pliku tymczasowego + fsync: dane naprawdę na dysku.
    let written = (|| -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(error) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Nie udało się zapisać bazy: {error}"));
    }
    crate::devlog::log(format!("store: zapisano {} B", bytes.len()));
    // 2) rotacja poprzedniej wersji bazy (atomowa podmiana).
    // .bak przejmuje stan sprzed aktualnego zapisu, by można go było odzyskać.
    let backup = path.with_extension("db.bak");
    if path.exists() {
        let _ = std::fs::rename(path, &backup);
    }
    // 3) atomowa podmiana i fsync katalogu.
    std::fs::rename(&tmp, path).map_err(|error| {
        let _ = std::fs::remove_file(&tmp);
        // Spróbuj przywrócić poprzednią bazę, jeśli została przesunięta do .bak.
        if !path.exists() && backup.exists() {
            let _ = std::fs::rename(&backup, path);
        }
        format!("Nie udało się podmienić bazy: {error}")
    })?;
    if let Some(dir) = path.parent()
        && let Ok(handle) = std::fs::File::open(dir)
    {
        let _ = handle.sync_all();
    }
    Ok(())
}

/// Zapis do dowolnej ścieżki w testach (ta sama blokada co [`save`]).
#[cfg(all(test, not(target_arch = "wasm32"), not(feature = "server")))]
fn save_to(path: &std::path::Path, state: &State) -> Result<(), String> {
    let _guard = save_guard();
    save_locked(path, state)
}

#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn pin_len_path() -> Option<std::path::PathBuf> { Some(data_dir()?.join("settings/pin_len")) }

pub fn store_pin_len(len: Option<usize>) {
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
    {
        let Some(path) = pin_len_path() else { return; };
        match len {
            Some(len) => {
                if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
                let _ = std::fs::write(path, len.to_string());
            }
            None => { let _ = std::fs::remove_file(path); }
        }
    }
    #[cfg(any(target_arch = "wasm32", feature = "server"))]
    { let _ = len; }
}

pub fn load_pin_len() -> Option<usize> {
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
    {
        std::fs::read_to_string(pin_len_path()?).ok()?.trim().parse().ok()
    }
    #[cfg(any(target_arch = "wasm32", feature = "server"))]
    { None }
}

#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn db_path() -> Option<std::path::PathBuf> {
    Some(data_dir()?.join(DB_FILE))
}

/// Usuwa kopię poprzedniej wersji bazy (po włączeniu/zmianie hasła zawiera
/// wersję jawną albo zaszyfrowaną starym hasłem).
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn remove_backup() {
    if let Some(path) = db_path() {
        let _ = std::fs::remove_file(path.with_extension("db.bak"));
    }
}

#[cfg(any(target_arch = "wasm32", feature = "server"))]
fn remove_backup() {}

/// Przekazuje aktywności Androida ustawienie blokady zrzutów ekranu
/// (MainActivity czyta `settings/secure_screen`: brak pliku = włączona).
pub fn apply_secure_screen(enabled: bool) {
    #[cfg(target_os = "android")]
    {
        if let Some(dir) = data_dir().map(|dir| dir.join("settings")) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("secure_screen"), if enabled { "on" } else { "off" });
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = enabled;
}

/// Katalog danych aplikacji.
///
/// Na Androidzie `ProjectDirs` wskazuje ścieżkę, w której nie mamy prawa
/// pisać (HOME to „/”, a uid aplikacji nie ma wpisu w passwd) – dlatego
/// bierzemy prawdziwy katalog danych: `/data/user/0/<pakiet>/files`.
/// Nazwę pakietu czytamy z `/proc/self/cmdline` (to nazwa procesu aplikacji).
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
pub fn data_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    {
        let package = std::fs::read("/proc/self/cmdline")
            .ok()
            .and_then(|bytes| {
                bytes
                    .split(|b| *b == 0)
                    .next()
                    .map(|name| String::from_utf8_lossy(name).into_owned())
            })
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "com.securesouls".to_string());
        let modern = std::path::PathBuf::from(format!("/data/user/0/{package}/files"));
        if modern.parent().is_some_and(|parent| parent.exists()) {
            return Some(modern);
        }
        // Starsze Androidy trzymają dane pod /data/data/<pakiet>.
        Some(std::path::PathBuf::from(format!("/data/data/{package}/files")))
    }
    #[cfg(not(target_os = "android"))]
    {
        let dirs = directories::ProjectDirs::from("com", "securesouls", crate::APP_NAME)?;
        let path = dirs.data_local_dir().to_path_buf();
        // Migracja z historycznej nazwy katalogu (projekt nazywał się SoulsChat):
        // przenosimy całe dane, żeby zmiana nazwy nie zgubiła tożsamości i czatów.
        if !path.exists()
            && let Some(old) = directories::ProjectDirs::from("com", "securesouls", "SoulsChat")
        {
            let old = old.data_local_dir();
            if old.exists() {
                let _ = std::fs::rename(old, &path);
            }
        }
        Some(path)
    }
}

#[cfg(target_arch = "wasm32")]
const WEB_KEY: &str = "soulschat.db.v1";

#[cfg(target_arch = "wasm32")]
fn web_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn raw_bytes() -> Option<Vec<u8>> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let storage = web_storage()?;
    let raw = storage.get_item(WEB_KEY).ok()??;
    STANDARD.decode(raw.as_bytes()).ok()
}

#[cfg(target_arch = "wasm32")]
pub fn load() -> State {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let Some(storage) = web_storage() else {
        return State::default();
    };
    let Ok(Some(raw)) = storage.get_item(WEB_KEY) else {
        return State::default();
    };
    let decoded = STANDARD.decode(raw.as_bytes()).ok();
    let state = decoded.as_deref().and_then(decode);
    if state.is_none() {
        // Zaszyfrowanego zapisu bez hasła nie nadpisujemy.
        if is_encrypted() {
            return State::default();
        }
        // Nie gubimy danych po cichu: uszkodzony zapis zostaje pod osobnym kluczem.
        let _ = storage.set_item(&format!("{WEB_KEY}.corrupt"), &raw);
        let _ = storage.remove_item(WEB_KEY);
    }
    state.unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn save_seq_locked(state: &State, seq: u64) -> Result<bool, String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    if seq < LAST_SAVED_SEQ.load(Ordering::Relaxed) {
        return Ok(false);
    }
    let storage =
        web_storage().ok_or_else(|| "Brak localStorage w przeglądarce".to_string())?;
    let bytes = encode(state).ok_or_else(|| "Nie udało się zakodować bazy".to_string())?;
    // Najczęstszy błąd localStorage to przekroczony limit miejsca
    // (QuotaExceededError) - musi dotrzeć do użytkownika, nie zginąć.
    storage
        .set_item(WEB_KEY, &STANDARD.encode(bytes))
        .map_err(|_| "Brak miejsca w pamięci przeglądarki - baza nie została zapisana".to_string())?;
    LAST_SAVED_SEQ.store(seq, Ordering::Relaxed);
    Ok(true)
}

#[cfg(feature = "server")]
fn raw_bytes() -> Option<Vec<u8>> {
    None
}

#[cfg(feature = "server")]
pub fn load() -> State {
    State::default()
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn save_seq_locked(_state: &State, seq: u64) -> Result<bool, String> {
    LAST_SAVED_SEQ.store(seq, Ordering::Relaxed);
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Delivery;

    fn sample_state() -> State {
        let mut state = State::default();
        let id = state.add_identity("Alex");
        let cid = state
            .create_contact(&id, "Ola", "nymt1testaddress1234567890", "notatka")
            .unwrap();
        state.add_message(&id, &cid, "hej", true, Delivery::Sent, Some(1));
        state
    }

    #[test]
    fn pin_hash_and_length_gate_the_kdf() {
        // Dla PIN-u długości 4: dopuszczalny tylko wpis "1234".
        let stored = hash_pin("1234");
        assert!(pin_matches("1234", &stored, 4));
        // Błędna długość lub nieprawidłowe cyfry - bez hashingu.
        assert!(!pin_matches("123", &stored, 4));
        assert!(!pin_matches("12345", &stored, 4));
        assert!(!pin_matches("12a4", &stored, 4));
        // Zły PIN - hashing wykonywany, porównanie niepoprawne.
        assert!(!pin_matches("0000", &stored, 4));
        // Stała porównanie dla równej/różnej skrótu.
        assert!(ct_eq(&stored, &stored));
        assert!(!ct_eq(&stored, "deadbeef"));
    }

    #[test]
    fn binary_database_roundtrip() {
        let state = sample_state();
        let bytes = encode_with(&state, None).unwrap();
        assert_eq!(&bytes[..4], MAGIC);
        assert_eq!(bytes[4], FORMAT_VERSION);
        assert_eq!(bytes[5], FLAG_PLAIN);
        let back = decode_with(&bytes, None).unwrap();
        assert_eq!(back, state);
    }

    #[test]
    fn encrypted_database_roundtrip_and_wrong_password() {
        let state = sample_state();
        let salt = [7u8; SALT_LEN];
        let key = derive_key("correct horse", &salt).unwrap();
        let db_key = DbKey { key, salt };

        let bytes = encode_with(&state, Some(db_key)).unwrap();
        assert_eq!(bytes[5], FLAG_ENCRYPTED);
        // Bez hasła nie da się odczytać.
        assert!(decode_with(&bytes, None).is_none());
        // Zły klucz też nie.
        let wrong = DbKey { key: derive_key("wrong", &salt).unwrap(), salt };
        assert!(decode_with(&bytes, Some(wrong)).is_none());
        // Właściwy klucz odczytuje pełny stan.
        assert_eq!(decode_with(&bytes, Some(db_key)).unwrap(), state);
    }

    #[test]
    fn migrates_legacy_msgpack_database() {
        let state = sample_state();
        let body = rmp_serde::to_vec_named(&state).unwrap();
        let mut legacy = Vec::new();
        legacy.extend_from_slice(MAGIC);
        legacy.push(LEGACY_VERSION);
        legacy.extend_from_slice(&body);

        let migrated = decode_with(&legacy, None).unwrap();
        assert_eq!(migrated, state);
    }

    #[test]
    fn export_roundtrip_plain_and_encrypted() {
        let state = sample_state();
        let plain = encode_export(&state, None).unwrap();
        assert_eq!(decode_export(&plain, None).unwrap(), state);

        let encrypted = encode_export(&state, Some("haslo123")).unwrap();
        assert!(decode_export(&encrypted, None).is_none());
        assert!(decode_export(&encrypted, Some("zle")).is_none());
        assert_eq!(decode_export(&encrypted, Some("haslo123")).unwrap(), state);
    }

    #[test]
    fn rejects_foreign_or_truncated_data() {
        assert!(decode_with(b"", None).is_none());
        assert!(decode_with(b"JSON{}", None).is_none());
        let good = encode_with(&State::default(), None).unwrap();
        assert!(decode_with(&good[..3], None).is_none());
        assert!(decode_with(&good[..good.len() - 1], None).is_none());
    }

    #[test]
    fn migrates_v4_database_without_extensions() {
        let state = sample_state();
        // Baza v4 nie miała pola `ext` na końcu State: obcinamy jego kodowanie
        // (pusty Vec<u8> w Postcard to jeden bajt 0x00) i udajemy stary nagłówek.
        let body = postcard::to_allocvec(&state).unwrap();
        let ext_len = postcard::to_allocvec(&Vec::<u8>::new()).unwrap().len();
        assert_eq!(&body[body.len() - ext_len..], &vec![0u8; ext_len][..]);
        let mut old = Vec::new();
        old.extend_from_slice(MAGIC);
        old.push(PREVIOUS_VERSION);
        old.push(FLAG_PLAIN);
        old.extend_from_slice(&body[..body.len() - ext_len]);

        let migrated = decode_with(&old, None).expect("migracja v4");
        assert!(migrated.ext.is_empty());
        assert_eq!(migrated, state);
    }

    #[test]
    fn rejects_truncated_or_extended_v4_database() {
        let state = sample_state();
        let body = postcard::to_allocvec(&state).unwrap();
        let ext_len = postcard::to_allocvec(&Vec::<u8>::new()).unwrap().len();
        let mut old = Vec::new();
        old.extend_from_slice(MAGIC);
        old.push(PREVIOUS_VERSION);
        old.push(FLAG_PLAIN);
        old.extend_from_slice(&body[..body.len() - ext_len]);
        assert!(decode_with(&old, None).is_some(), "pełna baza v4 działa");

        // Obcięta baza nie może wczytać się jako częściowy stan.
        assert!(decode_with(&old[..old.len() / 2], None).is_none());
        // Nadmiarowe bajty też odrzucamy (Postcard sam by je zignorował).
        let mut extended = old;
        extended.push(0);
        assert!(decode_with(&extended, None).is_none());
    }

    #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
    #[test]
    fn overlapping_saves_keep_the_database_readable() {
        let dir =
            std::env::temp_dir().join(format!("fearlesschat-save-{}", std::process::id()));
        let path = dir.join("souls.db");
        let first = sample_state();
        let mut second = sample_state();
        second.add_identity("Druga");
        std::thread::scope(|scope| {
            for state in [&first, &second] {
                let path = path.clone();
                scope.spawn(move || {
                    for _ in 0..8 {
                        save_to(&path, state).expect("zapis");
                    }
                });
            }
        });
        let bytes = std::fs::read(&path).unwrap();
        let loaded = decode_with(&bytes, None).expect("baza po równoległych zapisach");
        assert!(loaded == first || loaded == second);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
    #[test]
    fn save_reports_write_errors() {
        let dir =
            std::env::temp_dir().join(format!("fearlesschat-save-err-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Ścieżka, której nie da się utworzyć: „katalog” jest zwykłym plikiem.
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, b"x").unwrap();
        assert!(save_to(&blocker.join("souls.db"), &sample_state()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}