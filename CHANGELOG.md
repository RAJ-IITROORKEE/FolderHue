# Changelog

All notable changes to FoldRune are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). Versions below 0.1.0 are previews without stability guarantees.

## [0.0.1] - 2026-12-10

First public preview. **Application shell only; it does not modify folders.**

### Added
- Rust workspace with the `foldrune-core` crate: style recipe model, color and template validation, typed errors.
- Tauri v2 desktop shell with three typed commands restricted to the main window, a strict content security
  policy and no file, shell or network permissions for the UI.
- React + TypeScript interface with a placeholder folder preview driven by backend-validated colors.
- Per-user NSIS installer (unsigned) that uses the system WebView2 runtime.
- Measurement script and first published baseline (`docs/BENCHMARKS.md`).
- Bundled third-party license texts (`THIRD_PARTY_LICENSES.txt`).

### Known limitations
- No rendering engine, icon library, folder apply/undo or context-menu integration yet.
- Warm startup does not meet the 500 ms target yet.
- The installer is not code-signed; Windows SmartScreen will warn.

[0.0.1]: https://github.com/RAJ-IITROORKEE/FoldRune/releases/tag/v0.0.1
