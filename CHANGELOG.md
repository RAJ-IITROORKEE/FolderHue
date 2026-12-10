# Changelog

All notable changes to FoldRune are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). Versions below 0.1.0 are previews without stability guarantees.

## [0.1.0] - Unreleased

First version that customizes folders. Built and tested locally; not published yet.

### Added
- Rendering engine (`foldrune-render`): three original folder shapes, folder and tab colors, icon overlay with
  position, size and color, deterministic PNG previews and a seven-size Windows icon (16 to 256 px).
- Safe import of SVG and PNG artwork: size, complexity and nesting limits; scripts, external references,
  embedded images, filters, animation and document type declarations are rejected.
- Offline icon library (`foldrune-library`): 2,505 Lucide icons with search by name and tag.
- Windows adapter (`foldrune-platform`): applies the icon through `desktop.ini`, preserving the file's other
  content and encoding; undo journal; rollback on failure; refuses system folders, drive roots, network
  paths, links and junctions.
- Editor interface: icon search grid, live preview at four sizes, folder list, apply to several folders, undo.
- "Customize with FoldRune" entry in the folder right-click menu, added per user by the installer and removed
  on uninstall.

### Known limitations
- No text inside icons, no favorites or presets, no online search yet.
- Imported images keep their own colors; the icon color control applies to library icons.
- On Windows 11 the menu entry is under "Show more options".
- Explorer caches icons; a change can take a moment or a refresh to appear.
- The installer is not code-signed.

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

[0.1.0]: https://github.com/RAJ-IITROORKEE/FoldRune/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/RAJ-IITROORKEE/FoldRune/releases/tag/v0.0.1
