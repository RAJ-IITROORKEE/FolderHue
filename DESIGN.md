# FoldRune — product and architecture specification

> The product was renamed **FolderHue** on 2026-12-10 (docs/DECISIONS.md D-044). This specification keeps the former name FoldRune.

Status: proposed; owner approval required before implementation. Apache-2.0 for original project code. Product name provisional; verify trademark/name before publishing.

## Product
Make any ordinary user-owned folder visually distinguishable through color, original SVG folder shapes, icons, badges and optional short text rendered *inside the icon*. Windows Explorer's folder name text, font and per-folder label color are not independently stylable by desktop.ini; do not promise these or rename folders. No system icon resource replacement, Explorer injection, custom file manager, or daemon. Offline core, optional online icon search with explicit consent. Windows 11 x64 MVP; no privileged operations. User selects folders explicitly (not automatic discovery).

### Features
MVP: drag/drop or native folder picker; preview selected folder; presets; HEX/HSL color, two-tone, gradient where supported; original vector folder silhouettes; emblem picker with search, categories and favorites; emblem position/scale/color; up to 3–4 visible short characters (with warning about legibility), icon-only text; custom SVG/PNG import, bounded and sanitized; preview 16/32/48/256 px; apply to one or multiple explicitly chosen folders; dry run; undo/restore previous styling, history and errors; export/import versioned style recipe; light/dark/system theme; keyboard navigation; no login. Batch operations are explicit, non-recursive, with progress, cancel between folders and per-item status. Later: Windows context menu classic first; modern IExplorerCommand packaged integration only after prototype and safety review; cross-platform adapter; optional extra icon packs. No external web content embedded in WebView.

### UX (compact desktop, not a dashboard)
Three panels: left icon category/search (offline by default, distinct Online tab); middle canvas with folder preview, 16/32/48/256 sample strip and selected folder list; right properties (color, emblem, text, placement, reset). Bottom bar Apply, Undo, progress, errors; responsive two-panel layout at small windows. Main window ~900×620 DIP, min ~640×480; validate 100/125/150/200% scaling. Use restrained original folder templates, neutral surfaces, emerald accent, compact spacing, accessible contrast and focus, no animation except optional brief transitions. Lazy-render virtualized grid, keyboard search, accessible labels, show attribution on icon detail. Don't copy competitor artwork or Microsoft folder art. Use original SVG silhouettes.

## Stack
- Rust stable MSVC Windows; Tauri v2. React + TypeScript + Vite (no SSR), Tailwind/shadcn components copied selectively, system font UI. Thin typed commands only, no Redux or giant UI kit. If WebView2 memory fails budget, measure native Rust UI spike (egui or Slint; review license before adopting) before deciding to switch.
- `resvg`/`usvg`/`tiny-skia`: SVG rendering; disable unnecessary features when supported. Use `ico` for multi-resolution ICO; minimal PNG decoder features (evaluate `png` or `image` with defaults off). Use `serde`/`serde_json`, `thiserror` or equivalent typed error, `blake3` or SHA-256 for content cache, minimal `windows` crate feature flags, `tracing` optional with sanitized logs. One bounded blocking worker or small fixed pool; async only for cancellable network I/O. HTTP client choice after measuring dependency footprint; HTTPS only, explicit host allowlist, no proxy credential scraping, timeouts, size and redirect limits.
- No bundled Chromium or WebView2 runtime by default. No runtime Node. No server DB. JSON schema-versioned settings and small journal; use atomic replacement, recover corrupted state; no user data indexed outside authorized inputs. Optional embedded curated compressed catalog only after benchmark; lazy decode per pack, not all at once.

## Proposed workspace
```text
foldrune/
  AGENTS.md CLAUDE.md DESIGN.md PLAN.md SECURITY.md PERFORMANCE.md DEV_SETUP.md
  LICENSE NOTICE THIRD_PARTY_NOTICES.md
  Cargo.toml Cargo.lock rust-toolchain.toml
  crates/
    foldrune-core/          # pure model, style, validation, errors
    foldrune-render/        # SVG normalization, compositing, ICO
    foldrune-library/       # catalog, search, license provenance
    foldrune-platform/      # platform traits + cfg(windows) adapter
    foldrune-cli/           # headless preview/apply/reset, no WebView
  src-tauri/               # desktop bridge and narrowly scoped capabilities
  src/                     # React UI, typed IPC, components, styles
  assets/templates/        # original SVG base shapes
  assets/icons/            # curated source/metadata, licenses
  scripts/                 # reviewed local setup/QA/benchmark commands
  fixtures/sandbox/        # ONLY agent test directories
  tests/ docs/ .claude/skills/ .github/workflows/
  .local/                  # ignored workspace tool/cache/temp
```
Crate count may be reduced if it improves simplicity without breaking boundaries. UI cannot access raw FS, shell, arbitrary URL or broad Tauri permissions. Backend owns authorized folder handles/IDs; no generic IPC read/write/run commands. User-mediated folder picker grants scoped selection and revalidation on use. A shell adapter may receive explicit user-selected paths from trusted OS invocation, never automatically crawl.

## Domain/interface sketch
`StyleRecipe { schema_version, template_id, primary_color, accent_color, emblem_ref?, emblem_transform, text?, font_id?, text_color? }`; normalized, deterministic canonical serialization. `IconRef { collection, id, version, license, source_url, content_hash }`; `FolderHandle { opaque_id }`; `ApplyPlan { folder_ids, recipe_hash, conflict_status }`; `ApplyResult { changed, skipped, failed, undo_id }`. `PlatformAdapter` provides inspect, plan, apply, restore and notify. Commands: pick_folders, preview_recipe, search_local_icons, search_online_icons (explicit consent), plan_apply, apply_plan, cancel_job, undo, get_preferences. Paths never leave Rust except user-visible approved display labels. No global IPC capability for shell execution. Rate/size-limit all IPC; preview uses PNG or validated local byte resource rather than arbitrary HTML/SVG. Store style and asset hashes; bounded LRU cache; cancel stale preview jobs.

## Windows adapter
Use documented desktop.ini mechanism and multi-resolution ICO (16, 24, 32, 48, 64, 128, 256 px; validate shell behavior at supported sizes). Write Unicode desktop.ini with BOM where needed; preserve original bytes, encoding, unknown keys/sections, comments when feasible; never wholesale overwrite non-FoldRune data. Use `[.ShellClassInfo]` `IconResource=relative-generated-name.ico,0` where validated; handle existing IconFile/IconIndex conflicts via dry run/consent, not silent replacement. Mark folder appropriately (documented read-only/system attribute handling), mark desktop.ini hidden/system, preserve unrelated attributes, use safe Win32 APIs not command interpolation. Use uniquely named FoldRune-owned hidden icon files; no file collision or delete by wildcard. Preserve portability of relative path where supported; moving a folder is a test case, not guaranteed.

Apply workflow: validate explicit ordinary folder (no root, system/protected directory, link/reparse point, UNC/remote/share in v1, ADS, device namespace, traversal; no symlink races); open handle, revalidate final path/identity and permissions before each mutation; stage ICO/ini in same directory with owned names; journal original bytes/attributes and hashes; flush/replace as supported; update attributes; shell notification via SHChangeNotify; rollback on error; never restart Explorer or purge global cache automatically. If folder identity or bytes change concurrently, fail and offer safe recovery. Undo only owned deltas with conflict detection; never clobber changes by another app. Record partial operations for crash recovery; bounded retry, no infinite loops. A folder read-only flag is not a filesystem write-protection guarantee. Test actual Explorer refresh and thumbnail behavior; Explorer may cache/delay updates.

MVP no registry integration. Phase 4 optional per-user classic verb in HKCU (Show more options may be required on Windows 11); quote paths correctly; explicit install/uninstall approval; remove only owned keys. Modern menu prototype: IExplorerCommand and package identity/registration per Microsoft docs, no expensive work in Explorer process, dispatch to out-of-process CLI/UI; no claims of universal top-level placement. Do not ship unverified COM extension or register on host. Use installer uninstall to remove app-owned registration, not user folder styling by default; offer explicit restore workflow. Later Linux/macOS adapter research independently; no shared desktop.ini semantics assumed.

## SVG and library
Original folder art plus curated permissively licensed icon sets: Lucide (ISC), Tabler (MIT), Fluent System Icons (MIT); confirm exact versions and license texts. Prefer upstream releases/official Iconify JSON packages, not indiscriminate scraping. Categorize dev, files, work, study, electronics, media, cloud, finance, people, travel, tools, nature, status. Deduplicate by source ID/hash; index compact tags offline; first pack ~500–1000 emblems, separate larger optional packs. Store provenance/license/notice at collection and icon level. Do not relicense third-party art as Apache-2.0; include required notices, attribution and font licenses. Restrict online search to verified permissive collections initially. Unknown license, trademarked brand artwork or noncommercial/ShareAlike/copyright-restricted assets blocked from bundled pack. User import remains user responsibility; do not upload imported art. No arbitrary image web scraping.

Untrusted SVG: parse with strict size/depth/node/path complexity limits; whitelist static geometry, basic transforms/fills/gradients only as supported; reject script, event attributes, foreignObject, DTD/entities, external refs, CSS imports, animation, unsafe URLs, data URLs, embedded images in SVG, unbounded filters, recursive use; normalize known valid local references if safe; no browser injection. Reject SVGZ initially, bound raster dimensions and decoded pixels, bound text and font data; use explicitly bundled license-cleared subset or approved font strategy without enumerating user fonts. Start with max 256 KiB SVG, 4096×4096 decoded raster, 2 MiB import, <=10k nodes/path commands, 2 s preview task deadline (cooperative cancellation; parser/renderer limits enforce work bounds), revise from tests. Render in Rust to safe raster. Generate deterministic previews and ICO with transparent alpha.

Online search: explicitly enabled per user, send only manually entered generic search text to official `api.iconify.design` over HTTPS, no folder paths/filenames/imports/IDs/telemetry. Debounce, cancel, bounded results, license metadata verification, cache quotas, no automatic external requests on app launch. If online unavailable, offline mode still works. See docs/SOURCES.md.
