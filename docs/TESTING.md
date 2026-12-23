# Testing

Two layers: what CI can check automatically, and what a human (or an agent with
a device) has to check on real hardware.

## Automated (CI)

- `cargo test --features desktop` on **Ubuntu** and **Windows** - state model,
  store format and migrations, MLS crypto, media references, update semver.
- `cargo test --features server` - the web relay: session token, `Origin`
  check, postcard envelope roundtrip.
- `dx build --platform web` - the wasm target still compiles.
- `dx build --platform android --target aarch64-linux-android` on every pull
  request - the mobile code still compiles (debug APK, one ABI).
- The Nym crates compile their `sqlx` queries offline against the committed
  `.sqlx-nym` cache, because the pinned versions ship an incomplete `.sqlx`.
  Regenerate it with `scripts/nym_sqlx_prepare.sh` after a Nym update.
- Release workflow: Linux bundles (AppImage, deb, rpm), Windows bundles
  (exe, msi), Android arm64 APK, web archive.

## UI audit (web build)

Run `scripts/ui-audit.js` in the DevTools console of the web build (or through
a browser automation tool) on every screen. It checks each element for: an
accessible name, a title/aria-label on icon buttons, a hover rule for
interactive classes, a pointer cursor on enabled controls, labelled inputs,
loaded media, no duplicate ids and WCAG AA contrast (approximate when a
gradient sits behind the text). It prints a table of findings and returns
`{ url, counts, issues }`. The audit reported zero issues on the onboarding
screen after the last round of fixes.

The script deliberately has no dependencies: it is a plain browser snippet, so
it also runs against a file preview and needs no Node/browser runner in CI.

## Manual device checklist

Cannot be automated reliably; run it on every release.

### Android (arm64 phone)
- [ ] Install over the previous version (`adb install -r`) keeps the data.
- [ ] Identity and chats survive a force-stop and restart.
- [ ] Mixnet connects (status pill) and the Nym address stays the same.
- [ ] Send/receive a text message with a second device.
- [ ] Attach a file: the system picker opens (photos, documents).
- [ ] Change the chat wallpaper from a file.
- [ ] Record a voice message (permission dialog the first time) and play it.
- [ ] QR: save the invite as PNG; scan a QR with the camera.
- [ ] Enter inserts a new line by default; the setting switches to send.
- [ ] Hardware back: closes the chat / returns to Chats, does not kill the app.
- [ ] Keyboard: the composer stays above the keyboard.
- [ ] FLAG_SECURE: the screenshot is blocked when enabled, visible after
      turning it off in Me -> Accessibility (applies on resume).
- [ ] Accessibility: TalkBack reads the buttons; read-aloud works.

### Desktop (Linux)
- [ ] AppImage starts, the icon shows in the menu and taskbar.
- [ ] Self-update card appears only in the AppImage.
- [ ] Nym starts without the surb database error.

### Web
- [ ] Onboarding, self chat and media render; no console errors
      (except the dev-server websocket).

### Windows
- [ ] `cargo test --features desktop` in CI; exe/msi artifacts produced.
- [ ] Manual run on a real Windows machine (not yet available).
