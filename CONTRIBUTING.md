# Contributing to FolderHue

Thanks for your interest. FolderHue is pre-alpha, so the most useful contributions right now are bug reports
against the preview, design feedback on [DESIGN.md](DESIGN.md), and focused pull requests for the phase that is
currently in progress (see [PLAN.md](PLAN.md)).

## Ground rules

- **Small, focused changes.** One topic per pull request, with tests.
- **Rust owns the logic.** Validation, rendering and file-system work belong in the Rust crates, not in the UI.
- **No new dependency without a reason.** State what it is for, its license, and what it costs in size.
  Licenses must fit the policy in [deny.toml](deny.toml).
- **No telemetry, no network calls at startup, no background processes.**
- **Tests never touch real folders.** Anything that creates or modifies folders must work only inside
  `fixtures/sandbox/`.
- **No third-party artwork** unless its license is verified and recorded in
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Do not submit proprietary or trademarked icons.

## Setup

See [Build from source](README.md#build-from-source). Before opening a pull request, run:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm run typecheck
npm run test
```

## Code style

- Rust: `rustfmt` defaults, Clippy clean, typed errors, no `unwrap`/`expect`/panics on external input,
  `unsafe` only in platform FFI with a written safety comment.
- TypeScript: strict mode, semantic and keyboard-accessible markup, no raw HTML/SVG injection.
- Performance claims in code comments, docs or pull requests must come with a measurement and its method.

## Commits and pull requests

- Write commit messages in the imperative mood ("Add ICO encoder", not "Added").
- Describe what changed, why, and how you tested it. Mention any behavior you could not test.
- By contributing you agree that your contribution is licensed under the Apache License 2.0.

## Reporting security issues

Do not use public issues for vulnerabilities. See [SECURITY.md](SECURITY.md).
