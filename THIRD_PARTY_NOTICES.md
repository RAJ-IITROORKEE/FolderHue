# Third-party notices

No third-party icon files or software binaries are included in this starter archive. Before bundling any dependency, font, SVG, or icon pack, record name, exact version/commit, source URL, license SPDX identifier, license text location, required copyright/attribution and modifications. Include all applicable notices in repository and distribution. Apache-2.0 covers original project code only; do not overwrite upstream licenses. Verify trademark restrictions separately. Proposed sources: Lucide ISC, Tabler MIT, Fluent System Icons MIT (verify exact revision). Unknown licenses are blocked.

## Dependency record (2026-12-10, Phase 1)

Exact versions are pinned in `Cargo.lock` and `package-lock.json`. Licenses below are the SPDX expressions declared in each package's registry metadata; license texts have not yet been collected into a distributable notice file (required before release, Phase 6).

### Direct dependencies
| Package | Version | Source | License | Purpose | Shipped |
|---|---|---|---|---|---|
| tauri | 2.13.0 | crates.io | Apache-2.0 OR MIT | desktop shell | yes |
| tauri-build | 2.8.0 | crates.io | Apache-2.0 OR MIT | build script | build only |
| serde | 1.0.230 | crates.io | MIT OR Apache-2.0 | IPC types | yes |
| thiserror | 2.0.21 | crates.io | MIT OR Apache-2.0 | typed errors | yes |
| serde_json | 1.0.157 | crates.io | MIT OR Apache-2.0 | tests (also used by tauri) | yes (via tauri) |
| react, react-dom | 19.3.1 | registry.npmjs.org | MIT | UI | yes (bundled JS) |
| @tauri-apps/api | 2.13.0 | registry.npmjs.org | Apache-2.0 OR MIT | IPC client | yes (bundled JS) |
| @tauri-apps/cli | 2.13.0 | registry.npmjs.org | Apache-2.0 OR MIT | build tool (prebuilt binary) | no |
| vite 6.4.6, @vitejs/plugin-react 4.7.0 | - | registry.npmjs.org | MIT | bundler | no |
| typescript | 5.9.3 | registry.npmjs.org | Apache-2.0 | type checking | no |
| vitest 3.2.7, jsdom 25.0.1, @testing-library/react 16.3.3, @testing-library/dom 10.4.2 | - | registry.npmjs.org | MIT | UI tests | no |
| @types/react 19.3.3, @types/react-dom 19.3.0 | - | registry.npmjs.org | MIT | types | no |

### Transitive review
- Rust, Windows MSVC target: 246 crates, all from crates.io. Declared licenses: MIT and/or Apache-2.0 (majority), Unicode-3.0 (18), MPL-2.0 (5), BSD-3-Clause, Zlib, and dual options including Unlicense, 0BSD, CC0-1.0, MIT-0. Every expression is satisfiable within the D-012 allowlist. No copyleft beyond file-level MPL-2.0, no missing license fields, no git sources. Checked with `cargo metadata`; cargo-deny has not been run.
- 36 crates have build scripts and 20 are procedural macros (listed by `cargo metadata`); all are well-known ecosystem crates pulled in by tauri/serde. Their code was not audited line by line.
- npm: 236 packages in the lockfile, all from registry.npmjs.org. Licenses: MIT (204), Apache-2.0 OR MIT (13), ISC (8), Apache-2.0 (5), BSD-2-Clause (2), BSD-3-Clause (2), MIT-0 (1), CC-BY-4.0 (1, build-time browser data, not shipped). Only `esbuild` and `fsevents` declare install scripts; installs use `--ignore-scripts`, so neither ran (`fsevents` is macOS-only and not installed).

## Dependency record (2026-12-10, v0.1.0)

### Added direct dependencies
| Package | Version | Source | License | Purpose | Shipped |
|---|---|---|---|---|---|
| resvg (with usvg 0.51.0, roxmltree 0.21.2) | 0.51.0 | crates.io | Apache-2.0 OR MIT | SVG parsing and rendering; default features off (no text, fonts or raster decoders) | yes |
| tiny-skia | 0.12.0 | crates.io | BSD-3-Clause | rasterizer, PNG encode/decode | yes |
| ico | 0.6.0 | crates.io | MIT | Windows icon encoding | yes |
| rfd | 0.18.0 | crates.io | MIT | native folder and file pickers | yes |
| windows-sys | 0.61.2 | crates.io | MIT OR Apache-2.0 | three Win32 calls (file attributes, shell notification) | yes |
| lucide-static | 1.89.0 | registry.npmjs.org | ISC | source of the bundled icon catalog (dev dependency) | icons only |

### Bundled icons
- **Lucide** 1.89.0, ISC License, Copyright (c) 2026 Lucide Icons and Contributors. 2,505 icons taken unmodified
  from the `lucide-static` package (SVG wrapper removed, whitespace collapsed) by `scripts/build-icon-catalog.mjs`.
  License text: `assets/icons/lucide.LICENSE`; provenance and content hash: `assets/icons/lucide.SOURCE.json`.
  One icon is excluded by the brand filter (listed in the provenance file).

### Transitive review
- Rust, Windows MSVC target: 271 crates, all from crates.io, every declared license expression satisfiable
  within the D-012 allowlist (checked from `cargo metadata`; cargo-deny still not run).
- `THIRD_PARTY_LICENSES.txt` regenerated: 276 entries, 166 distinct license texts, including the Lucide license.
