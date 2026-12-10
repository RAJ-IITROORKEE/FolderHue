# Architecture decision log

| Decision | Status | Reason / revisit condition |
|---|---|---|
| FoldRune name | Proposed | Distinct provisional name; trademark and repo check before release |
| Rust core + Tauri v2, React/TS | Proposed | Productive thin UI; native UI spike if total RAM/startup budget fails |
| Windows 11 x64 first | Proposed | Keep scope focused; no cross-platform promises until adapter work |
| Offline first, explicit Iconify search | Proposed | Privacy and no network dependency |
| Classic context integration later | Proposed | MVP stability; no COM in Explorer until verified |
| Apache-2.0 for original code | User requirement | Preserve all upstream notices/licenses |
| Guest isolation | Required for shell | Vector Windows shell not OS-confined |

Add dated decisions, options, measurements, and owner approval. No claims of completed phases.

## 2026-12-10 — Phase 0 proposals (awaiting owner approval; see docs/PHASE0_PREFLIGHT.md)

| ID | Decision | Status | Reason / revisit condition |
|---|---|---|---|
| D-001 | Workspace root = `D:\FoldRune` (owner-named) | Pending owner confirmation | Differs from documented `C:\Work\foldrune`; acceptable only if inside confirmed guest and not a reparse point |
| D-002 | Shell/network execution blocked until guest isolation confirmed | In force | Session context suggests a personal host; AGENTS.md §1 fail-closed |
| D-003 | Crates: core, render, library, platform; `foldrune-cli` deferred to Phase 4; dev-only `xtask` for icon ingestion | Proposed | Fewer crates in Phase 1; CLI needed for headless apply and perf measurement later |
| D-004 | Preview transport = raw PNG bytes via `tauri::ipc::Response` + Blob URL; CSP `img-src 'self' blob:` | Proposed | Avoid base64/JSON copies; no SVG/HTML injection |
| D-005 | Folder picker invoked from Rust only; no dialog/fs/shell/http capabilities exposed to JS | Proposed | Minimal capability surface |
| D-006 | Single render worker, newest-wins cancellation, blake3-keyed LRU (≤16 MiB RAM / ≤32 MiB disk) | Proposed | PERFORMANCE.md cache budget |
| D-007 | ICO sizes 16/24/32/48/64/128/256, PNG-compressed frames by default | Proposed; verify in Explorer (Phase 4) | Size; BMP fallback if shell rendering requires |
| D-008 | In-icon text font: OFL-1.1 subset (Inter or Noto Sans); usvg `text` feature vs pre-baked glyph paths decided by measurement | Open (Phase 2) | Binary size vs flexibility |
| D-009 | Icon ingestion from pinned Iconify JSON packages or upstream releases via Rust `xtask` using runtime sanitizer | Proposed | Same validation path; provenance recorded; no Node code shipped |
| D-010 | Online HTTP client chosen by measured footprint (`ureq`+rustls candidate) | Open (Phase 5) | Avoid heavy async stack |
| D-011 | Golden test inputs in `tests/fixtures/` (INI samples as `*.ini.txt`); `fixtures/sandbox/` runtime-only | Proposed | `.gitignore` excludes `desktop.ini` and sandbox contents |
| D-012 | cargo-deny license allowlist: MIT, Apache-2.0 (+LLVM-exception), BSD-2/3, ISC, Zlib, Unicode, CC0-1.0, MPL-2.0 (review); deny copyleft/unknown/git sources | Proposed | Apache-2.0 distribution compatibility |
| D-013 | NSIS per-user (`currentUser`), WebView2 `downloadBootstrapper`, no MSI initially, unsigned with disclosed SmartScreen caveat | Proposed | DESIGN/DEV_SETUP |
| D-014 | Owner's "continue" (2026-12-10) treated as approval of design-only Phase 1 drafting, not as isolation confirmation or command approval | In force | Fail closed; explicit confirmation of PHASE0_PREFLIGHT §3 still required before any command |
| D-015 | App commands declared in the Tauri ACL via `tauri_build::AppManifest` and granted only to window `main`; no `core:*` permissions | Proposed; verify at first build | Deny-by-default IPC scoped to the intended window |
| D-016 | Phase 1 preview is a static UI-drawn placeholder colored by backend-normalized values; real previews are Rust-rasterized PNG from Phase 2 | Proposed | No raster dependencies before the render crate exists |
| D-017 | Manifests carry semver ranges until the first approved lock generation; exact versions pinned and license-checked then | Proposed | No network used, so no version could be verified |
| D-018 | Owner waiver (2026-12-10, "yes I authorise you to create those requirements into the existing workspace"): agent may run commands on this machine with the working directory at `D:\FoldRune`, without confirmed guest isolation | Owner decision; agent recommended against | Residual risk accepted by owner: build scripts and package installs run with the user account's access. All other rules stay in force: no outside-root access, no system-wide installs, no elevation or registry changes, per-step approval for every network/install command, fixtures-only testing |
| D-019 | Standing Development Authorization (owner, 2026-12-10): routine project-local dependency installation, compilation, testing, debugging and optimization inside `D:\\FoldRune` no longer need per-command approval; Step 1 (git init, lock generation) approved | Owner decision | Owner supplied the exact section text for AGENTS.md (replacing the agent's first draft); CLAUDE.md, DEV_SETUP.md, PLAN.md, SECURITY.md and the six skills aligned by appending dated amendments. Privacy and workspace boundaries unchanged. |
| D-020 | Startup is measured from `main()` to the first committed UI render via an app-reported `ui_ready` signal, enabled only by `FOLDRUNE_BENCH`; memory is the private working set of the app's own process tree | In force | Deterministic signal that does not depend on window visibility; process-tree walk rejects recycled process IDs |
| D-021 | WebView2 profile data for development and measurement runs is redirected to `.local/webview2`; npm uses a workspace-local user config | In force | Keeps runtime data and configuration inside the workspace |
| D-022 | `rust-toolchain.toml` not created yet; builds use the installed stable 1.97.1 | Open | An exact pin could make rustup download a toolchain from static.rust-lang.org, which is not an approved destination |
| D-023 | Phase 1 baseline: memory target met (91.7 MiB), warm startup target missed (median 1317 ms, best 557 ms, on a machine in use). Tauri stays; startup work precedes any UI-framework change | Proposed | Re-measure on an idle machine; candidates are trimming Tauri features, a smaller UI runtime than React DOM, and release-profile variants |
| D-024 | Owner approved `github.com` for the Tauri bundler's NSIS download (2026-12-10) | Owner decision | The bundler caches NSIS in the user's local application-data folder (`tauri` cache), which cannot be redirected into the workspace; treated as part of this approval |
| D-025 | Owner instructed publication: create the public GitHub repository with the owner's authenticated GitHub CLI, push, and publish a release (2026-12-10) | Owner decision | v0.0.1 is published as a **pre-release** of the application shell only, unsigned. Commits use the account's GitHub no-reply address instead of the personal e-mail found in the global git identity; owner can change this |
| D-026 | Product direction (owner, 2026-12-10): after install, the main entry point is the folder right-click menu, opening options to choose/search an icon, adjust color and position, upload custom SVG and further customization | Owner decision | Classic per-user context-menu verb is moved from Phase 5 into Phase 4 and opens the FoldRune editor for the clicked folder. The verb is registered and removed by the installer the owner runs (HKCU only); the agent still performs no registry writes. On Windows 11 a classic verb appears under "Show more options"; a top-level entry needs a packaged shell extension (later phase) |
| D-027 | Distribution carries `LICENSE`, `NOTICE` and `THIRD_PARTY_LICENSES.txt` (generated by `scripts/collect-licenses.mjs`) as installer resources | In force | Meets attribution duties of MIT/Apache/BSD/MPL dependencies; five packages ship no license file of their own and rely on their declared SPDX license |
