# Performance Baseline (Phase 0 + update Phase 1)

Runtime source: `docs/BENCHMARKS.md` (fib25: interpreter ~6.1–6.7 s vs Rust `rustc -O` ~0.03–0.05 s, identical output 75025, Windows machine, nightly-2026-09-01, 2026-12-15).

## Build benchmarks (Phase 1, measured 2026-12-15)
Example project `examples/withmod.qd` (2 modules), release binary, PowerShell Measure-Command, one run each:
- Cold build (first `quand build`): **49.4 ms** (including process startup).
- Warm/no-change build (cache hit): **32.7 ms**.
- Incremental: functionally verified by the `build_cache_incremental_and_clean` test (a one-module change → rebuild, output changed 42→63) — time not measured separately on this run.
Honest note: on a project this small, process startup dominates; the cache advantage is only measurable on larger projects (not yet measured — NOT TESTED for >2 modules).

## Not yet measured (NOT TESTED)
Large-project builds, parallel scaling on a real project, cache hit/miss on projects with >100 modules, build memory usage, comparison with Next.js (no web framework yet — a comparison is not valid at present).
