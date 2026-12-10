# Phase 1 — status

Superseded on 2026-12-10: the draft described here was built, tested and measured. See the progress log in PLAN.md, docs/BENCHMARKS.md, and decisions D-018 to D-023 in docs/DECISIONS.md.

Verified at first build: the `allow-<command>` permission identifiers generated from `tauri_build::AppManifest`, a capability with no `core:*` permissions, and the production CSP all work in the release build (the window renders and all three commands respond).

Still open for Phase 1: NSIS installer size, cold-start measurement, `rust-toolchain.toml`, cargo-deny and cargo-audit runs, trimming Tauri's default Cargo features.
