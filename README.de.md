# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Privater+Messenger+in+Rust%3A+MLS-Ende-zu-Ende-Verschl%C3%BCsselung+%C3%BCber+das+Nym-Mixnet.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Privates Messaging, das dir gehört.** Local-first: Identitäten, Kontakte
und Verlauf bleiben auf deinem Gerät. Nachrichten reisen über das **Nym-Mixnet** und
sind Ende-zu-Ende mit **MLS (OpenMLS)** verschlüsselt - es gibt keinen Anwendungsserver,
der sie lesen, verkaufen oder verlieren könnte.

Gebaut in Rust + [Dioxus 0.7](https://dioxuslabs.com) für Desktop, Android und Web.

## Warum FearlessChat?

- **Keine Konten, keine Telefonnummer, keine E-Mail.** Deine Identität ist ein Schlüssel auf deinem Gerät; du kannst mehrere haben und wechseln.
- **Anonymer Transport.** Das Nym-Mixnet verbirgt, wer mit wem spricht - kein zentraler Server, keine Metadaten-Sammlung.
- **Ende-zu-Ende-Verschlüsselung mit Forward Secrecy** (MLS). Gruppen nutzen echte gemeinsame MLS-Schlüssel: ein Chiffretext für alle Mitglieder, kein Fan-out von Kopien.
- **Local-first-Speicherung.** Eine kompakte binäre Datenbank, optional mit Passwort verschlüsselt (ChaCha20-Poly1305 + iteriertes HKDF-SHA256). Export/Import deiner Chats als eine (optional passwortgeschützte) Datei.
- **Medien ohne Datenbank-Aufblähung.** Bilder, GIFs, Video und Audio werden in einem **Rust-WASM-Worker** komprimiert (verlustfreies WebP, AVIF/AV1, JPEG) und von Disk gestreamt; die DB hält nur eine kleine SHA-256-Referenz.
- **Deine Sprache.** 12+ UI-Sprachen, Schriftgröße in px, Themes.
- **Kleiner Abhängigkeitsbaum, auditierbarer Rust.** Kein JS-Framework, kein Node in deiner Runtime.

## Funktionen

- **1:1-Chats, MLS-Gruppen (Shared-Key), Kanäle (nur Owner postet)**
- **Inline-Medien in Bubbles: Bild, GIF, Video, Audio; Dateikarten mit Text/JSON-Vorschau, Vollbildvorschau mit Zoom und Frame-Export**
- **Antwort/Zitat, Bearbeiten, Löschen, Zustellstatus**
- **Stories (Text oder Foto/Video, TTL)**
- **Wallet-Karten, sensible Daten, mehrere Identitäten**
- **QR-Einladungen (`souls://chat/<nym address>`), Zwischenablage, Deep Links**
- **Android arm64 mit minimalen Berechtigungen (Kamera/Mikrofon für Anrufe, Benachrichtigungen; Dateien via SAF)**

## Screenshots

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat Sperrbildschirm (Desktop)" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat Onboarding (Desktop)" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat Kontaktliste (Desktop)" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat Profil und Einstellungen (Desktop)" />
</div>

## Ausführen

Voraussetzungen: [Rust](https://rustup.rs) (stable) + `wasm32-unknown-unknown` Target (`rustup target add wasm32-unknown-unknown`).

```sh
# Desktop
dx serve --platform desktop

# Web (Browser)
dx serve --platform web

# Android (benötigt Dioxus Android Toolchain + NDK, siehe docs/android.md)
dx serve --platform android
```

## Pakete & Releases

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - gebaut von [`.github/workflows/release.yml`](.github/workflows/release.yml) bei `v*` Tags.
- **Flathub**: Manifest in `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## So funktioniert es (kurz)

1. Jedes Gerät erstellt eine MLS-Identität und veröffentlicht sein Key-Package.
2. Du fügst einen Kontakt per Nym-Adresse oder QR-Code hinzu.
3. Ein MLS-Handshake erstellt ein gemeinsames Geheimnis; jede Nachricht ist ein MLS-Ciphertext über das Nym-Mixnet (`mixnet` / Sphinx).
4. Alles wird lokal gespeichert; die Datenbank kann at-rest verschlüsselt werden.

Keine Registrierung. Kein Benutzerverzeichnis. Kein Server zum Kompromittieren.

## Architektur

| Schicht | Technologie |
|---|---|
| UI | Dioxus 0.7 (Rust, eine Codebasis für Desktop/Android/Web) |
| E2E-Krypto | OpenMLS (RFC 9420) - Forward Secrecy, Post-Compromise Security |
| Transport | Nym SDK (`mixnet`) - anonyme Sphinx-Pakete |
| Speicherung | lokale Binärdatei (postcard) + Content-adressierte Blob-Dateien; optionale DB-Verschlüsselung |
| Medienkompression | Rust `image` + `webp` + `ravif` (AVIF) in einem WASM-Worker, außerhalb des UI-Threads |

## Sicherheit & Datenschutz

- Ende-zu-Ende verschlüsselt: Inhalte sind nur auf den Geräten der Gesprächspartner lesbar.
- Transport-Privatsphäre: das Mixnet verbirgt Metadaten (wer mit wem, wann, wie oft).
- Keine Telemetrie, keine Analytics, keine Tracker von Drittanbietern.
- Größen-/Strukturlimits für Nachrichten, Dateinamen-Sanitization, Medien außerhalb der DB.

Siehe Threat Model: [docs/threat-model.md](docs/threat-model.md). Security-Meldungen: [SECURITY.md](SECURITY.md).

## Mitmachen

Beiträge über Issues und Pull Requests - siehe [CONTRIBUTING.md](CONTRIBUTING.md). `stable` ist geschützt.

## Projekt unterstützen

FearlessChat wird offen entwickelt. Wenn es dir hilft, kannst du die Arbeit unterstützen:
**[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)** - geleitet von der FPS-Regel: *Freedom, Privacy & Safety*.

## Lizenz

GNU Affero General Public License v3.0 oder später (`AGPL-3.0-or-later`) - siehe [LICENSE.md](LICENSE.md).
