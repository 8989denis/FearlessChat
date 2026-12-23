# Mapa kodu (dla ludzi i modeli AI edytujących projekt)

Krótki przewodnik: gdzie co jest i jak płyną dane. Zasada: **jedno miejsce
odpowiedzialności na plik**, modele danych w `model.rs`, kryptografia w
`crypto.rs`, UI w `views/`.

## Przepływ danych

```
kliknięcie użytkownika (views/*)
        │  zapis do Signal<State>
        ▼
   State (model.rs)  ── zapis ──►  store.rs  ──►  souls.db (postcard, binarnie)
        │                              │
        │                              └──► media/ (duże załączniki, referencje SHA-256)
        │  wysyłka wiadomości
        ▼
   messaging.rs  ── encrypt ──►  crypto.rs (MLS/OpenMLS)
        │                          │
        │  envelope (network.rs)   │ klucze w Identity::mls_storage
        ▼                          ▼
   Nym mixnet (state.rs, tylko natywnie)   Contact::mls_group_id
```

## Pliki

| Plik | Odpowiedzialność |
|---|---|
| `main.rs` | Start aplikacji, rejestracja `souls://`, ładowanie i18n. |
| `model.rs` | **Cały stan i reguły**: `State`, `Identity`, `Contact`, `ChatMessage`, `StoryMessage`, `WalletCard`, `SensitiveData`, `MlsGroup`, motywy, usługi, pomocnicze metody i testy. |
| `store.rs` | Zapis/odczyt bazy `souls.db`: Postcard v4, opcjonalne szyfrowanie hasłem (ChaCha20-Poly1305 + iterowane HKDF), odczyt starego MessagePack v3, kopia uszkodzonych plików. |
| `media.rs` | **Media na dysku**: duże załączniki (> 32 KB) trzymane w `media/` obok bazy, w wiadomości tylko referencja (magic + rozmiar + SHA-256). Leniwe doczytywanie, eksport do jednego pliku wstawia media z powrotem do stanu, sprzątanie nieużywanych plików. Baza z hasłem zostaje samowystarczalna (media w środku). |
| `crypto.rs` | MLS: tworzenie tożsamości, KeyPackage, grupy, szyfrowanie/odszyfrowywanie. |
| `messaging.rs` | Protokół hello/welcome/mls, handshake, wysyłka i odbiór wiadomości. |
| `network.rs` | Koperta wersji 2 (binarna), limity rozmiaru. |
| `state.rs` | Globalne sygnały sieciowe (`NET_ADDRESS`, `NET_LAST_ERROR`), most do Nym. |
| `nav.rs` | Nawigacja: zakładki, otwarty czat, aktywna usługa. |
| `components/` | Małe komponenty wielokrotnego użytku: `Avatar`, `Badge`, `Markdown` (z GIF-ami), `Modal`, `QRCode`, `NetPill`. |
| `views/` | Ekrany: `chats` (lista + stories + grupy/kanały), `chat_window` (rozmowa, media, tło, połączenia, kompozytor), `me` (ustawienia w sekcjach + hasło bazy), `discover` (hub usług: Iskra, Social, Blog, News…), `contacts`, `wallet`, `navbar`, `shell` (ekran blokady), `onboarding`. |
| `assets/styling/app.css` | Wszystkie style: motywy, tła czatu, media, stories, ustawienia. |
| `worker/` | Osobny crate: **rustowy Web Worker** kompresji obrazów (WASM). `worker/build.sh` buduje `out/*.js` + `out/*.wasm`, które `chat_window.rs` wkompilowuje przez `include_str!`/`include_bytes!`. |
| `vendor/rustls-platform-verifier/` | Lokalny zamiennik (patch w `Cargo.toml`) weryfikatora TLS: korzenie Mozilli (`webpki-roots`) zamiast mostu JVM wymaganego przez oryginał na Androidzie (dx nie generuje komponentu Kotlin). |

## Platformy

- **Android** (`Dioxus.toml`): uprawnienia w `[permissions]` (kamera, mikrofon)
  i `[android.permissions]` (raw), `[android.application] large_heap = true`.
  Katalog danych: `/data/user/0/<pakiet>/files` (`store::data_dir` – `ProjectDirs`
  na Androidzie wskazuje nieużywalne ścieżki). Przycisk „wstecz” obsługiwany
  przez historię przeglądarki (`shell.rs`). Nie czytać `std::env::args()`
  na Androidzie – proces zygoty dziedziczy śmieciowe `argc/argv` (panika
  `capacity overflow`).

## Konwencje

- Każde nowe pole `State`/`Contact`/`Identity` dostaje `#[serde(default)]` →
  stare bazy dalej się czytają (postcard + serde).
- Sygnały Dioxusa są `Copy`; w domknięciach kopiujemy je do `let mut x = x;`,
  żeby domknięcie było `Fn`, a nie `FnMut`.
- Teksty UI wyłącznie przez `tid!("klucz")`; klucze dodajemy do
  `locales/pl-PL.ftl` i `locales/en-US.ftl` (reszta języków dziedziczy EN).
- Limity sieci: `MAX_TEXT_CHARS` (network.rs), 32 KB na załącznik przez mixnet
  (chat_window.rs). Lokalnie/notatki bez limitu. Za duże obrazy są zmniejszane
  (canvas) przed wysłaniem, zamiast odrzucane.
- Grupy i kanały: `Contact::is_group` / `is_channel`, `group_key`,
  `member_addresses` (adresy Nym członków) i `mls_group_id` (wspólna grupa MLS).
  `messaging::start_group` tworzy **jedną grupę MLS** z wszystkimi członkami
  (OpenMLS `add_members`), wysyła ten sam Welcome do wszystkich i informację
  o składzie. Każda wiadomość jest szyfrowana **raz** (`crypto::encrypt_in_group`)
  i wysyłana do wszystkich adresów; odbiór rozpoznaje grupę po `group_id`
  wyciągniętym z wiadomości MLS (`crypto::message_group_id`), a następnie
  kieruje ją do kontaktu-grupy (prefiks `\u{1}gr2…` / `\u{1}ch2…`).
  Kanał: tylko właściciel pisze. Stare grupy fan-out działają dalej.
- Media: typ pliku rozpoznawany po nagłówku bajtów (`sniff_mime`), bo systemowe
  okno wyboru pliku często go nie podaje. Każdy załącznik jest kodowany RAZ i
  trzymany jako krótki blob URL (`window.__media`, cache w `media_done`, zwalniany
  po wyjściu z rozmowy), a nie jako ogromny data URL w DOM - to klucz do
  płynności dużych czatów, GIF-ów i zmiany tapety. Duże załączniki są
  **strumieniowane z dysku** (`media.rs`): w bazie zostaje 78-bajtowa referencja,
  bajty są czytane dopiero przy podglądzie. Kompresja obrazów (skalowanie +
  WebP/JPEG) dzieje się w **rustowym Web Workerze WASM** (`worker/`,
  `worker/build.sh` buduje `out/*.js` + `out/*.wasm`, wkompilowane w aplikację);
  `IMAGE_WORKER_JS` (OffscreenCanvas) jest tylko awaryjnym fallbackiem.
  Podgląd: klik w obraz albo ⤢ → lightbox z zoomem, zapisem klatki i własnym
  pełnym ekranem.
- Kompozytor (`Composer`) ma własny stan, więc pisanie nie przerysowuje
  historii. Tło czatu: kolor, preset, obraz/GIF albo film z pliku
  (`Contact::wallpaper`: `#hex`, `img:<data url>`, `vid:<data url>`).
- Tekst/JSON w załączniku ma podgląd w dymku i rozwinięcie do pełnej treści.
- Baza: nowe pola struktur dopisujemy **na końcu** (Postcard nie zna nazw pól).

## Znane miejsca złożone (kandydaci do uproszczenia)

1. `views/me.rs` – wszystkie sekcje w jednym komponencie; przy dalszym
   rozroście rozbić na `MeAccount`, `MeAppearance`, `MePrivacy`, `MeData`.
2. `views/chat_window.rs` – duży komponent; media/lightbox i tło czatu można
   wydzielić do `components/media.rs` i `components/wallpaper.rs`.
3. `discover.rs` – treści demo (blog/news/profile) trzymane w tym samym pliku;
   przy prawdziwym źródle treści przenieść do osobnych modułów.
4. `messaging.rs` – protokół ręczny; każda zmiana formatu koperty wymaga
   podbicia wersji w `network.rs` i testu roundtrip.
