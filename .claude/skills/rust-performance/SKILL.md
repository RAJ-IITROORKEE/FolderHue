---
name: rust-performance
description: Design, implement, profile and review memory-efficient FoldRune Rust core and renderer.
---
Read DESIGN.md and PERFORMANCE.md. Keep core independent of Tauri and Windows; small typed data, bounded collections/cache, minimal features, no unbounded tasks, typed Result errors, no panics on untrusted inputs. Use deterministic normalization/hash; reuse buffers and avoid unnecessary copies only where measured. Bound SVG parse/render dimensions and complexity; cooperate with cancellation. Fmt, Clippy, tests, malformed inputs, golden output, benchmarks. Compare release opt-level/LTO and dependency features with measured size/startup/p95. Count app-specific WebView2 descendants when evaluating full app, not just Rust. Record actual results with methodology; no invented metrics. No profiler access to host processes.
Owner amendment 2026-12-10: building, benchmarking and profiling FoldRune's own binaries inside the root are covered by the Standing Development Authorization (the Standing Development Authorization section of AGENTS.md).
