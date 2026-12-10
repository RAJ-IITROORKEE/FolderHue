<p align="center">
  <img src="assets/app-icon.svg" width="112" height="112" alt="FoldRune logo">
</p>

<h1 align="center">FoldRune</h1>

<p align="center">
  A free, lightweight, local-first folder customization utility.<br>
  Give folders their own color, icon and label, without telemetry, accounts or background services.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-blue.svg"></a>
  <a href="https://github.com/RAJ-IITROORKEE/FoldRune/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/RAJ-IITROORKEE/FoldRune?include_prereleases&label=release"></a>
  <img alt="Platform: Windows 11" src="https://img.shields.io/badge/platform-Windows%2011-0078D4.svg">
  <img alt="Status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-orange.svg">
</p>

---

> [!WARNING]
> **FoldRune is pre-alpha.** The current preview (v0.0.1) is only the application shell: a window with a
> placeholder folder preview and two color fields. **It does not change any folder yet.** Rendering, the icon
> library, applying icons to folders and the right-click menu are on the [roadmap](#roadmap). Follow the
> releases if you want to use it for real.

## Contents

- [What FoldRune will do](#what-foldrune-will-do)
- [Principles](#principles)
- [Install the preview](#install-the-preview)
- [Build from source](#build-from-source)
- [Architecture](#architecture)
- [Performance](#performance)
- [Security and privacy](#security-and-privacy)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

## What FoldRune will do

Right-click a folder, choose **Customize with FoldRune**, and pick how it should look:

- **Color** — any HEX/HSL color, two-tone and gradient folder styles.
- **Icon** — search an offline library of license-verified icons (Lucide, Tabler, Fluent System Icons) and place one on the folder.
- **Adjust** — position, scale and color of the icon.
- **Text** — a few characters rendered inside the folder icon.
- **Your own artwork** — import an SVG or PNG; it is validated and sanitized before use.
- **Preview** — see the result at 16, 32, 48 and 256 px before applying.
- **Batch** — apply one style to several folders you select.
- **Undo** — restore the previous look at any time; FoldRune never overwrites settings it does not own.

FoldRune uses the mechanism Windows documents for this (`desktop.ini` plus a generated multi-resolution `.ico`).
It does not patch Explorer, replace system icons or run in the background. Windows does not let applications
recolor a folder's *name text*, so FoldRune does not promise that.

## Principles

| | |
|---|---|
| **Local-first** | Works fully offline. Online icon search (Iconify) will be optional and off until you enable it. |
| **No telemetry** | No analytics, no crash upload, no account, no auto-updater calling home. |
| **Lightweight** | Rust core, system WebView2 instead of a bundled browser, no background process after exit. |
| **Reversible** | Every change is journaled and can be undone; existing `desktop.ini` content is preserved. |
| **Honest numbers** | Performance claims are measured and published with their method in [docs/BENCHMARKS.md](docs/BENCHMARKS.md). |
| **Clean licensing** | Apache-2.0 code, original folder artwork, third-party icons only from verified permissive sources. |

## Install the preview

1. Download `FoldRune_<version>_x64-setup.exe` from the [Releases](https://github.com/RAJ-IITROORKEE/FoldRune/releases) page.
2. Run it. It installs for the current user only and does not need administrator rights.

Notes:

- **Windows 11 x64** is the supported target. Windows 10 may work but is untested.
- The installer is **not code-signed yet**, so Windows SmartScreen will warn about an unknown publisher.
  Only run it if you trust this repository; you can also [build from source](#build-from-source).
- FoldRune uses the **Microsoft Edge WebView2 Runtime**, which is preinstalled on Windows 11. If it is missing,
  the installer downloads Microsoft's bootstrapper.
- Uninstall from *Settings → Apps → Installed apps*.

## Build from source

Prerequisites (Windows 11 x64):

- [Rust](https://rustup.rs/) stable with the MSVC toolchain, `rustfmt` and `clippy`
- Visual Studio Build Tools with *Desktop development with C++* and the Windows SDK
- [Node.js](https://nodejs.org/) 20 LTS or newer with npm
- Git

```powershell
git clone https://github.com/RAJ-IITROORKEE/FoldRune.git
cd FoldRune

# Optional: keep cargo, npm and temp files inside the repository for this session.
. .\scripts\dev-env.ps1

npm ci --ignore-scripts

# Run in development mode
npm run tauri dev

# Checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm run typecheck
npm run test

# Release executable (target\release\foldrune.exe)
npm run tauri -- build --no-bundle -- --locked

# Installer (target\release\bundle\nsis\). The Tauri bundler downloads NSIS on first use.
npm run tauri -- build --bundles nsis -- --locked
```

## Architecture

```text
crates/foldrune-core/    Pure domain model: style recipes, validation, typed errors. No I/O.
src-tauri/               Thin Tauri v2 bridge: a few typed commands, minimal capabilities, strict CSP.
src/                     React + TypeScript UI (Vite). Talks to Rust only through src/ipc.ts.
assets/                  Original artwork.
scripts/                 Local environment, measurement and license-collection scripts.
docs/                    Decisions, benchmarks, sources and phase notes.
fixtures/sandbox/        The only place tests are allowed to create folders.
```

Planned crates: `foldrune-render` (SVG sanitizing, composition, ICO encoding with resvg/usvg/tiny-skia),
`foldrune-library` (offline icon catalog and search) and `foldrune-platform` (Windows adapter with journal and undo).

Design rules that shape the code:

- All validation and all file-system work happen in Rust. The UI never receives a path and has no file, shell
  or network permissions.
- Previews are rasterized in Rust and shown as images; untrusted SVG is never injected into the page.
- The product and architecture specification is [DESIGN.md](DESIGN.md); decisions are logged in
  [docs/DECISIONS.md](docs/DECISIONS.md).

## Performance

Targets are defined in [PERFORMANCE.md](PERFORMANCE.md). Measured so far, on the v0.0.1 shell
(details and caveats in [docs/BENCHMARKS.md](docs/BENCHMARKS.md)):

| Metric | Measured | Target |
|---|---|---|
| Installer | 1.58 MiB | ≤ 10 MiB |
| Executable | 6.06 MiB | ≤ 25 MiB installed |
| Idle memory, app + its WebView2 processes | 91.7 MiB private working set | ≤ 150 MiB |
| Warm startup | median 1.3 s on a machine in use (best 0.56 s) | ≤ 0.5 s — **not met yet** |
| Processes left after exit | 0 | 0 |

## Security and privacy

- No network access at startup; no telemetry of any kind.
- Imported SVG/PNG files are treated as hostile: size and complexity limits, no scripts, external references
  or embedded content.
- FoldRune only touches folders you explicitly select, never system folders, links or network shares.
- To report a vulnerability, see [SECURITY.md](SECURITY.md). Please do not open a public issue for it.

## Roadmap

- [x] **Phase 1 — Shell.** Rust workspace, Tauri window, typed IPC, baseline measurements.
- [ ] **Phase 2 — Rendering engine.** Original folder templates, color/emblem/text composition, safe SVG/PNG import, multi-size ICO.
- [ ] **Phase 3 — Icon library and editor UI.** Offline searchable library, real-time preview, placement controls.
- [ ] **Phase 4 — Apply, undo and the right-click menu.** `desktop.ini` integration with journal and restore, batch apply,
      and a per-user **Customize with FoldRune** entry in the folder context menu.
- [ ] **Phase 5 — Optional online icon search** (Iconify, opt-in).
- [ ] **Phase 6 — v0.1 release.** Hardening, signed installer if possible, full license bundle, CI.
- [ ] **Later** — Windows 11 top-level context menu entry, Linux and macOS.

On Windows 11, classic context-menu entries appear under **Show more options**. A top-level entry needs a
packaged shell extension and is planned separately. The full plan is in [PLAN.md](PLAN.md).

## Contributing

Issues and pull requests are welcome; start with [CONTRIBUTING.md](CONTRIBUTING.md). The project is developed
with AI coding agents under the rules in [AGENTS.md](AGENTS.md), which also apply to human contributors where
they concern testing (fixtures only), licensing and security.

## License

FoldRune is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE).

Third-party software keeps its own licenses: an overview is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
and the full texts shipped with the application are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
FoldRune is built with [Tauri](https://tauri.app/), [React](https://react.dev/) and the Rust ecosystem.

FoldRune is not affiliated with or endorsed by Microsoft. Windows is a trademark of the Microsoft group of companies.
