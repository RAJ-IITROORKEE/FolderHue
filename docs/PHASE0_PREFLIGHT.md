# Phase 0 — Workspace preflight, design review, threat model

Date: 2026-12-10. Status: **AWAITING OWNER GATE**. Nothing has been executed, installed, downloaded or scaffolded. No builds, tests or benchmarks exist; every number below is a target or an open question, not a result.

## 1. Documents reviewed (read-only, inside root)
AGENTS.md, CLAUDE.md, MASTER_PROMPT.md, README.md, DESIGN.md, PLAN.md, SECURITY.md, PERFORMANCE.md, DEV_SETUP.md, LICENSE (listed only), NOTICE, THIRD_PARTY_NOTICES.md, .gitignore, docs/SOURCES.md, docs/DECISIONS.md, docs/BENCHMARKS.md, and all six `.claude/skills/*/SKILL.md` (workspace-safety, tauri-desktop, rust-performance, icon-library, windows-shell, verification-release). No conflicting instructions found between them.

## 2. Workspace boundary
- Owner-named root: `D:\FoldRune`. Only the root and its own subfolders were listed (16 root entries, `docs/`, `.claude/skills/`, `fixtures/sandbox/` containing only `.gitkeep`). No `.git` directory exists.
- Not verified (would need a command): whether `D:\FoldRune` or any parent is a junction/reparse point, or whether `D:` is a mapped/shared drive. **Owner must confirm.**
- Differs from the documented example (`C:\Work\foldrune` inside a guest). Acceptable only if the owner confirms `D:\FoldRune` is the agreed root **inside the isolated guest**.
- Vector's own session defaults (a scratch folder under the user profile and a "user files" folder under OneDrive) are **outside** the root. The agent will not use them. Every file and output goes under `D:\FoldRune`, and every command will pass `cwd` explicitly.

## 3. Isolation status — BLOCKED for shell execution
- Owner confirmation of guest isolation has **not** been given.
- Vector's session context (not a probe) shows a user-profile/OneDrive-style document path and other desktop CAD applications registered on this machine. That is consistent with a **personal host, not a dedicated guest**. Until the owner confirms otherwise, the agent stays in text/design-only mode: no shell, Python, package manager, git, network or app integrations.
- Required owner confirmations (SECURITY.md §1–5):
  1. This is a dedicated, non-admin Windows 11 x64 guest (VM) with no personal data, accounts, synced folders, credentials, SSH or Git authentication.
  2. Host shares, clipboard and drag-and-drop sync, USB passthrough and host/LAN service access are disabled; NAT/firewall limits the guest to approved endpoints.
  3. `D:\FoldRune` is a real directory (not a junction) on a guest-local disk, opened as the only workspace root.
  4. Vector auto-approval is off and outside-path, command and network actions are set to ask/deny. No MCP servers or global skills are configured.
  5. Prerequisites were installed manually by the owner (see §7), with exact versions reported by the owner.

## 4. Proposed architecture (refines DESIGN.md; no change to security contract)
```
D:\FoldRune\
  Cargo.toml (workspace, resolver 3 or 2 per toolchain), Cargo.lock, rust-toolchain.toml
  crates/foldrune-core       pure model: StyleRecipe, IconRef, validation, canonical JSON + blake3 hash, typed errors. No I/O.
  crates/foldrune-render     usvg/resvg/tiny-skia: SVG sanitizer (allowlist), template+emblem+text composition, PNG import (bounded), ICO encoder, bounded LRU cache
  crates/foldrune-library    compact offline catalog (build-time generated), search index, provenance/license records
  crates/foldrune-platform   PlatformAdapter trait + MockAdapter (tests) + cfg(windows) adapter (Phase 4); journal/undo
  crates/foldrune-cli        DEFERRED to Phase 4 (headless apply/restore + perf harness without WebView)
  xtask/                     dev-only Rust tool: icon-pack ingestion → sanitized, deduped catalog + NOTICE generation
  src-tauri/                 thin bridge: typed commands only, single window, no FS/shell/HTTP plugins exposed to JS
  src/                       React + TS + Vite UI (strict TS), selective shadcn components, virtualized grid
  assets/templates/          original folder silhouettes (SVG, authored in-repo)
  assets/icons/              generated catalog + per-collection LICENSE files + provenance manifest
  tests/fixtures/            committed golden/malformed inputs (NOT fixtures/sandbox, which .gitignore excludes)
  fixtures/sandbox/          runtime-only synthetic folders for platform tests (ignored by git)
  .local/                    cargo home, npm cache, tmp, tools (ignored)
```
Key choices:
- **IPC**: commands from DESIGN.md only (`pick_folders`, `preview_recipe`, `search_local_icons`, `plan_apply`, `apply_plan`, `cancel_job`, `undo`, `get_preferences`; `search_online_icons` in Phase 5). Paths stay in Rust behind opaque `FolderHandle` IDs. Previews return raw PNG bytes through `tauri::ipc::Response` (no base64 or JSON copy). They are shown through a Blob URL; the CSP allows `img-src 'self' blob:` and nothing remote.
- **Folder picker**: called from Rust (tauri-plugin-dialog Rust API or `rfd`, chosen by dependency footprint). No dialog/fs capability is granted to the frontend.
- **Rendering**: one bounded worker thread, newest-wins queue with a generation counter for cancellation. Content-addressed cache keyed by `blake3(recipe canonical bytes, size)`, ≤16 MiB decoded in memory and ≤32 MiB on disk.
- **ICO**: 16/24/32/48/64/128/256. Small sizes stored as PNG frames (BMP fallback only if Explorer testing shows a need) to keep files small. Validated on the guest in Phase 4.
- **Text inside icon**: needs a bundled, license-cleared font (no user font enumeration). Candidates are a Latin subset of Inter or Noto Sans (OFL-1.1). Options are usvg's `text` feature (fontdb + rustybuzz, which costs binary size) or build-time glyph-to-path conversion for a fixed character set. To be decided by a measured size comparison in Phase 2.
- **Icon library**: pinned Iconify JSON packages (`@iconify-json/lucide`, `@iconify-json/tabler`, `@iconify-json/fluent`) or upstream release archives, ingested by `xtask`. That keeps the same Rust sanitizer and dedupe path as runtime imports, so no Node ingestion code ships. The catalog is lazily decoded per collection and the grid is virtualized.
- **Windows adapter (Phase 4)**: desktop.ini merge-preserving editor (encoding/BOM, comments, unknown keys), `IconResource=<owned>.ico,0`, `PathMakeSystemFolder`-equivalent attribute handling, journal + rollback, `SHChangeNotify(SHCNE_UPDATEDIR …)`, minimal `windows` crate features.
- **Online search (Phase 5)**: lazily used blocking HTTP client (`ureq` + rustls candidate vs alternatives, chosen by measured footprint), host allowlist `api.iconify.design`, size/time/redirect limits, consent stored in preferences.

## 5. Dependency shortlist (versions NOT yet verified — no network used)
Versions will be checked against crates.io/npm and pinned in lockfiles in Phase 1, after network approval. Licenses are as commonly published upstream and **must be re-verified** at pin time.

| Package | Ecosystem | Expected license | Purpose | Phase |
|---|---|---|---|---|
| tauri, tauri-build (v2, minimal features) | crates.io | Apache-2.0 OR MIT | desktop shell | 1 |
| serde, serde_json | crates.io | MIT OR Apache-2.0 | IPC/recipes/settings | 1 |
| thiserror | crates.io | MIT OR Apache-2.0 | typed errors | 1 |
| tauri-plugin-dialog (Rust-side only) or rfd | crates.io | Apache-2.0 OR MIT / MIT | folder picker | 1 |
| resvg, usvg | crates.io | Apache-2.0 OR MIT | SVG parse/render | 2 |
| tiny-skia | crates.io | BSD-3-Clause | raster | 2 |
| ico | crates.io | MIT | ICO encoding | 2 |
| png (defaults minimal) | crates.io | MIT OR Apache-2.0 | bounded PNG import | 2 |
| blake3 | crates.io | CC0-1.0 OR Apache-2.0 (verify exact SPDX) | content hashes | 2 |
| windows (minimal features) | crates.io | MIT OR Apache-2.0 | Win32 shell/FS | 4 |
| ureq + rustls (candidate) | crates.io | MIT OR Apache-2.0 (+ rustls deps incl. ISC) | Iconify search | 5 |
| criterion (dev-only) | crates.io | MIT OR Apache-2.0 | benchmarks | 2 |
| proptest (dev-only, optional) | crates.io | MIT OR Apache-2.0 | malformed input tests | 2 |
| react, react-dom | npm | MIT | UI | 1 |
| @tauri-apps/api | npm | Apache-2.0 OR MIT | IPC | 1 |
| @tauri-apps/cli (dev) | npm | Apache-2.0 OR MIT | build/bundle | 1 |
| vite, @vitejs/plugin-react (dev) | npm | MIT | bundler | 1 |
| typescript (dev) | npm | Apache-2.0 | type checking | 1 |
| vitest, @testing-library/react, jsdom (dev) | npm | MIT | UI tests | 1 |
| tailwindcss (dev) + selected shadcn components (copied source, MIT) + needed @radix-ui/* | npm | MIT | styling/accessible primitives | 3 |
| @tanstack/react-virtual | npm | MIT | virtualized grid | 3 |
| @iconify-json/lucide / tabler / fluent (dev, ingestion input only) | npm | ISC / MIT / MIT (per-set metadata) | icon sources | 3 |
| cargo-deny, cargo-audit (local tools in .local/tools) | crates.io | MIT OR Apache-2.0 | license/advisory gates | 1 |
| Inter or Noto Sans subset | upstream release | OFL-1.1 | in-icon text font | 2 |

cargo-deny policy (proposed): allow MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2/3-Clause, ISC, Zlib, Unicode-3.0/Unicode-DFS-2016, CC0-1.0, MPL-2.0 (file-level, review case by case). Deny GPL/AGPL/LGPL, unknown and unlicensed packages; deny git sources and non-crates.io registries; warn on duplicate versions.

## 6. Risks and optimization opportunities
| # | Risk | Mitigation / measurement |
|---|---|---|
| R1 | **Isolation not established** (context suggests a personal host) | Shell stays blocked until owner confirms §3 |
| R2 | WebView2 dominates idle memory; 150 MiB total target may fail | Measure Phase 1 baseline (empty shell) before adding UI weight. If >150 MiB, profile; if >200 MiB, run an egui/Slint spike per DESIGN.md |
| R3 | In-icon text increases binary size (font + shaping) | Measure usvg `text` vs pre-baked glyph paths; subset the font |
| R4 | Explorer icon caching/refresh is inconsistent | SHChangeNotify only; document refresh lag; never reset caches |
| R5 | desktop.ini merge corruption (encodings, comments, IconFile vs IconResource) | Byte-preserving INI editor, journal, golden tests, dry-run conflicts |
| R6 | Malicious SVG/PNG (billion laughs, huge dims, external refs) | Pre-parse byte/size limits, usvg with no external resolver, post-parse tree allowlist, pixel caps, fuzz/property tests |
| R7 | Supply chain (build.rs, proc macros, npm lifecycle scripts, Tauri bundler downloading NSIS) | `--ignore-scripts`, lockfiles, cargo-deny/audit, review NSIS download endpoints before release builds |
| R8 | `.gitignore` excludes all `desktop.ini` and `fixtures/sandbox/*` | Commit golden INI samples as `tests/fixtures/*.ini.txt`; keep sandbox runtime-only |
| R9 | Build memory on a 6–8 GB guest (Tauri + WebView deps) | `CARGO_BUILD_JOBS=2`, thin LTO comparison only on release |
| R10 | Vector sends read context to its remote model | Public/non-sensitive material only (SECURITY.md) |
| R11 | Project name/trademark unverified | Owner check before publishing |

Optimization opportunities: raw-bytes IPC for previews; no Tauri plugins exposed to JS; release profile comparison (opt-level s/z/3, thin vs fat LTO, codegen-units=1, strip); lazy per-collection catalog decode; virtualized grid; single render worker; PNG-compressed ICO frames; defer the HTTP stack to an optional, lazily used path.

## 7. Proposed commands (NOT executed — each needs explicit approval)
### 7a. Owner-only, inside the guest (agent never runs these)
Install from official sources: rustup (stable MSVC + rustfmt + clippy), VS Build Tools (Desktop C++ + Windows SDK), WebView2 Evergreen (if absent), Node.js LTS + npm, Git. Report the exact versions.

### 7b. Session setup (agent, after isolation confirmed; current session only)
```powershell
Set-Location D:\FoldRune
New-Item -ItemType Directory -Force -Path .local,.local/cargo,.local/npm-cache,.local/tmp,.local/tools | Out-Null
$env:CARGO_HOME       = 'D:\FoldRune\.local\cargo'
$env:CARGO_TARGET_DIR = 'D:\FoldRune\target'
$env:CARGO_BUILD_JOBS = '2'
$env:npm_config_cache = 'D:\FoldRune\.local\npm-cache'
$env:TEMP = 'D:\FoldRune\.local\tmp'; $env:TMP = $env:TEMP
rustc --version; cargo --version; node --version; npm --version; git --version
```
Note: setting CARGO_HOME under root means the rustup proxies must still be on PATH (owner-provisioned). RUSTUP_HOME stays at the owner's guest location (toolchain exception).

### 7c. Phase 1 (needs a separate approval)
```powershell
git init                                   # local only, no remote, no global identity read
# Manifests hand-written by the agent (no `npm create`), reviewed by owner, then:
cargo generate-lockfile                    # network: index.crates.io, static.crates.io
cargo fetch --locked
npm install --save-exact --ignore-scripts <reviewed list>   # network: registry.npmjs.org (creates package-lock.json)
npm ci --ignore-scripts
cargo install --locked --root .local/tools cargo-deny  --version <verified>
cargo install --locked --root .local/tools cargo-audit --version <verified>
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm run typecheck; npm run test; npm run build
.local\tools\bin\cargo-deny.exe check      # advisory DB: github.com/EmbarkStudios + rustsec advisory-db
.local\tools\bin\cargo-audit.exe audit     # network: github.com/rustsec/advisory-db
npm run tauri build -- --bundles nsis      # Tauri bundler downloads NSIS + nsis_tauri_utils from github.com — separate approval
```
Network endpoints to approve for Phase 1: `index.crates.io`, `static.crates.io`, `registry.npmjs.org`, `github.com/rustsec/advisory-db` (and the redirect host it uses), and the Tauri NSIS download URLs (exact URLs confirmed from Tauri docs/source before the release build).

Expected Phase 1 files: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `crates/foldrune-core/**`, `src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/main.json,src/**}`, `package.json`, `package-lock.json`, `tsconfig.json`, `vite.config.ts`, `index.html`, `src/**`, `scripts/measure-*.ps1` (PID-tree-scoped measurement), updated docs.

## 8. Benchmark methodology (Phase 1 baseline onward)
Release build on the guest. Record the guest's RAM/vCPU, Windows build and WebView2 version. Startup: ≥5 cold runs (after guest reboot) and ≥20 warm runs; "usable" means a frontend first-interactive mark reported over IPC. Memory: private working set and commit of the FoldRune PID plus its WebView2 descendants only, sampled at 30 s idle; report median, p95 and max, with a caveat about shared-process attribution. Sizes: installer bytes and installed-folder bytes. Results go in docs/BENCHMARKS.md, and nothing is reported unless it was measured.

## 9. Owner decisions requested
1. Confirm guest isolation (§3, items 1–5), or keep the agent in design-only mode.
2. Confirm `D:\FoldRune` as the exact root.
3. Approve the architecture in §4 (including deferring foldrune-cli to Phase 4 and adding `xtask`).
4. Approve the dependency shortlist in principle (exact versions are presented for approval before install).
5. Approve `git init` (local only).
6. Authorize Phase 1 and the network endpoints in §7c, or approve them individually.
