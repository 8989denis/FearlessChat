# Tests

This document describes the automated tests that exist in the repository, how to run them, and what they protect.

> Source of truth for CI is [`.github/workflows/ci.yml`](../.github/workflows/ci.yml).  
> For manual/device checks, see [TESTING.md](TESTING.md).

## Quick commands

```sh
# Main unit/integration-style test suite (desktop feature)
cargo test --features desktop

# Web relay tests (server feature)
cargo test --features server

# Web build smoke (compile check)
dx build --platform web

# Android compile check (CI does this on PRs)
dx build --platform android --target aarch64-linux-android
```

## CI coverage

| CI job | Platform | What it runs |
|---|---|---|
| `Testy` | Ubuntu | `cargo test --features desktop`, `cargo test --features server`, `dx build --platform web` |
| `Testy (Windows)` | Windows | `cargo test --features desktop` |
| `Kompilacja Android (arm64)` | Ubuntu | `dx build --platform android --target aarch64-linux-android` (debug, arm64) |
| `Clippy` | Ubuntu | `cargo clippy --all-targets --features desktop -- -D warnings` |
| `Formatowanie` | Ubuntu | `cargo fmt --all -- --check` |

## Test inventory (by module)

Counts below reflect `#[test]` functions in source (they may be feature-gated).

### `src/store.rs` (10 tests)
**Focus:** local database/storage correctness.
- Roundtrip/load/save behavior.
- Migrations (legacy/v4 paths).
- Corrupt/truncated/foreign data rejection.
- Overlapping saves / save sequencing.
- Save error reporting.
- Encrypted DB roundtrip and wrong-password handling.
- Export roundtrip (plain/encrypted).

### `src/model.rs` (21 tests)
**Focus:** app state/model rules.
- Contact/chat/message model behavior.
- Polls/votes behavior.
- Reactions/thoughts/stories-related state helpers.
- Import/export/state helper invariants (model-level).

### `src/messaging.rs` (7 tests)
**Focus:** messaging/protocol helpers.
- Envelope/message handling helpers.
- Group/channel/message routing-related logic (pure/unit-level where possible).

### `src/crypto.rs` (4 tests)
**Focus:** MLS crypto primitives/integration at crate level.
- Handshake and bidirectional messaging.
- Group key sharing / group decrypt behavior.
- Wrong-group cannot decrypt.
- State serialization/roundtrip.

### `src/media.rs` (3 tests)
**Focus:** media reference/storage behavior.
- `sentinel` roundtrip / size/ref parsing.
- Externalize + inline roundtrip (disk-backed media path).
- Export bundles media into one file.

Notes:
- Disk-media tests are gated with `#[cfg(all(not(target_arch = "wasm32"), not(feature = "server")))]` because server/web-relay build treats disk media as no-op.
- Tests that mutate env vars use a lock to avoid cross-test races.

### `src/platform/web/server.rs` (6 tests, `--features server`)
**Focus:** web relay protocol/safety guards.
- Kind numbers match app protocol.
- Postcard envelope roundtrip.
- Garbage envelope rejection.
- Session token format/uniqueness.
- API requires session cookie (`relay_token`).
- API rejects foreign `Origin` values (allows localhost/127.0.0.1 only).

### `src/components/markdown.rs` (9 tests)
**Focus:** markdown/tokenization/render helper behavior (safe formatting/link handling).

### `src/platform/desktop/linux.rs` (2 tests)
**Focus:** desktop Linux helper/update logic (pure parts).

### `src/network.rs` (2 tests)
**Focus:** network/protocol utility behavior.

### `src/clipboard.rs` (1 test)
**Focus:** clipboard helper behavior.

### `src/main.rs` (1 test)
**Focus:** app-level helper/smoke unit test.

## What is *not* covered by automated tests (yet)

- Real Nym mixnet end-to-end delivery over live network (requires network/runtime setup).
- Android UI/device behavior (camera/QR, notifications, SAF, lifecycle) — covered by manual checklist in [TESTING.md](TESTING.md).
- Desktop packaging/install/update flows on real OS targets (partially covered by build/release workflows, not functional E2E).
- Full UI rendering/interaction across all screens (only partial logic/unit coverage exists).

## Adding tests (guidelines)

- Put tests next to the code they validate (`mod tests` in the same file) unless there is a strong reason for integration tests.
- Prefer deterministic tests (no real network, no real time dependence unless controlled).
- For filesystem/env-dependent tests, isolate temp dirs and serialize shared env mutations.
- Gate platform-specific tests with `cfg` so `desktop`, `server`, and `wasm` builds remain meaningful.
- When changing protocol/storage formats, add/adjust roundtrip + migration/rejection tests.
