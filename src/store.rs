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
/// `State`) kończy się wcześniej, niż oczekuje dzisiejsza struktura. Dopełniamy
/// wejście zerami: serde czyta je jako puste wartości (Vec/String = "", Option
/// = None). Nowe zapisy są w v5 i czytane ściśle.
fn decode_state(body: &[u8], version: u8) -> Option<State> {
    if version == FORMAT_VERSION {
        return postcard::from_bytes(body).ok();
    }
    if let Ok(state) = postcard::from_bytes(body) {
        return Some(state);
    }
    let mut padded = body.to_vec();
    padded.resize(body.len() + 64 * 1024, 0);
    postcard::from_bytes(&padded).ok()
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

/// Odblokowuje bazę hasłem. Zwraca `false` dla złego hasła.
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
    if decode_with(&bytes, Some(db_key)).is_some() {
        set_session(Some(db_key));
        true
    } else {
        false
    }
}

/// Ustawia (albo usuwa, `None`) hasło do bazy i od razu ją zapisuje.
pub fn set_password(state: &State, password: Option<&str>) -> bool {
    match password {
        None => {
            set_session(None);
            save(state);
            true
        }
        Some(password) => {
            let provider = OpenMlsRustCrypto::default();
            let Ok(salt_vec) = provider.rand().random_vec(SALT_LEN) else {
                return false;
            };
            let Ok(salt) = <[u8; SALT_LEN]>::try_from(salt_vec.as_slice()) else {
                return false;
            };
            let Some(key) = derive_key(password, &salt) else {
                return false;
            };
            set_session(Some(DbKey { key, salt }));
            // Zaszyfrowana baza jest jednym plikiem: media z dysku wracają do
            // niej przed zapisem (inaczej zostałyby obok jako jawne pliki).
            let mut full = state.clone();
            crate::media::inline_all(&mut full);
            save(&full);
            true
        }
    }
}

/// Czyści klucz z pamięci (baza zostaje zaszyfrowana na dysku).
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

#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
pub fn save(state: &State) {
    let Some(path) = db_path() else {
        return;
    };
    if let Some(dir) = path.parent()
        && std::fs::create_dir_all(dir).is_err() {
            return;
        }
    let Some(bytes) = encode(state) else {
        crate::devlog::log("store: kodowanie nieudane");
        return;
    };
    let tmp = path.with_extension("db.tmp");
    // 1) zapis do pliku tymczasowego + fsync: dane naprawdę na dysku.
    let written = (|| -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
        crate::devlog::log("store: zapis nieudany");
        return;
    }
    crate::devlog::log(format!("store: zapisano {} B", bytes.len()));
    // 2) kopia poprzedniej wersji (szybki powrót po uszkodzeniu).
    let backup = path.with_extension("db.bak");
    if path.exists() {
        let _ = std::fs::copy(&path, &backup);
    }
    // 3) atomowa podmiana i fsync katalogu.
    if std::fs::rename(&tmp, &path).is_ok()
        && let Some(dir) = path.parent()
            && let Ok(handle) = std::fs::File::open(dir) {
                let _ = handle.sync_all();
            }
}

#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn db_path() -> Option<std::path::PathBuf> {
    Some(data_dir()?.join(DB_FILE))
}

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
pub fn save(state: &State) {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let Some(storage) = web_storage() else {
        return;
    };
    if let Some(bytes) = encode(state) {
        let _ = storage.set_item(WEB_KEY, &STANDARD.encode(bytes));
    }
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
pub fn save(_state: &State) {}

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
}