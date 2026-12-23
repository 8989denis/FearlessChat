# Contributing to FearlessChat

Thanks for helping! This project is offline-first Rust, so a few rules keep it
healthy.

## Workflow

`stable` is protected: **never push directly to it**. Every change goes through:

1. Open an issue (bug / feature / chore template) or comment on an existing one.
2. Create a branch: `feat/short-name`, `fix/short-name`, `docs/...`.
3. Commit using [Conventional Commits](https://www.conventionalcommits.org/):
   `feat: ...`, `fix: ...`, `docs: ...`, `refactor: ...`, `test: ...`, `ci: ...`,
   `chore(release): vX.Y.Z`.
4. Open a pull request (English title and description) and fill the template.
5. CI must pass: `cargo test --features desktop` and the web build.

Maintainers review and squash-merge.

## Code rules

- **One responsibility per file**, UI in `src/views/`, data model in `src/model.rs`,
  crypto in `src/crypto.rs`. See [`docs/CODE_MAP.md`](docs/CODE_MAP.md).
- UI strings only through `tid!("key")`; add keys to `locales/pl-PL.ftl` and
  `locales/en-US.ftl` (other languages fall back to English).
- **Never break existing databases**: new fields go at the end of `State` with
  `#[serde(default)]`, or inside `State.ext` (MessagePack) for nested data.
- No new Cargo dependencies without a discussion in the issue – the project
  values small, auditable dependency trees.
- Media must never live inside the database when it can live on disk
  (`src/media.rs`).

## Language

Repository content (code, comments, docs, commit messages, issues, PRs) is in
**English**. The chat conversation with the maintainer can be Polish.

## License

By contributing you agree that your work is licensed under
`AGPL-3.0-or-later` (see [`LICENSE.md`](LICENSE.md)).
