# Changelog

All notable changes to FolderHue (called FoldRune before 0.3.0) are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). Versions below 0.1.0 are previews without stability guarantees.

## [0.3.0] - 2026-12-10

First public release that customizes folders. It includes everything listed under 0.1.0 and 0.2.0 below,
which were local builds.

### Changed
- **The product is now called FolderHue** (formerly FoldRune). The application, installer, right-click entry
  ("Customize with FolderHue"), crates and environment variables use the new name.
- New logo: a dark green folder carrying a vector (line) icon and a color ring.
- New icon files in customized folders are named `.folderhue-<id>.ico`.

### Fixed
- Explorer now shows a folder's new icon right after **Apply**, and the normal icon right after **Remove
  FolderHue icon**, instead of only after a refresh or restart. FolderHue registers the icon through
  Windows' own folder-customization call (which refreshes Explorer) in addition to writing `desktop.ini`,
  and also notifies the parent folder's view.

### Compatibility
- Folders customized by FoldRune 0.1.0 or 0.2.0 are still recognized, can be re-styled and can be undone:
  the old `.foldrune-<id>.ico` names are accepted and old undo records are taken over on first use.
- FolderHue installs next to an existing FoldRune installation; uninstall FoldRune to remove its
  right-click entry.

## [0.2.0] - 2026-12-10 (local build as FoldRune, never published)

### Added
- Three more offline icon sets next to Lucide, 7,699 icons in total: Fluent Emoji (1,075 colored everyday
  icons), Devicon (642 colored language and tool logos) and Simple Icons (3,477 brand logos with brand colors).
  Search covers all sets or one, by name and tag.
- **Icon-only style**: the chosen icon or imported image alone becomes the folder's icon, without a folder shape.
- Color presets: 11 hues in five medium-to-dark shades; the tab color follows the folder color.
- Brand-color and quick color choices for single-color icons.
- Redesigned interface: one dark theme with shadcn-style components (Tailwind CSS, Radix UI), tooltips,
  segmented controls, a search bar with clear button, smooth transitions, and a dark/light preview background.

### Changed
- Icon names may start with a digit or contain underscores (needed for brand names).
- The window is larger (1040 x 760) to fit the new controls.

### Known limitations
- Idle memory rose from 99 MiB to about 142-145 MiB and warm startup from about 0.5 s to about 0.8 s with
  the new interface; both need optimization work.
- Logos are trademarks of their owners; see the README.

## [0.1.0] - 2026-12-10 (local build, never published)

First version that customizes folders.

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

[0.3.0]: https://github.com/RAJ-IITROORKEE/FolderHue/releases/tag/v0.3.0
[0.0.1]: https://github.com/RAJ-IITROORKEE/FolderHue/releases/tag/v0.0.1
