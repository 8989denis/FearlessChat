//! **Media na dysku** – strumieniowanie dużych załączników poza bazę.
//!
//! Baza (`souls.db`) ma pozostać mała: duże pliki (obrazy, wideo, audio,
//! dokumenty) zapisujemy raz w katalogu `media/` obok bazy, a w wiadomości
//! zostaje tylko 78-bajtowa referencja (magic + rozmiar + SHA-256).
//! Bajty są doczytywane leniwie, dopiero gdy UI naprawdę ich potrzebuje –
//! otwarcie podglądu nie ładuje całej historii multimediów.
//!
//! W przeglądarce (wasm) nie ma katalogu na pliki użytkownika, więc tam
//! załączniki zostają w bazie bez zmian (funkcje są no-opami).

use crate::model::{Attachment, State};

/// Załączniki mniejsze niż to zostają w bazie – nie warto ich rozdzielać.
const INLINE_LIMIT: usize = 32 * 1024;
/// Magiczny nagłówek referencji do pliku na dysku.
pub const MEDIA_MAGIC: &[u8; 6] = b"\0SCM1\0";

/// Buduje referencję do pliku: magic + rozmiar (u64 LE) + hash (64 znaki hex).
pub fn sentinel(size: u64, hash: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(MEDIA_MAGIC.len() + 8 + hash.len());
    out.extend_from_slice(MEDIA_MAGIC);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(hash.as_bytes());
    out
}

/// SHA-256 liczony kryptografią OpenMLS (bez nowych zależności).
pub fn sha256_hex(bytes: &[u8]) -> Option<String> {
    use openmls::prelude::{HashType, OpenMlsCrypto, OpenMlsProvider};
    let provider = openmls_rust_crypto::OpenMlsRustCrypto::default();
    let digest = provider.crypto().hash(HashType::Sha2_256, bytes).ok()?;
    Some(digest.iter().map(|b| format!("{b:02x}")).collect())
}

/// Katalog mediów obok bazy aplikacji.
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn media_dir() -> Option<std::path::PathBuf> {
    // Nadpisanie przydaje się w testach i przy przenoszeniu danych.
    if let Some(dir) = std::env::var_os("SOULS_MEDIA_DIR") {
        return Some(std::path::PathBuf::from(dir));
    }
    Some(crate::store::data_dir()?.join("media"))
}

/// Odczyt pliku mediów po hashu.
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn read_file(hash: &str) -> Option<Vec<u8>> {
    // Hash jest zapisem hex z naszego własnego kodowania – ale i tak nie
    // pozwalamy na żadne separatory ścieżek z bazy.
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    std::fs::read(media_dir()?.join(hash)).ok()
}

/// Zapis pliku mediów (atomowo: plik tymczasowy + rename).
#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
fn write_file(hash: &str, bytes: &[u8]) -> bool {
    let Some(dir) = media_dir() else {
        return false;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let path = dir.join(hash);
    if path.exists() {
        return true;
    }
    let tmp = dir.join(format!("{hash}.tmp"));
    if std::fs::write(&tmp, bytes).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    std::fs::rename(&tmp, &path).is_ok()
}

/// Faktyczne bajty załącznika: z bazy albo z pliku na dysku.
///
/// `None`, gdy plik zniknął albo nie zgadza się z referencją (rozmiar lub
/// SHA-256) - wołający pokazuje wtedy brak załącznika, a nie puste bajty.
pub fn resolve(attachment: &Attachment) -> Option<Vec<u8>> {
    match attachment.external_ref() {
        #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
        Some((size, hash)) => {
            let bytes = read_file(hash)?;
            if bytes.len() as u64 != size || sha256_hex(&bytes).as_deref() != Some(hash) {
                return None;
            }
            Some(bytes)
        }
        #[cfg(any(target_arch = "wasm32", feature = "server"))]
        Some(_) => None,
        None => Some(attachment.data.clone()),
    }
}

/// Kopia załącznika z doczytanymi bajtami (do wysyłki i zapisu na dysk).
/// `None` zostawia referencję bez zmian - nie wysyłamy pustego pliku.
pub fn resolved(attachment: &Attachment) -> Option<Attachment> {
    let mut out = attachment.clone();
    out.data = resolve(attachment)?;
    Some(out)
}

/// Przenosi duże załączniki z bazy na dysk (idempotentnie).
/// Zwraca liczbę przeniesionych plików.
#[allow(unused_variables, unused_mut)]
pub fn externalize(state: &mut State) -> usize {
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
    {
        // Zaszyfrowana baza musi zostać samowystarczalna: media siedzą w niej,
        // a nie obok niej w jawnych plikach.
        if crate::store::has_session() {
            return 0;
        }
        let mut moved = 0;
        for message in state.messages.iter_mut() {
            let Some(attachment) = message.attachment.as_mut() else {
                continue;
            };
            if attachment.external_ref().is_some() || attachment.data.len() <= INLINE_LIMIT {
                continue;
            }
            let Some(digest) = sha256_hex(&attachment.data) else {
                continue;
            };
            let size = attachment.data.len() as u64;
            if !write_file(&digest, &attachment.data) {
                continue;
            }
            attachment.data = sentinel(size, &digest);
            moved += 1;
        }
        return moved;
    }
    #[cfg(any(target_arch = "wasm32", feature = "server"))]
    0
}

/// Wstawia media z powrotem do stanu (np. przed eksportem do jednego pliku).
pub fn inline_all(state: &mut State) {
    for message in state.messages.iter_mut() {
        let Some(attachment) = message.attachment.as_mut() else {
            continue;
        };
        if attachment.external_ref().is_none() {
            continue;
        }
        // Brak lub uszkodzony plik: referencja zostaje (do odzyskania), nie
        // podmieniamy jej na puste bajty.
        if let Some(bytes) = resolve(attachment) {
            attachment.data = bytes;
        }
    }
}

/// Czy stan odwołuje się do mediów na dysku? (szybki test przed klonowaniem)
pub fn has_external(state: &State) -> bool {
    state.messages.iter().any(|message| {
        message
            .attachment
            .as_ref()
            .is_some_and(|attachment| attachment.external_ref().is_some())
    })
}

/// Usuwa z dysku pliki, których żadna wiadomość już nie używa.
/// Pliki młodsze niż 24 h zostają – może odwoływać się do nich kopia `.bak`.
#[allow(unused_variables)]
pub fn gc(state: &State) {
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]
    {
        use std::collections::HashSet;
        let Some(dir) = media_dir() else {
            return;
        };
        let used: HashSet<&str> = state
            .messages
            .iter()
            .filter_map(|m| m.attachment.as_ref())
            .filter_map(|a| a.external_ref().map(|(_, h)| h))
            .collect();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        let now = std::time::SystemTime::now();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            // Zaszyfrowana baza trzyma media w środku - pliki obok niej są
            // zbędne i nie mogą czekać 24 h w jawnym katalogu.
            let max_age = if crate::store::has_session() {
                0
            } else {
                24 * 3600
            };
            let stale = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .map(|age| age.as_secs() > max_age)
                .unwrap_or(false);
            let referenced = used.contains(name);
            if !referenced && stale {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Zmienna środowiska jest wspólna dla wątków testowych - serializujemy
    /// testy, które ją ustawiają.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn sentinel_roundtrip() {
        let hash = "ab".repeat(32);
        let attachment = Attachment {
            name: "demo.bin".into(),
            mime: "application/octet-stream".into(),
            data: sentinel(1234, &hash),
        };
        let (size, parsed) = attachment.external_ref().expect("ref");
        assert_eq!(size, 1234);
        assert_eq!(parsed, hash);
        assert_eq!(attachment.size_bytes(), 1234);
        // Zwykłe bajty nie są referencją.
        let plain = Attachment {
            name: "a".into(),
            mime: "text/plain".into(),
            data: b"hello".to_vec(),
        };
        assert!(plain.external_ref().is_none());
        assert_eq!(plain.size_bytes(), 5);
    }

    #[test]
    fn externalize_then_inline_roundtrip() {
        use crate::model::Delivery;
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("souls-media-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // SAFETY: tylko ten test używa tej zmiennej; pozostałe testy nie
        // dotykają katalogu mediów, więc nie ma wyścigu.
        unsafe { std::env::set_var("SOULS_MEDIA_DIR", &dir) };

        let big = vec![7u8; INLINE_LIMIT + 100];
        let mut state = State::default();
        let id = state.add_message("i", "c", "plik", true, Delivery::Sent, None);
        let message = state.messages.iter_mut().find(|m| m.id == id).unwrap();
        message.attachment = Some(Attachment {
            name: "big.bin".into(),
            mime: "application/octet-stream".into(),
            data: big.clone(),
        });

        // Duży załącznik trafia na dysk, w bazie zostaje referencja.
        assert_eq!(externalize(&mut state), 1);
        let attachment = state
            .messages
            .iter()
            .find(|m| m.id == id)
            .unwrap()
            .attachment
            .clone()
            .unwrap();
        assert!(attachment.external_ref().is_some());
        assert_eq!(attachment.size_bytes(), big.len() as u64);
        assert!(attachment.data.len() < 100);
        assert_eq!(resolve(&attachment), Some(big.clone()));

        // Drugie wywołanie nic nie robi (idempotentne).
        assert_eq!(externalize(&mut state), 0);

        // Eksport do jednego pliku: media wracają do stanu.
        inline_all(&mut state);
        let attachment = state
            .messages
            .iter()
            .find(|m| m.id == id)
            .unwrap()
            .attachment
            .clone()
            .unwrap();
        assert!(attachment.external_ref().is_none());
        assert_eq!(attachment.data, big);

        let _ = std::fs::remove_dir_all(&dir);
        unsafe { std::env::remove_var("SOULS_MEDIA_DIR") };
    }

    #[test]
    fn missing_or_corrupted_media_resolves_to_none() {
        use crate::model::Delivery;
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("souls-media-integrity-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // SAFETY: serializowane przez ENV_LOCK.
        unsafe { std::env::set_var("SOULS_MEDIA_DIR", &dir) };

        let good = vec![3u8; INLINE_LIMIT + 10];
        let hash = sha256_hex(&good).expect("hash");
        let mut state = State::default();
        let id = state.add_message("i", "c", "plik", true, Delivery::Sent, None);
        state.messages.iter_mut().find(|m| m.id == id).unwrap().attachment = Some(Attachment {
            name: "big.bin".into(),
            mime: "application/octet-stream".into(),
            data: sentinel(good.len() as u64, &hash),
        });
        let attachment = state.messages.iter().find(|m| m.id == id).unwrap().attachment.clone().unwrap();

        // Pliku nie ma - żadnych pustych bajtów.
        assert_eq!(resolve(&attachment), None);
        assert_eq!(resolved(&attachment), None);

        // Plik jest, ale podmieniony (inna treść niż w referencji).
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(&hash), b"tampered").unwrap();
        assert_eq!(resolve(&attachment), None);

        // Eksport nie gubi referencji zepsutego media.
        inline_all(&mut state);
        let kept = state.messages.iter().find(|m| m.id == id).unwrap().attachment.clone().unwrap();
        assert!(kept.external_ref().is_some());

        // Właściwy plik wraca - rozmiar i hash się zgadzają.
        std::fs::write(dir.join(&hash), &good).unwrap();
        assert_eq!(resolve(&attachment), Some(good.clone()));
        assert_eq!(resolved(&attachment).map(|a| a.data), Some(good));

        let _ = std::fs::remove_dir_all(&dir);
        unsafe { std::env::remove_var("SOULS_MEDIA_DIR") };
    }

    #[test]
    fn export_bundles_media_into_one_file() {
        use crate::model::Delivery;
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("souls-media-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // SAFETY: serializowane przez ENV_LOCK.
        unsafe { std::env::set_var("SOULS_MEDIA_DIR", &dir) };

        let big = vec![9u8; INLINE_LIMIT + 50];
        let mut state = State::default();
        let id = state.add_message("i", "c", "plik", true, Delivery::Sent, None);
        state.messages.iter_mut().find(|m| m.id == id).unwrap().attachment = Some(Attachment {
            name: "big.bin".into(),
            mime: "application/octet-stream".into(),
            data: big.clone(),
        });
        assert_eq!(externalize(&mut state), 1);

        // Eksport to JEDEN plik: media z dysku muszą w nim być.
        let exported = crate::store::encode_export(&state, None).expect("eksport");
        // Na dysku zostaje tylko referencja...
        let on_disk = state.messages.iter().find(|m| m.id == id).unwrap();
        assert!(on_disk.attachment.as_ref().unwrap().external_ref().is_some());
        // ...ale zaimportowany plik ma pełne media.
        let imported = crate::store::decode_export(&exported, None).expect("import");
        let attachment = imported.messages.iter().find(|m| m.id == id).unwrap();
        assert_eq!(attachment.attachment.as_ref().unwrap().data, big);

        let _ = std::fs::remove_dir_all(&dir);
        unsafe { std::env::remove_var("SOULS_MEDIA_DIR") };
    }
}
