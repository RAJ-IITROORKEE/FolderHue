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
