# FearlessChat

Komunikator **local-first**: tożsamości, kontakty i historia rozmów żyją na
urządzeniu, a wiadomości idą przez **Nym mixnet** – bez własnego serwera
aplikacji. Zbudowany w Rust + [Dioxus 0.7](https://dioxuslabs.com) (desktop,
Android, podgląd web).

## Funkcje

- prywatne czaty 1:1 szyfrowane end-to-end przez **MLS (OpenMLS)**, z lokalną
  historią per tożsamość i kontakt
- grupy na **wspólnej grupie MLS** (jeden szyfrogram dla wszystkich) i kanały
  (pisze tylko właściciel), społeczności z serwerami
- media w dymkach (obraz, GIF, wideo, audio, pliki z podglądem tekstu/JSON),
  z powiększeniem, zoomem i zapisem klatki
- **kompresja obrazów w rustowym Web Workerze (WASM)**: WebP bezstratny,
  AVIF (AV1) i JPEG – najmniejszy wynik, poza wątkiem UI
- **strumieniowanie z dysku**: duże załączniki w katalogu `media/` obok bazy,
  w wiadomości tylko referencja (magic + rozmiar + SHA-256)
- baza w jednym binarnym pliku (Postcard) z opcjonalnym **hasłem**
  (ChaCha20-Poly1305 + iterowane HKDF-SHA256)
- eksport/import rozmów jako jeden plik binarny (opcjonalnie z hasłem)
- wiele tożsamości na jednym urządzeniu, kontakty i zaproszenia
  `souls://chat/<adres Nym>` (QR, schowek, deep link)
- 12+ języków interfejsu (Fluent), czcionka w px, motywy
- Android: arm64, minimalne uprawnienia (kamera/mikrofon tylko do rozmów)

## Uruchomienie

Wymagania: Rust 1.85+ (edition 2024), `dx` (Dioxus CLI 0.7), na Linuksie
biblioteki WebKitGTK dla desktopu.

```bash
dx serve --platform desktop   # aplikacja desktopowa
dx serve --platform web       # podgląd w przeglądarce (bez mixnetu)
dx serve --platform android   # wymaga Android SDK/NDK
```

W trybie web mixnetu nie ma: wiadomości zapisują się lokalnie i są oznaczone
jako „tylko lokalnie”.

### Rustowy worker obrazów

```bash
cd worker && ./build.sh   # wasm + glue wasm-bindgen → worker/out/
```

Wynik (`worker/out/*.js`, `*.wasm`) jest wkompilowany w aplikację.

## Testy

```bash
cargo test --features desktop   # logika stanu, protokołu, bazy, mediów
cargo check --features desktop
```

## Struktura

```
src/
├─ main.rs          # start, rejestracja souls://, i18n, APP_NAME
├─ model.rs         # State: tożsamości, kontakty, wiadomości (+ testy)
├─ store.rs         # jeden binarny plik bazy (souls.db) / localStorage web
├─ media.rs         # media na dysku (referencje SHA-256, eksport, sprzątanie)
├─ network.rs       # koperta protokołu + backend Nym mixnet
├─ state.rs         # most wątek sieciowy ↔ UI, statusy
├─ nav.rs           # nawigacja 5 modułów + otwarty czat
├─ views/           # ekrany: czaty, rozmowa, odkrywaj, społeczności, ja…
└─ components/      # awatary, QR, plakietki, modal
worker/             # rustowy WASM worker kompresji obrazów
vendor/             # lokalny patch rustls-platform-verifier (Android)
locales/            # tłumaczenia (Fluent)
docs/               # architektura i mapa kodu
```

## Bezpieczeństwo

Rozmowy są szyfrowane end-to-end przez **MLS (OpenMLS)**: każda tożsamość ma
klucz Ed25519, a każda rozmowa to osobna grupa MLS z forward secrecy. Handshake
kluczy idzie przez mixnet, bez serwera wymiany kluczy. Baza może być
zaszyfrowana hasłem; media na dysku są chronione przez uprawnienia systemowe
katalogu aplikacji.

To wczesna wersja: mixnet nie przechowuje wiadomości dla offline (obie strony
muszą być online). Nie używaj jeszcze do rozmów, które muszą pozostać tajne
wobec osób mających dostęp do urządzenia. Model zagrożeń opisuje
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## Licencja

GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`) – patrz
[`LICENSE.md`](LICENSE.md).
