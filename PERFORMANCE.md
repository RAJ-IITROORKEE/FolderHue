# Performance and memory budget (proposed, not measured)

Reference: Windows 11 x64, SSD, 8–16 GB guest/physical RAM, typical mid-range CPU, release build, WebView2 installed; record actual VM allocation, OS/runtime versions, CPU, power mode, cold/warm conditions. No admin benchmarking or scanning host processes. Only collect metrics for FoldRune and spawned descendants in isolated guest. Use medians and p95 from at least 20 samples for timed paths, 5 cold starts; disclose sample counts and limitations.

| Metric | Target | Stretch / action |
|---|---|---|
| NSIS download installer | <=10 MiB, WebView2 not bundled | <=6 MiB; investigate >10 |
| installed app files | <=25 MiB excluding runtime/cache | <=15 MiB |
| cold usable UI | median <=1.5 s; p95 <=2.5 s | <=1 s |
| warm usable UI | median <=500 ms; p95 <=900 ms | <=300 ms |
| idle total private working set (app + dedicated WebView2 descendants) | <=150 MiB target after 30 s | <=100 MiB; if >150, profile; if >200, gate/revisit UI |
| peak during normal 100-icon browsing/render | <=250 MiB | <=180 MiB |
| headless CLI apply startup | median <=150 ms | <=75 ms |
| 256 px preview from valid local asset | median <=40 ms; p95 <=100 ms | <=20 ms |
| ICO generation (all sizes) | median <=150 ms; p95 <=300 ms | <=75 ms |
| offline search 1k icons | median <=20 ms | <=10 ms |
| apply one folder excluding Explorer paint | p95 <=400 ms | <=150 ms |
| post-exit resident FoldRune services | 0 | WebView2 shared-process behavior recorded separately |
| cache | <=32 MiB disk and <=16 MiB in-memory decoded previews | configurable, LRU |

These are budgets, not promises. Tauri small installer does NOT mean small RAM. Count Rust + app-specific WebView2 renderer/GPU/utility processes; report private working set and private bytes/commit, total by process tree, shared process attribution caveats. Do not sum shared pages as exact unique physical RAM; disclose shared runtime. Show p95 and max as relevant. Track peak with high-enough sample rate. UI usable event = first interactive render, not spawn. Measure no-network start. Explorer refresh is separate observed metric, may lag. Build resource usage separate from shipped product.

## Engineering levers
- Rust release: compare `opt-level = "s"`/`"z"` vs 3, `lto = "thin"` vs full, `codegen-units = 1`, `strip = "symbols"`, panic abort only after evaluating diagnostics and behavior. Keep crash diagnosability, compare speed/size; don't blindly apply. Use reproducible pinned stable toolchains and lockfiles.
- Minimize Cargo features, audit `cargo tree -e features`, remove duplicate deps when safe, avoid full `image`/HTTP/Tauri feature defaults. Avoid large embedded assets, lazy load compressed index and decode on demand; no whole-library SVG DOM mount, virtualize icon grid, bounded preview buffers, avoid base64 copies where possible, don't rerender unchanged layers. Use content-addressed render cache and cancellable newest-wins preview queue.
- No splash delay, background polling, daemon, tray app, startup registration, analytics, auto-updater, embedded browser/Node server. Load network library lazily if practical, keep offline default. Batch writes serial or bounded concurrency; avoid broad parallelism.
- Use local `cargo test`, Criterion or small dedicated benchmark binary (dev-only), `cargo bloat` (optional), `cargo llvm-lines` (optional), `cargo tree`, frontend bundle visualizer (dev-only), browser performance tooling in guest, PowerShell process measurement limited to known app PID tree. Benchmark fixture datasets only. Use Windows Performance Recorder/Analyzer only if owner installs/approves guest-only tracing. Profile before changing algorithm. Compare native UI spike if needed; never add both UI frameworks to shipped binary.
- On 16 GB host, optional dedicated VM ~6–8 GB RAM, 2–4 vCPU (owner chooses); build jobs 2, test jobs bounded, no simultaneous multiple heavy agents; if memory is insufficient, stop and use isolated Windows CI with public code only after approval. Do not inspect hardware automatically or tune host paging/antivirus.

Release gate: record actual artifact sizes, startup, memory, render and search metrics in docs/BENCHMARKS.md; if targets fail, identify bottleneck and get owner decision. No claim of <10 MB or 15 MB RAM until measured.
