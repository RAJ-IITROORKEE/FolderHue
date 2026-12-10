# Development setup — Windows 11 MSVC, guest only

Owner must confirm SECURITY.md isolation first. This is a recipe, not a script to run unattended. Never install on primary PC via agent. No global skills/MCP, no automated administrator commands. Verify current official instructions and package versions via docs/SOURCES.md; choose stable pinned versions at implementation time, not invented version numbers.

## Owner-provisioned prerequisites
- Rust stable via official rustup, MSVC toolchain `stable-x86_64-pc-windows-msvc`, rustfmt and clippy; Visual Studio Build Tools with Desktop development with C++ and Windows SDK; WebView2 Evergreen runtime if absent; supported Node.js LTS and npm; Git; Tauri v2 CLI as project dev dependency. Install manually within clean VM from official links. NSIS through Tauri bundler (review downloads) for release; use no MSI initially. VS tools and WebView2 are trusted OS/toolchain exceptions, not agent access to personal files. Owner supplies tool executable locations/PATH in guest session. No machine-wide PATH changes by agent.
- Open-source dev tools: rust-analyzer (local guest IDE extension if owner approves), Cargo fmt/Clippy, cargo-deny (licenses/bans/sources/advisories), cargo-audit or OSV as complementary security check, cargo-nextest optional, cargo-bloat optional, Vitest + Testing Library, Playwright for frontend mock IPC only (browser download requires separate approval), ESLint/Prettier optional. Native Tauri WebDriver/Windows UI test runner only if useful/approved. Rust/Tauri official docs first. GitHub Actions Windows runner for public repo CI after owner publishes. Pin actions to reviewed full commit SHAs before shipping CI. No random agent MCP servers, npx skill installer, or global tooling required.

## Workspace-local build/cache convention
Owner explicitly chooses root; example PowerShell *after* confirmation inside guest. These variables affect current session only. Do not dump environment variables. If preinstalled Rust uses owner-approved guest RUSTUP_HOME, leave it intact; moving it may trigger another toolchain install. Set CARGO_HOME under root only if preapproved; ensure rustup executable still accessible. `RUSTUP_HOME` may be guest toolchain exception. Node/npm defaults can access guest profile; configure local cache, clean config and no private token. Tauri bundler may use guest-local OS cache; approve only necessary toolchain exception. Build scripts are not sandboxed by env settings.

```powershell
# Owner opens a terminal in the exact approved workspace first.
$root = (Get-Location).Path
# Verify by eye that $root is exactly C:\Work\foldrune or your approved path.
# Do not run from a parent directory or through a junction.
New-Item -ItemType Directory -Force -Path .local,.local/cargo,.local/npm-cache,.local/tmp,.local/tools,fixtures/sandbox | Out-Null
$env:CARGO_HOME = Join-Path $root '.local/cargo'
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
$env:CARGO_BUILD_JOBS = '2'
$env:npm_config_cache = Join-Path $root '.local/npm-cache'
$env:TEMP = Join-Path $root '.local/tmp'
$env:TMP = $env:TEMP
# Exact version checks only, no machine scan:
rustc --version; cargo --version; node --version; npm --version; git --version
```

## Project setup / commands (phase 1, review before execution)
- Start from manual review of Tauri v2 template/official scaffolding. Use local scaffold inside existing root, do not overwrite AGENTS.md or docs. `npm create tauri-app@<reviewed-pinned-version>` is illustrative, replace placeholder with verified version; inspect package source/lifecycle scripts; explicit owner permission for any execution. Alternatively create minimal manifests directly and install pinned dependencies after review. React + TS + Vite, no generic backend. `@tauri-apps/cli` devDependency, `@tauri-apps/api` runtime, Rust `tauri`/`tauri-build` matching v2. Configure NSIS only with downloadBootstrapper, per-user installation if supported and tested.
- Review `Cargo.toml`, npm package metadata, sources, license and lifecycle/build scripts. Use `npm ci --ignore-scripts` for initial locked install where feasible; review and authorize specific required scripts (e.g. toolchain/bundler binary setup) rather than enabling arbitrary scripts. Cargo dependencies may execute build.rs, proc-macros; review and run only isolated. Commit `Cargo.lock`, `package-lock.json`, `rust-toolchain.toml` (pin reviewed stable channel/version). Use `cargo ... --locked` after lock generation. No arbitrary git URLs. No downloading executable binaries from third-party mirrors without owner review.
- Optional `cargo install --locked --root .local/tools cargo-deny --version <reviewed-version>`; similarly cargo-audit, cargo-nextest, cargo-bloat only when needed (owner approves exact package/version/network). Invoke explicit local executable path; no global PATH install. Use `npm run` scripts checked into package.json, not unpinned `npx` calls. Use `cargo metadata`/`cargo tree` only for this repository.
- Expected verification once scaffold scripts exist:
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm ci --ignore-scripts # after lock and explicit network approval
npm run typecheck
npm run test
npm run build
npm run tauri build -- --bundles nsis
```
Do not blindly run these before scripts/manifests exist. For first build, document any required authorized lifecycle scripts and Tauri bundler downloads. `cargo deny check`/`cargo audit` need approved advisory database access; run from repo with reviewed local binaries. Add `cargo test --offline --locked` and offline smoke test after deps cached. Use dev-only mocks for browser tests; never imply they test Explorer. Owner launches installer in guest and confirms Windows integration manually. See PLAN.md.

## Agent skills (included, no download required)
Six project-local `SKILL.md` files are included in `.claude/skills/`. Claude Code typically discovers project skills there; Vector may use its own project skill directories or `skills.paths` (check exact installed version). For portability, ask agent to read each relevant SKILL.md directly. Do not register global skills or edit global config. If owner wants native Vector skill discovery, configure a trusted project-relative skills path in Vector settings after reviewing official docs. No external skill install needed. Skills are instruction checklists, not executable plugins.

## Owner amendment 2026-12-10: approvals
Where this file says a command, package version or network endpoint needs owner approval or review before execution, the Standing Development Authorization in AGENTS.md now applies: the listed commands and destinations (crates.io, registry.npmjs.org and the listed documentation sites) run without prior approval, with the review recorded in docs. Still owner-gated: system prerequisites, anything machine-wide or outside the root, new network destinations (for example github.com for the Tauri bundler's NSIS download or the RustSec advisory database), `cargo install` of extra tools, Playwright browser downloads, running installers, and Explorer verification. The toolchain found on this machine is recorded in PLAN.md. `scripts/dev-env.ps1` is the session setup to use.
