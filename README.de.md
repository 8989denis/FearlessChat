# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=8989denis%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Privater+Messenger+in+Rust%3A+MLS-Ende-zu-Ende-Verschl%C3%BCsselung+%C3%BCber+das+Nym-Mixnet.&image=https%3A%2F%2Fraw.githubusercontent.com%2F8989denis%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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
- **Ende-zu-Ende-Verschlüsselung mit Forward Secrecy** (MLS). Gruppen nutzen echte gemeinsame MLS-Schlüssel: ein Chiffretext für alle Mitglieder.
- **Local-first-Speicherung.** Eine kompakte binäre Datenbank, optional mit Passwort verschlüsselt (ChaCha20-Poly1305 + iteriertes HKDF-SHA256).
- **Medien ohne Datenbank-Aufblähung.** Bilder, GIFs, Video und Audio werden in einem **Rust-WASM-Worker** komprimiert (verlustfreies WebP, AVIF/AV1, JPEG) und von Disk gestreamt.
- **Deine Sprache.** 12+ UI-Sprachen, Schriftgröße in px, Themes.

## Funktionen

- **1:1-Chats, MLS-Gruppen, Kanäle (nur Owner postet)**
- **Inline-Medien: Bild, GIF, Video, Audio; Dateikarten mit Text/JSON-Vorschau**
- **Antwort/Zitat, Bearbeiten, Löschen, Zustellstatus**
- **Stories (Text oder Foto/Video, TTL)**
- **Wallet-Karten, sensible Daten, mehrere Identitäten**
- **QR-Einladungen (`souls://chat/<nym address>`), Zwischenablage, Deep Links**

## Ausführen

Voraussetzungen: [Rust](https://rustup.rs) (stable) + `wasm32-unknown-unknown` Target.

```sh
dx serve --platform desktop
dx serve --platform web
dx serve --platform android
```

## Sicherheit & Datenschutz

- Ende-zu-Ende verschlüsselt: Inhalte sind nur auf den Geräten der Gesprächspartner lesbar.
- Transport-Privatsphäre: Mixnet verbirgt Metadaten.
- Keine Telemetrie, keine Analytics, keine Tracker.

Siehe [docs/threat-model.md](docs/threat-model.md) und [SECURITY.md](SECURITY.md).

## Mitmachen

Beiträge über Issues und Pull Requests - siehe [CONTRIBUTING.md](CONTRIBUTING.md). `stable` ist geschützt.

## Lizenz

GNU Affero General Public License v3.0 oder später (`AGPL-3.0-or-later`) - siehe [LICENSE.md](LICENSE.md).
