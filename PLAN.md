# FoldRune — phased implementation plan

Only implement one approved phase at a time. Status initially NOT STARTED. No evidence of builds, tests or benchmarks exists in this starter kit. Owner approves preflight, network/install steps, actual Explorer integration and publication. All experiments use guest and fixture data.

| Phase | Deliverable | Acceptance / gate |
|---|---|---|
| 0 | Workspace preflight, design review, threat model | owner confirms guest isolation; root and approved tools; dependency/asset license shortlist; no outside scans; record decisions, exact planned commands and estimates |
| 1 | Minimal Rust workspace + Tauri shell + typed IPC | pinned manifests, lockfiles, basic window, one preview placeholder, minimal capabilities/CSP, local scripts, fmt/Clippy/test/typecheck pass; baseline release installer size/startup/memory measured on guest |
| 2 | Pure Rust rendering/recipe engine | original folder templates, validated SVG/PNG, color/emblem/text, deterministic preview, multi-size ICO, cache limits, unit/golden/property tests (malformed/oversized input), benchmarks |
| 3 | Offline library + UI | 500–1000 verified assets (start ~100 then scale), provenance/license pack, search and virtualized grid, editor, accessibility, no network on startup, safe import/export, bounded memory |
| 4 | Windows apply/reset/undo | dry run and journal; desktop.ini merge and attributes; explicit selections, nonrecursive batch; conflict/race/reparse tests, mock platform tests, crash/rollback tests, owner-approved manual Explorer verification in fixtures |
| 5 | Optional online search + classic context verb | explicit consent/host allowlist, offline fallback, sanitized assets and license checks, mock HTTP tests; optional per-user verb prototype only after owner approves guest registry change; no daemon; verify uninstall; modern menu separate later |
| 6 | Harden & release v0.1 | measure whole process tree, installer/rollback/uninstall on clean guest; license/SBOM/audit, CI, documentation/screenshots from fixture data; owner reviews diff/artifacts before manually publishing |
| 7 | Optional modern context menu + Linux/macOS | separate architecture spike, platform-specific permissions/installers, no assumptions of identical folder theming; decide only after MVP quality gate |

## Phase 0 checklist
- Read AGENTS.md, DESIGN.md, SECURITY.md, PERFORMANCE.md, DEV_SETUP.md; read relevant skills.
- Ask owner to confirm exact root and guest isolation if missing; do not probe host. Check approved compiler versions only once allowed. List only root contents if needed; verify no paths outside scope.
- Record decisions: UI choice, resource budgets, MVP scope, icon pack selection and licenses, installer strategy, explicit test fixture root. Identify actual unknowns; no fake results.
- Propose precise commands for phase 1, required URLs and permissions, expected generated files and tests. Stop before execution until owner approves.

## Test matrix
Pure core: schema version, canonical hash, presets, text limits, invalid colors; renderer: malformed/oversize SVG, remote references, SVG script/entity/foreignObject, alpha, deterministic pixels, all ICO sizes, extreme dimensions, cancellation and cache quota; library: metadata/attribution, duplicate IDs, offline search, missing license, zip path traversal if packs later; platform: preexisting desktop.ini/encoding/comments/attributes, paths with spaces/Unicode/long paths, permission denied, existing icon, read-only/system flag, collision, reparse points/UNC rejected, changed file, batch partial failure, restore, crash replay; test no outside-root writes. UI: keyboard, contrast, focus, loading/errors, stale preview, undo, network consent and offline fallback. Manual Windows guest: Explorer list/detail/large icons, dark/light, scaling, local folder move, refresh delay, reboot persistence, uninstall/no orphan processes, safe restore. Do not use actual personal directories. Future platform adapters each have own test matrix.

## Definition of done

## Progress log
| Date | Phase | Status | Evidence |
|---|---|---|---|
| 2026-12-10 | 0 | IN PROGRESS — awaiting owner gate | Docs reviewed read-only; preflight in docs/PHASE0_PREFLIGHT.md; proposed decisions D-001…D-013 in docs/DECISIONS.md. No commands executed, nothing installed, no builds/tests/benchmarks. Blocked on guest-isolation confirmation. |
| 2026-12-10 | 1 | DRAFTED ONLY — not built, not tested | Owner said "continue" without confirming isolation, so source/manifests were written in design-only mode. No commands executed; no lockfiles; acceptance gate not met. See docs/PHASE1_DRAFT.md. |
| 2026-12-10 | 1 | IN PROGRESS — awaiting network/install approval | Owner waiver D-018. Ran in root: root is not a reparse point; rustc 1.97.1, cargo 1.97.1, node v20.13.1, npm 10.5.2, git 2.42.0.windows.2. `rustfmt --edition 2021` applied to both crates, then `--check` exit 0 (syntax parses; nothing compiled). No network, installs, git or builds yet. |

- Tests actually run; report skipped tests and reason. No hidden errors or swallowed failures. Security checks and license notices reviewed. Benchmark actual release and record environment. Source, fixtures, docs and lockfiles committed locally only with owner approval. No credentials or private data in git history; no publishing by agent. Keep MVP lean and defer nonessential features.
| 2026-12-10 | 1 | BUILT AND TESTED — installer size, cold start and toolchain pin still open | Lockfiles generated and exact npm versions pinned. Passing: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (15 tests), `npm run typecheck`, `npm run test` (4 tests), `npm run build`, `npm run tauri -- build --no-bundle -- --locked`. Window launches; IPC permissions and CSP work in the release build. Baseline in docs/BENCHMARKS.md: exe 6.06 MiB, idle 91.7 MiB private working set, warm startup median 1317 ms on a busy machine (misses the 500 ms target). Not done: NSIS installer (needs github.com), `rust-toolchain.toml` pin (needs static.rust-lang.org), cargo-deny/cargo-audit (need `cargo install` and github.com). |
| 2026-12-10 | 1 | COMPLETE except cold start, toolchain pin and audit tools | NSIS installer built with `npm run tauri -- build --bundles nsis -- --locked`: 1,660,116 bytes (1.58 MiB), per-user, WebView2 bootstrapper, ships LICENSE/NOTICE/THIRD_PARTY_LICENSES.txt. Installer not executed by the agent. Published as pre-release v0.0.1 on owner instruction (D-025). |
| 2026-12-10 | 2-4 (core slice) | BUILT AND TESTED BY AUTOMATION — awaiting owner's manual test | New crates foldrune-render, foldrune-library, foldrune-platform; editor UI; installer context-menu hook. Passing: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (71 tests, including apply/undo on folders under fixtures/sandbox and hostile-SVG rejection), `npm run typecheck`, `npm run test` (6 tests), installer build (2.22 MiB). Release window checked once by capturing FoldRune's own window. Not done by the agent: clicking Apply in the real UI, running the installer, the registry entry, Explorer showing the icon. Not built: text in icons, favorites/categories, presets, export/import, progress/cancel for batches, render cache, dry-run view, Tabler/Fluent sets, release render benchmarks. |

## Approval gates (owner amendment 2026-12-10)
Under the Standing Development Authorization in AGENTS.md the agent proceeds through routine implementation, dependency, build, test and measurement work of the current phase without per-command approval, and continues to the next phase when the acceptance items it can verify are met. It stops for: operations outside the authorized scope, significant architectural decisions, genuine blockers, new network destinations, installer execution, registry or real Explorer integration, destructive operations and publication. Local git commits are permitted.

## Scope change (owner, 2026-12-10; D-026)
The folder right-click menu is the primary entry point after installation. The classic per-user context-menu verb moves from Phase 5 to Phase 4 and launches the editor for the clicked folder (choose/search icon, color, position, custom SVG). It is registered and removed by the installer under the current user only. The top-level Windows 11 menu entry stays in Phase 7.
