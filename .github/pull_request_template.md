# Pull request

## What does this PR do?
Short description of the change and why.

## Related issue
Closes #...

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Refactor / cleanup
- [ ] Documentation
- [ ] Build / CI

## How was it tested?
- [ ] `cargo test --features desktop`
- [ ] `dx build --platform web`
- [ ] Android build / real device
- [ ] Not tested (explain why)

## Screenshots (UI changes)
Before / after.

## Checklist
- [ ] UI strings go through `tid!()` and exist in `locales/pl-PL.ftl` and `locales/en-US.ftl`
- [ ] No new dependencies without a reason (offline-first project)
- [ ] Existing databases keep working (`#[serde(default)]`, new fields at the end of `State`, or `State.ext`)
- [ ] Docs (`docs/CODE_MAP.md`) updated if the structure changed
