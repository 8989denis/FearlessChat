# FearlessChat

[![License: AGPL-3.0+](https://img.shields.io/badge/LICENSE-AGPL--3.0%2B-8b5cf6?style=for-the-badge)](LICENSE.md)
[![Rust](https://img.shields.io/badge/RUST-1.85%2B-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Dioxus](https://img.shields.io/badge/DIOXUS-0.7-664aff?style=for-the-badge)](https://dioxuslabs.com)
[![Platforms](https://img.shields.io/badge/ANDROID%20%7C%20LINUX%20%7C%20WEB-10b981?style=for-the-badge)](https://github.com/8989denis/FearlessChat)
[![CI](https://img.shields.io/github/actions/workflow/status/8989denis/FearlessChat/ci.yml?style=for-the-badge&label=CI)](https://github.com/8989denis/FearlessChat/actions)
[![Sponsor](https://img.shields.io/badge/SPONSOR-8989denis-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/8989denis)

**Private messaging that belongs to you.** Local-first: identities, contacts
and history live on your device. Messages travel through the **Nym mixnet** and
are end-to-end encrypted with **MLS (OpenMLS)** - there is no application
server that could read them, sell them or lose them.

Built in Rust + [Dioxus 0.7](https://dioxuslabs.com) for desktop, Android and
the web.

## Why FearlessChat?

- **No accounts, no phone number, no e-mail.** Your identity is a key on your
  device; you can have many of them and switch between them.
- **Anonymous transport.** Nym mixnet hides who talks to whom - no central
  server, no metadata pile.
- **End-to-end encryption with forward secrecy** (MLS). Groups use real MLS
  shared keys: one ciphertext for all members, not a fan-out of copies.
- **Local-first storage.** One compact binary database, optionally encrypted
  with a password (ChaCha20-Poly1305 + iterated HKDF-SHA256). Export/import
  your chats as a single (optionally password-protected) file.
- **Media without bloating the database.** Images, GIFs, video and audio are
  compressed in a **Rust WASM worker** (lossless WebP, AVIF/AV1, JPEG) and
  streamed from disk; the DB keeps only a small SHA-256 reference.
- **Your language.** 12+ UI languages, font size in px, themes.
- **Small dependency tree, auditable Rust.** No JS framework, no Node in your
  runtime.

## Features

- 1:1 chats, MLS groups (shared-key groups), channels (owner-only posting),
  community servers with channels
- inline media in bubbles: image, GIF, video, audio; file cards with
  text/JSON preview, fullscreen preview with zoom and frame export
- reply/quote, edit, delete, delivery status
- stories (text or photo/video, TTL)
- wallet cards, sensitive data, multiple identities
- QR invites (`souls://chat/<nym address>`), clipboard, deep links
- Android arm64 with minimal permissions (camera/microphone only for calls)

## Install

Download the latest release from
[Releases](https://github.com/8989denis/FearlessChat/releases):

- `fearlesschat-android-arm64.apk` - Android
- `fearlesschat-linux.tar.gz` - Linux desktop
- `fearlesschat-web.tar.gz` - web build (no mixnet)

## Build from source

Requirements: Rust 1.85+ (edition 2024), `dx` (Dioxus CLI 0.7), WebKitGTK on
Linux, Android SDK/NDK for Android builds.

```bash
dx serve --platform desktop   # desktop app
dx serve --platform web       # browser preview (no mixnet)
dx serve --platform android   # Android device/emulator
```

Or with the helper scripts:

```bash
./scripts/build.sh web
./scripts/build.sh desktop
./scripts/build.sh android          # release APK, runs icon/version fixup
```

The Rust image worker (WASM) is prebuilt in `worker/out/`; rebuild it with:

```bash
cd worker && ./build.sh
```

## Test

```bash
cargo test --features desktop
cargo check --features desktop
```

## Project structure

```
src/
├─ main.rs          # startup, souls:// scheme, i18n, APP_NAME
├─ model.rs         # State: identities, contacts, messages (+ tests)
├─ store.rs         # one binary DB file (souls.db) / localStorage on web
├─ media.rs         # media on disk (SHA-256 refs, export, GC)
├─ crypto.rs        # MLS identity, key packages, groups, encrypt/decrypt
├─ messaging.rs     # hello/welcome/mls protocol, send/receive
├─ network.rs       # envelope format + Nym mixnet backend
├─ state.rs         # network thread ↔ UI bridge, statuses
├─ nav.rs           # 5-module navigation + open chat
├─ views/           # screens: chats, chat window, discover, communities, me…
└─ components/      # avatars, QR, badges, modal
worker/             # Rust WASM image-compression worker
vendor/             # local rustls-platform-verifier patch (Android TLS)
locales/            # Fluent translations (.ftl)
docs/               # architecture and code map
```

## Security

Messages are end-to-end encrypted with MLS: every identity has an Ed25519 key
and every conversation is its own MLS group with forward secrecy. The key
handshake goes through the mixnet - no key server. The database can be
password-encrypted; media on disk is protected by the app's private directory.

This is an early version: the mixnet stores nothing for offline delivery (both
sides must be online). Don't use it yet for conversations that must stay
secret from someone with access to your device.

Found a vulnerability? Please read [SECURITY.md](SECURITY.md) and report it
privately.

## Contributing

All contributions go through issues and pull requests - see
[CONTRIBUTING.md](CONTRIBUTING.md). `main` is protected.

## Support the project

FearlessChat is built in the open. If it helps you, you can sponsor the work:
**[github.com/sponsors/8989denis](https://github.com/sponsors/8989denis)** - guided
by the FPS rule: *Freedom, Privacy & Safety*.

## License

GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`) - see
[LICENSE.md](LICENSE.md).
