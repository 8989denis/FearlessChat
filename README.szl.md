# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Prywatny+komunikat%C5%8Dr+w+Rust%3A+szyfrowanie+end-to-end+MLS+bez+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Prywatny komunikatōr, co noleży do Ciebie.** Local-first: tożsamości, kōntakty i historyjo sōm na Twojim maszyni. Wiadōmości idōm bez **mixnet Nym** i sōm szyfrowane end-to-end bez **MLS (OpenMLS)** - niy ma żodnego serwera aplikacyje, co by je mōg czytać, sprzedować abo stracić.

Zbudowane we Rust + [Dioxus 0.7](https://dioxuslabs.com) na desktop, Android i web.

## Po co FearlessChat?
- **Bez kōnt, bez numeru telefonu, bez e-maila.** Twoja tożsamość to klucz na Twojim maszyni.
- **Anōnimowy transport.** Mixnet Nym skrywo, fto z kim godo.
- **Szyfrowanie end-to-end z forward secrecy** (MLS).
- **Local-first przechowowanie.** Jedna kōmpaktowo baza, ôpcyjōnalnie zaszyfrowano hasłym.
- **Media bez rozdymywanio bazy.** Ôbrazy, GIF-y, wideo i audio sōm kōmpresowane we **Rust WASM workerze**.
- **Twoja gŏdka.** 12+ gŏdek UI, miara pisma w px, tymaty.

## Funkcyje
- **Czaty 1:1, grupy MLS, kanały**
- **Media w dymkach, podglōnd zbiorōw/tekstu/JSON, pełny ekran**
- **Ôdpowiydź/cytat, edycyjo, kasowanie, status dostarczeniŏ**
- **Relacyje (tekst abo foto/wideo, TTL)**
- **Karty portfela, wrażliwe dane, wiele tożsamości**
- **Zaproszynia QR (`souls://chat/<nym address>`), skopiowanie, deep linki**

## Zdrzuty ekranu

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## Sztartnij

Potrzebne: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## Pakety i wydania

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## Jak to funguje (krōtko)

1. Kożdo maszina twōrzi tożsamość MLS i publikuje swōj key package.
2. Przidajesz kōntakt bez adres Nym abo QR.
3. Handshake MLS ustalo wspōlny sekret; kożdo wiadōmość to szyfrogram MLS posłany bez mixnet Nym.
4. Wszyjsko je spamiyntane lokalnie; baza może być zaszyfrowano.

Bez rejestracyje. Bez katalogu używŏczōw. Bez serwera do złomanio.

## Architektura

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## Bezpieczyństwo i prywatność

- Szyfrowanie end-to-end.
- Prywatność transportu: mixnet skrywo metadane.
- Bez telemetrije, bez analityki, bez trackerōw.

Ôbejzdrzij [docs/threat-model.md](docs/threat-model.md) i [SECURITY.md](SECURITY.md).

## Wspōłtworzynie

Wkłŏd bez issues i pull requesty - ôbejzdrzij [CONTRIBUTING.md](CONTRIBUTING.md). `stable` je chrōniōny.

## Spōmōż projekt

FearlessChat je tworzōny ôtwarcie. Jak Ci pōmogo, możesz spōmōc: **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**.

## Licyncyjo

GNU Affero General Public License v3.0 abo nowszo (`AGPL-3.0-or-later`) - ôbejzdrzij [LICENSE.md](LICENSE.md).
