<p align="center">
  <img src="assets/app-icon.svg" width="112" height="112" alt="FolderHue logo">
</p>

<h1 align="center">FolderHue</h1>

<p align="center">
  A free, lightweight, local-first folder customization utility.<br>
  Give folders their own color, icon and label, without telemetry, accounts or background services.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-blue.svg"></a>
  <a href="https://github.com/RAJ-IITROORKEE/FolderHue/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/RAJ-IITROORKEE/FolderHue?include_prereleases&label=release"></a>
  <img alt="Platform: Windows 11" src="https://img.shields.io/badge/platform-Windows%2011-0078D4.svg">
  <img alt="Status: early preview" src="https://img.shields.io/badge/status-early%20preview-orange.svg">
</p>

---

> [!NOTE]
> **FolderHue is an early preview (v0.3.0).** Choosing a color, shape and icon, using an icon on its own,
> importing your own SVG/PNG, applying to folders and undoing all work. Text inside icons, online icon
> search and the top-level Windows 11 menu entry are not built yet; see the [roadmap](#roadmap). Every
> change FolderHue makes to a folder can be undone from the app.

<p align="center">
  <img src="docs/screenshot.png" width="760" alt="FolderHue window: icon library, live preview and color presets">
</p>

## Contents

- [What FolderHue does](#what-folderhue-does)
- [Principles](#principles)
- [Install](#install)
- [Build from source](#build-from-source)
- [Architecture](#architecture)
- [Performance](#performance)
- [Security and privacy](#security-and-privacy)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

## What FolderHue does

Right-click a folder, choose **Customize with FolderHue** (on Windows 11 it is under **Show more options**),
and pick how it should look:

- **Two styles** — a colored folder with an icon on it, or **the icon on its own** as the folder's icon.
- **Color** — 55 preset colors (11 hues in five medium-to-dark shades) or any custom color, in three
  original folder shapes. The tab color follows the folder color unless you set it yourself.
- **7,699 offline icons** in four sets, searchable by name and tag:
  - 2,505 line icons ([Lucide](https://lucide.dev/)),
  - 1,075 colored everyday icons — documents, pictures, music, games, travel ([Fluent Emoji](https://github.com/microsoft/fluentui-emoji)),
  - 642 colored programming-language and tool logos — Python, Rust, Blender, Fusion ([Devicon](https://devicon.dev/)),
  - 3,477 brand logos with their brand colors — AutoCAD, Revit, FreeCAD, KiCad ([Simple Icons](https://simpleicons.org/)).
- **Adjust** — position and size of the icon, and its color for single-color icons.
- **Your own artwork** — import an SVG or PNG; it is validated and sanitized before use.
- **Preview** — see the result at 256, 48, 32 and 16 px on a dark or light background before applying.
- **Several folders at once** — add as many folders as you like and apply one style to all of them.
- **Undo** — *Remove FolderHue icon* puts a folder back exactly as it was; FolderHue never overwrites
  settings it does not own.

Planned: a few characters of **text** inside the icon, favorites, and optional online icon search.

FolderHue uses the mechanism Windows documents for this (`desktop.ini` plus a generated multi-resolution `.ico`).
It does not patch Explorer, replace system icons or run in the background. Windows does not let applications
recolor a folder's *name text*, so FolderHue does not promise that. Explorer caches folder icons, so a change
can take a moment (or a refresh) to show.

### What it changes in a folder

- one hidden file `.folderhue-<id>.ico` (the icon),
- one `IconResource` line in the folder's `desktop.ini` (created if missing; everything else in it is kept),
- the folder's *read-only* attribute, which is how Windows knows to read `desktop.ini`.

## Principles

| | |
|---|---|
| **Local-first** | Works fully offline. Online icon search (Iconify) will be optional and off until you enable it. |
| **No telemetry** | No analytics, no crash upload, no account, no auto-updater calling home. |
| **Lightweight** | Rust core, system WebView2 instead of a bundled browser, no background process after exit. |
| **Reversible** | Every change is journaled and can be undone; existing `desktop.ini` content is preserved. |
| **Honest numbers** | Performance claims are measured and published with their method in [docs/BENCHMARKS.md](docs/BENCHMARKS.md). |
| **Clean licensing** | Apache-2.0 code, original folder artwork, third-party icons only from verified permissive sources. |

## Install

1. Download `FolderHue_<version>_x64-setup.exe` from the [Releases](https://github.com/RAJ-IITROORKEE/FolderHue/releases) page.
2. Run it. It installs for the current user only and does not need administrator rights.

Notes:

- **Windows 11 x64** is the supported target. Windows 10 may work but is untested.
- The installer is **not code-signed yet**, so Windows SmartScreen will warn about an unknown publisher.
  Only run it if you trust this repository; you can also [build from source](#build-from-source).
- FolderHue uses the **Microsoft Edge WebView2 Runtime**, which is preinstalled on Windows 11. If it is missing,
  the installer downloads Microsoft's bootstrapper.
- The installer adds the **Customize with FolderHue** entry to the folder right-click menu for your user
  account and removes it again on uninstall.
- FolderHue was called FoldRune before version 0.3.0. If you installed FoldRune, uninstall it; folders it
  customized are still recognized and can be undone by FolderHue.
- Uninstall from *Settings → Apps → Installed apps*. Uninstalling does not change folders you customized;
  use *Remove FolderHue icon* in the app first if you want them restored.

## Build from source

Prerequisites (Windows 11 x64):

- [Rust](https://rustup.rs/) stable with the MSVC toolchain, `rustfmt` and `clippy`
- Visual Studio Build Tools with *Desktop development with C++* and the Windows SDK
- [Node.js](https://nodejs.org/) 20 LTS or newer with npm
- Git

```powershell
git clone https://github.com/RAJ-IITROORKEE/FolderHue.git
cd FolderHue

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

# Release executable (target\release\folderhue.exe)
npm run tauri -- build --no-bundle -- --locked

# Installer (target\release\bundle\nsis\). The Tauri bundler downloads NSIS on first use.
npm run tauri -- build --bundles nsis -- --locked
```

## Architecture

```text
crates/folderhue-core/      Pure domain model: style recipes, validation, typed errors. No I/O.
crates/folderhue-render/    Folder templates, SVG/PNG sanitizing, composition, ICO encoding (resvg, tiny-skia).
crates/folderhue-library/   Offline icon catalog and search.
crates/folderhue-platform/  desktop.ini editing, undo journal and the Windows adapter.
src-tauri/                 Thin Tauri v2 bridge: typed commands, minimal capabilities, strict CSP.
src/                       React + TypeScript UI (Vite, Tailwind, shadcn-style components). Talks to Rust only through src/ipc.ts.
assets/                    Original artwork and the bundled icon catalogs with their licenses.
scripts/                   Local environment, measurement, icon-catalog and license-collection scripts.
docs/                      Decisions, benchmarks, sources and phase notes.
fixtures/sandbox/          The only place tests are allowed to create folders.
```

Design rules that shape the code:

- All validation and all file-system work happen in Rust. The UI never receives a path and has no file, shell
  or network permissions.
- Previews are rasterized in Rust and shown as images; untrusted SVG is never injected into the page.
- The product and architecture specification is [DESIGN.md](DESIGN.md); decisions are logged in
  [docs/DECISIONS.md](docs/DECISIONS.md).

## Performance

Targets are defined in [PERFORMANCE.md](PERFORMANCE.md). Measured on v0.2.0; v0.3.0 differs only by the rename
and the Explorer refresh fix and was not measured again
(method and caveats in [docs/BENCHMARKS.md](docs/BENCHMARKS.md)):

| Metric | Measured | Target |
|---|---|---|
| Installer | 4.92 MiB | ≤ 10 MiB |
| Executable (includes 8.9 MB of icon catalogs) | 16.25 MiB | ≤ 25 MiB installed |
| Idle memory, app + its WebView2 processes | 141.8–144.7 MiB private working set | ≤ 150 MiB |
| Warm startup | median 0.79 s on a machine in use | median ≤ 0.5 s — **not met** |
| 256 px preview render | about 4 ms | ≤ 40 ms |
| Full icon (7 sizes) | about 8 ms | ≤ 150 ms |

## Security and privacy

- No network access at startup; no telemetry of any kind.
- Imported SVG/PNG files are treated as hostile: size and complexity limits, no scripts, external references
  or embedded content.
- FolderHue only touches folders you explicitly select, never system folders, links or network shares.
- To report a vulnerability, see [SECURITY.md](SECURITY.md). Please do not open a public issue for it.

## Roadmap

- [x] **Shell** — Rust workspace, Tauri window, typed IPC, baseline measurements.
- [x] **Rendering engine** — original folder shapes, color and icon composition, safe SVG/PNG import, multi-size ICO.
- [x] **Icon library and editor** — four offline icon sets (line, colored, language and brand logos), live
      preview, color presets, icon-only style, placement controls.
- [x] **Apply, undo and the right-click menu** — `desktop.ini` integration with journal and restore, several
      folders at once, per-user **Customize with FolderHue** entry in the folder context menu.
- [ ] **Text inside icons**, favorites and categories, style presets, export/import of styles.
- [ ] **Optional online icon search** (Iconify, opt-in).
- [ ] **Hardening for 1.0** — signed installer if possible, CI, broader Explorer testing.
- [ ] **Later** — Windows 11 top-level context menu entry, Linux and macOS.

On Windows 11, classic context-menu entries appear under **Show more options**. A top-level entry needs a
packaged shell extension and is planned separately. The full plan is in [PLAN.md](PLAN.md).

## Contributing

Issues and pull requests are welcome; start with [CONTRIBUTING.md](CONTRIBUTING.md). The project is developed
with AI coding agents under the rules in [AGENTS.md](AGENTS.md), which also apply to human contributors where
they concern testing (fixtures only), licensing and security.

## License

FolderHue is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE).

Third-party software keeps its own licenses: an overview is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
and the full texts shipped with the application are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
FolderHue is built with [Tauri](https://tauri.app/), [React](https://react.dev/), [resvg](https://github.com/linebender/resvg)
and the Rust ecosystem.

Bundled icons: Lucide (ISC), Fluent Emoji (MIT, Microsoft), Devicon (MIT) and Simple Icons (CC0-1.0). The
licenses and provenance of each set are in [`assets/icons/`](assets/icons/).

**Trademarks.** The icon sets include logos of products, companies and projects. Those logos and names are
trademarks of their respective owners. They are provided so you can label your own folders; their presence
does not imply any affiliation with, or endorsement of, FolderHue by the trademark owners. If you own a mark
and want it removed, please open an issue.

FolderHue is not affiliated with or endorsed by Microsoft. Windows is a trademark of the Microsoft group of companies.
