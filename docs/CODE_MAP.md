# Code map (for humans and AI models editing the project)

A short guide: where everything is and how data flows. The rule: **one place
of responsibility per file** - data models in `model.rs`, cryptography in
`crypto.rs`, UI in `views/`.

## Data flow

```
user click (views/*)
        │  write to Signal<State>
        ▼
   State (model.rs)  ── save ──►  store.rs  ──►  souls.db (postcard, binary)
        │                            │
        │                            └──► media/ (large attachments, SHA-256 refs)
        │  message send
        ▼
   messaging.rs  ── encrypt ──►  crypto.rs (MLS/OpenMLS)
        │                          │
        │  envelope (network.rs)   │ keys in Identity::mls_storage
        ▼                          ▼
   Nym mixnet (state.rs, native only)   Contact::mls_group_id
```

## Files

| File | Responsibility |
|---|---|
| `main.rs` | App startup, `souls://` scheme registration, i18n loading, `APP_NAME` (single source: `Cargo.toml`). |
| `model.rs` | **All state and rules**: `State`, `Identity`, `Contact`, `ChatMessage`, `StoryMessage`, `WalletCard`, `SensitiveData`, `MlsGroup`, `Extensions`, themes, services, helper methods and tests. |
| `store.rs` | Read/write of the `souls.db` database: Postcard v5, optional password encryption (ChaCha20-Poly1305 + iterated HKDF), v4 migration, legacy MessagePack v3 read, backup of corrupted files, export/import codecs. |
| `media.rs` | **Media on disk**: large attachments (> 32 KB) live in `media/` next to the database; the message holds only a reference (magic + size + SHA-256). Lazy loading, export inlines media back into one file, GC of unreferenced files. Password-protected databases stay self-contained (media inside). |
| `crypto.rs` | MLS: identity creation, KeyPackage, groups, encrypt/decrypt. |
| `messaging.rs` | hello/welcome/mls protocol, handshake, sending and receiving messages. |
| `network.rs` | Binary envelope (version 2), size limits, Nym backend. |
| `state.rs` | Global network signals (`NET_ADDRESS`, `NET_LAST_ERROR`), bridge to Nym. |
| `nav.rs` | Navigation: tabs, open chat, active service. |
| `components/` | Small reusable components: `Avatar`, `Badge`, `Markdown` (with GIFs), `Modal`, `QRCode`, `NetPill`. |
| `views/` | Screens: `chats` (list + stories + groups/channels), `chat_window` (conversation, media, wallpaper, calls, composer), `me` (settings sections + DB password), `discover` (services hub), `contacts`, `wallet`, `navbar`, `shell` (lock screen, history bridge), `onboarding`. |
| `assets/styling/app.css` | All styles: themes, chat wallpapers, media, stories, settings. |
| `worker/` | Separate crate: **Rust Web Worker** for image compression (WASM). `worker/build.sh` builds `out/*.js` + `out/*.wasm`, embedded by `chat_window.rs` with `include_str!`/`include_bytes!`. |
| `vendor/rustls-platform-verifier/` | Local replacement (Cargo patch) of the TLS verifier: Mozilla roots (`webpki-roots`) instead of the JVM bridge the original needs on Android (dx does not generate the Kotlin component). |
| `platform/desktop/linux.rs` | Self-update of the AppImage through GitHub Releases: `curl` for HTTPS, SHA-256 verification (OpenMLS), swap the running file and restart. Hidden where the package manager handles updates. |
| `scripts/` | `build.sh` (web/desktop/android), `release.sh` (semver bump + tag), `android-icons.sh` (real launcher icon + versionCode). |

## Platforms

- **Android** (`Dioxus.toml`): permissions in `[permissions]` (camera,
  microphone) and `[android.permissions]` (raw), `[android.application]
  large_heap = true`. Data directory: `/data/user/0/<package>/files`
  (`store::data_dir` - `ProjectDirs` points at unwritable paths on Android).
  The back button is handled through browser history (`shell.rs`).
  Never call `std::env::args()` on Android: the zygote process leaves garbage
  `argc/argv` (panic `capacity overflow`).
- **Desktop** (Linux): data in `~/.local/share/fearlesschat` (the old
  `soulschat` directory is migrated automatically), `.desktop` entry and
  hicolor icon are written at startup.

## Conventions

- **Database compatibility**: Postcard has no field names, so a new field in
  the middle of a struct breaks old databases. New top-level `State` fields go
  **at the end** with `#[serde(default)]`; nested metadata goes into
  `State.ext` (MessagePack, see `Extensions`). Never reorder existing fields.
- Dioxus signals are `Copy`; inside closures we copy them into `let mut x = x;`
  so the closure stays `Fn` instead of `FnMut`. In render paths prefer
  `state.read()` over `state()` when you don't need a cloned `State` (partial
  optimization landed; see #166 for remaining places).
- UI strings only through `tid!("key")`; keys are added to `locales/pl-PL.ftl`
  and `locales/en-US.ftl` (other languages fall back to English).
- Network limits: one mixnet packet is about 32 KB, so payloads are split into
  `CHUNK_DATA` (24 KB) chunks (messaging.rs). Local notes/self chat have no
  limit. Oversized images are compressed before sending instead of being
  rejected.
- Groups and channels: `Contact::is_group` / `is_channel`, `group_key`,
  `member_addresses` (Nym addresses of members) and `mls_group_id` (the shared
  MLS group). `messaging::start_group` creates **one MLS group** with all
  members (OpenMLS `add_members`), sends the same Welcome to everyone and a
  membership notice. Every message is encrypted **once**
  (`crypto::encrypt_in_group`) and sent to all addresses; the receiver
  recognizes the group by the `group_id` extracted from the MLS message
  (`crypto::message_group_id`) and routes it to the group contact
  (`\u{1}gr2…` / `\u{1}ch2…` prefixes). Channels: only the owner can post.
  Old fan-out groups keep working.
- Media: the file type is sniffed from the bytes (`sniff_mime`) because system
  file pickers often do not provide it. Each attachment is encoded ONCE and kept
  as a short blob URL (`window.__media`, cached in `media_done`, released when
  leaving the chat) instead of a huge data URL in the DOM - this is the key to
  smooth large chats, GIFs and wallpaper changes. Large attachments are
  **streamed from disk** (`media.rs`): the database keeps a 78-byte reference and
  the bytes are read only when previewed. Image compression runs in the
  **Rust Web Worker WASM** (`worker/`, `worker/build.sh` builds `out/*.js` +
  `out/*.wasm`, embedded in the app) with priority **AVIF (small/medium, skip
  GIF) → WebP lossless → JPEG fallback**. `IMAGE_WORKER_JS` (OffscreenCanvas)
  is only an emergency fallback. Preview: click an image or ⤢ → lightbox with
  zoom, frame export and our own fullscreen.
- The composer (`Composer`) has its own state, so typing does not re-render the
  history. Chat wallpaper: color, preset, image/GIF or video from a file
  (`Contact::wallpaper`: `#hex`, `img:<data url>`, `vid:<data url>`).
- Text/JSON attachments get a preview in the bubble with expand-to-full content.
- Stories: text or media (`img:`/`vid:` prefix in the body), TTL-based expiry.

## Known complex spots (refactor candidates)

1. `views/me.rs` – all sections in one component; split into `MeAccount`,
   `MeAppearance`, `MePrivacy`, `MeData` as it grows.
2. `views/chat_window.rs` – large component; media/lightbox and the wallpaper
   could move to `components/media.rs` and `components/wallpaper.rs`.
3. `discover.rs` – demo content (blog/news/profile) lives in the same file;
   move it out when a real content source appears.
4. `messaging.rs` – hand-rolled protocol; every envelope format change needs a
   version bump in `network.rs` and a roundtrip test.
