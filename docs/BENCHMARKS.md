# Benchmark results

See PERFORMANCE.md for targets and method. Estimates are never recorded here; every number below was measured.

## 2026-12-10 — Phase 1 baseline (empty shell: one window, placeholder preview)

**Environment and caveats**
- Owner's everyday Windows PC (not an isolated guest, decision D-018), **in active use during the runs** (browser and other applications in the foreground). Hardware, OS build and WebView2 version were not inspected (no system inventory). Treat timings as noisy upper bounds, not lab results.
- Build: `npm run tauri -- build --no-bundle -- --locked`; profile `opt-level = "s"`, thin LTO, `codegen-units = 1`, stripped. rustc 1.97.1, tauri 2.13.0. Uncommitted working tree at measurement time (first commit follows).
- Tool: `scripts/measure-baseline.ps1 -Runs 20 -IdleSeconds 30`. WebView2 profile redirected to `.local/webview2`.
- Startup = time from the top of `main()` to the UI's first committed React render, reported by the app (`FOLDRUNE_BENCH=1`). It excludes OS process creation. All runs are warm (WebView2 and the executable were already in the file cache). **No true cold start was measured** (needs a reboot).
- Memory = private working set and private bytes of `foldrune.exe` plus its own descendant `msedgewebview2.exe` processes after 30 s idle, single sample. Shared pages are not included; the WebView2 runtime itself is shared with other applications.

| Metric | Result | Target | Status |
|---|---|---|---|
| Release executable | 6,354,944 bytes (6.06 MiB) | installed app <= 25 MiB | within target so far |
| NSIS installer size (`FoldRune_0.0.1_x64-setup.exe`, measured after the runs below, includes license files) | 1,660,116 bytes (1.58 MiB) | <= 10 MiB | passes |
| Release executable inside that installer | 6,355,968 bytes (6.06 MiB) | - | - |
| Warm startup, 20 runs | median 1317 ms, p95 1617 ms, min 557 ms, max 1624 ms | median <= 500 ms, p95 <= 900 ms | **fails** on this busy machine |
| Cold startup | not measured | median <= 1.5 s | open |
| Idle private working set, 7 processes | 91.7 MiB (app 3.6 MiB, WebView2 88.1 MiB) | <= 150 MiB | passes |
| Idle private bytes (commit) | 146.9 MiB | (reported for context) | - |
| Processes left after exit (20 runs) | 0 | 0 | passes |
| Frontend bundle | JS 226.19 kB (70.47 kB gzip), CSS 1.59 kB | - | React DOM dominates |

Startup samples (ms): 646, 1589, 1285, 1617, 1291, 1308, 1472, 1317, 1453, 1230, 1331, 1361, 611, 1624, 1194, 1410, 1557, 1413, 563, 557.

The samples are bimodal (about 560-650 ms and about 1200-1600 ms), which points to contention from other work on the machine rather than a property of the app. The fastest runs are still above the 500 ms warm target, so startup needs work regardless.

An earlier run of the same script is discarded: it used `requestAnimationFrame` for the ready signal, which stalls when the window is covered (one run never signalled, outliers up to 7177 ms), and its process-tree walk once followed a recycled process ID into unrelated processes. Both were fixed before the run above. Idle memory in that earlier run was 87.6 MiB.

**Next measurements:** startup on an idle machine and after reboot; installed size on disk; effect of trimming Tauri features, a lighter UI runtime than React DOM, and release-profile variants.

## 2026-12-10 — v0.1.0 (rendering, icon library, apply/undo)

Same machine, method and caveats as the baseline above: the owner's PC in active use (a video player and a
browser were in the foreground), warm starts only, single idle-memory sample. Build:
`npm run tauri -- build --bundles nsis -- --locked`. Tool: `scripts/measure-baseline.ps1 -Runs 20 -IdleSeconds 30`.
Startup now includes the first search and thumbnail-sheet request being issued, but the ready signal is still
the first committed render.

| Metric | Result | Target | Status |
|---|---|---|---|
| NSIS installer (`FoldRune_0.1.0_x64-setup.exe`) | 2,328,291 bytes (2.22 MiB) | <= 10 MiB | passes |
| Release executable | 8,835,072 bytes (8.43 MiB) | <= 25 MiB installed | passes |
| Warm startup, 20 runs | median 491 ms, p95 3268 ms, min 430 ms, max 6800 ms | median <= 500 ms, p95 <= 900 ms | median passes, p95 fails |
| Idle private working set, 7 processes | 99.4 MiB (app 4.5 MiB, WebView2 94.9 MiB) | <= 150 MiB | passes |
| Idle private bytes (commit) | 156.7 MiB | (context) | - |
| Processes left 2 s after exit | 0 in 19 runs, 6 in one run | 0 | **needs follow-up** |

Startup samples (ms): 529, 3268, 614, 533, 701, 467, 525, 430, 450, 447, 446, 475, 491, 490, 490, 496, 484, 546, 609, 6800.

Notes:
- The median improved from 1317 ms to 491 ms without a startup change in the app, so the difference is
  mostly the machine's load between the two sessions. The two outliers (3.3 s and 6.8 s) are why p95 fails.
- In one run (the 6.8 s one) the app's WebView2 child processes were still present 2 s after the window was
  closed. Whether they exit shortly afterwards was not checked; this must be verified before claiming
  "no processes after exit".
- The executable grew by 2.4 MiB: the SVG renderer and the embedded icon catalog (787 KB of text).

Rendering times were only observed in an unoptimized debug build (256 px preview about 40 ms, full icon about
60-90 ms, 54-icon sheet about 256 ms) and are **not** benchmark results; release-build render benchmarks are
still to be done.
