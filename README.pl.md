# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Prywatny+komunikator+w+Rust%3A+szyfrowanie+end-to-end+MLS+przez+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

[![GitHub Stars](https://www.shieldcn.dev/github/stars/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/stargazers)
[![GitHub Forks](https://www.shieldcn.dev/github/forks/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/forks)
[![Watchers](https://www.shieldcn.dev/github/watchers/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/watchers)
[![Branches](https://www.shieldcn.dev/github/branches/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/branches)
[![Contributors](https://www.shieldcn.dev/github/contributors/Secure-Your-Soul/FearlessChat?theme=emerald&variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/graphs/contributors)
[![Last commit](https://www.shieldcn.dev/github/last-commit/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/commits/stable/)
[![Open issues](https://www.shieldcn.dev/github/open-issues/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/issues)
[![Open PRs](https://www.shieldcn.dev/github/open-prs/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/pulls)
[![Merged PRs](https://www.shieldcn.dev/github/merged-prs/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/pulls?q=is%3Apr+state%3Amerged)
[![Release](https://www.shieldcn.dev/github/release/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/releases/latest)
[![CI](https://www.shieldcn.dev/github/ci/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/actions/workflows/ci.yml?query=branch%3Astable)
[![License](https://www.shieldcn.dev/github/license/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/blob/stable/LICENSE.md)

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.pl.md">Polski</a> |
  <a href="README.pt-BR.md">Português (Brasil)</a> |
  <a href="README.ru.md">Русский</a> |
  <a href="README.szl.md">Ślōnski</a> |
  <a href="README.uk.md">Українська</a> |
  <a href="README.zh-CN.md">中文（简体）</a> |
  <a href="README.zh-TW.md">中文（繁體）</a>
</p>


</div>

**Prywatny komunikator, który należy do Ciebie.** Local-first: tożsamości, kontakty
i historia żyją na Twoim urządzeniu. Wiadomości podróżują przez **mixnet Nym** i
są szyfrowane end-to-end przez **MLS (OpenMLS)** - nie ma serwera aplikacji,
który mógłby je czytać, sprzedawać albo utracić.

Zbudowany w Rust + [Dioxus 0.7](https://dioxuslabs.com) na desktop, Android i web.

## Dlaczego FearlessChat?

- **Bez kont, bez numeru telefonu, bez e-maila.** Twoja tożsamość to klucz na Twoim
  urządzeniu; możesz mieć ich wiele i przełączać się między nimi.
- **Anonimowy transport.** Mixnet Nym ukrywa, kto z kim rozmawia - bez centralnego
  serwera, bez stosu metadanych.
- **Szyfrowanie end-to-end z forward secrecy** (MLS). Grupy używają prawdziwych
  wspólnych kluczy MLS: jeden szyfrogram dla wszystkich członków, bez fan-outu kopii.
- **Przechowywanie local-first.** Jedna kompaktowa baza binarna, opcjonalnie szyfrowana
  hasłem (ChaCha20-Poly1305 + iterowany HKDF-SHA256). Eksport/import czatów jako jeden
  (opcjonalnie chroniony hasłem) plik.
- **Media bez puchnięcia bazy.** Obrazy, GIF-y, wideo i audio są kompresowane w
  **workerze Rust WASM** (bezstratny WebP, AVIF/AV1, JPEG) i strumieniowane z dysku;
  baza trzyma tylko małą referencję SHA-256.
- **Twój język.** 12+ języków interfejsu, rozmiar czcionki w px, motywy.
- **Małe drzewo zależności, audytowalny Rust.** Bez frameworka JS, bez Node w runtime.

## Funkcje

- **Czaty 1:1, grupy MLS (wspólny klucz), kanały (postowanie tylko właściciela)**
- **media w dymkach: obraz, GIF, wideo, audio; karty plików z podglądem
  tekstu/JSON, podgląd pełnoekranowy z zoomem i eksportem klatki**
- **odpowiedź/cytat, edycja, usuwanie, status dostarczenia**
- **relacje (tekst lub foto/wideo, TTL)**
- **karty portfela, wrażliwe dane, wiele tożsamości**
- **zaproszenia QR (`souls://chat/<adres nym>`), schowek, deep linki**
- **Android arm64 z minimalnymi uprawnieniami (kamera/mikrofon do połączeń, powiadomienia; pliki przez SAF)**

## Zrzuty ekranu

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="Ekran blokady FearlessChat (desktop)" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="Onboarding FearlessChat (desktop)" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="Lista kontaktów FearlessChat (desktop)" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="Profil i ustawienia FearlessChat (desktop)" />
</div>

## Uruchomienie

Wymagania: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`
(`rustup target add wasm32-unknown-unknown`).

```sh
# desktop
dx serve --platform desktop

# web (przeglądarka)
dx serve --platform web

# Android (wymaga Dioxus Android toolchain + NDK, patrz docs/android.md)
dx serve --platform android
```

## Pakiety i wydania

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS
  (Windows), `.apk` (Android arm64) - budowane przez
  [`.github/workflows/release.yml`](.github/workflows/release.yml) po tagach `v*`.
- **Flathub**: manifest w `flatpak/pl.secureyoursoul.FearlessChat.yml` (wydania
  desktop są publikowane na Flathubie; aktualizacje przez
  [`.github/workflows/flatpak.yml`](.github/workflows/flatpak.yml)).

## Jak to działa (w skrócie)

1. Każde urządzenie tworzy tożsamość MLS i publikuje swój pakiet kluczy.
2. Kontakt dodajesz przez adres Nym lub kod QR.
3. Handshake MLS ustala współdzielony sekret; każda wiadomość to szyfrogram MLS
   wysyłany przez mixnet Nym (`mixnet` / Sphinx).
4. Wszystko jest zapisywane lokalnie; baza może być zaszyfrowana na dysku.

Bez rejestracji. Bez katalogu użytkowników. Bez serwera do złamania.

## Architektura

| Warstwa | Technologia |
|---|---|
| UI | Dioxus 0.7 (Rust, jeden kod na desktop/Android/web) |
| Szyfrowanie E2E | OpenMLS (RFC 9420) - forward secrecy, post-compromise security |
| Transport | Nym SDK (`mixnet`) - anonimowe pakiety Sphinx |
| Przechowywanie | lokalny plik binarny (postcard) + pliki blobów treści; opcjonalne szyfrowanie całej bazy |
| Kompresja mediów | Rust `image` + `webp` + `ravif` (AVIF) w workerze WASM, poza wątkiem UI |

## Bezpieczeństwo i prywatność

- Szyfrowanie end-to-end: treść jest czytelna tylko na urządzeniach rozmówców.
- Prywatność transportu: mixnet ukrywa metadane (kto z kim, kiedy, jak często).
- Brak telemetrii, brak analityki, brak zewnętrznych trackerów.
- Limity rozmiaru/struktury wiadomości, sanityzacja nazwy pliku, media poza bazą.

Szczegóły modelu zagrożeń: [docs/threat-model.md](docs/threat-model.md).
Polityka zgłaszania podatności: [SECURITY.md](SECURITY.md).

## Współtworzenie

Wszystkie zmiany idą przez issues i pull requesty - zobacz
[CONTRIBUTING.md](CONTRIBUTING.md). Gałąź `stable` jest chroniona.

## Wesprzyj projekt

FearlessChat jest tworzony otwarcie. Jeśli Ci pomaga, możesz wesprzeć rozwój:
**[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)** - zgodnie
z zasadą FPS: *Freedom, Privacy & Safety*.

## Licencja

GNU Affero General Public License v3.0 lub późniejsza (`AGPL-3.0-or-later`) - zobacz
[LICENSE.md](LICENSE.md).
