# Quand Performance Strategy

## Measured baseline (audit session, honest and limited)

Identical recursive `fib(25)` workload, median of 3 runs, Windows, release:

| Backend | Median | Includes |
|---|---:|---|
| Interpreter | ~511 ms | process startup |
| IR interpreter | ~350 ms | startup |
| Native JIT Cranelift | ~40 ms | startup + JIT compilation |
| Rust (`rustc -O`) | ~25 ms | startup only (compilation not measured) |

This is **not** general proof of "as fast as Rust": one integer
micro-workload, no I/O, no heap memory, inadequate statistical variance.

## Required methodology for future claims

- ≥30 runs per configuration, report median + variance (min/p95), separate:
  compilation time, startup, execution, binary size, working memory (working set).
- Equivalent workloads (same algorithm & input) in Quand vs Rust (and Python for
  interpreter context): recursion, loop+list, string processing, JSON parsing,
  empty-program startup.
- Recorded environment: OS/CPU, build profile (`quand --backend`, `-O`),
  compiler version. Reproducible: benchmark scripts/artifacts stored in `bench/`.

## Optimization plan (measured, not speculative)

1. **Interpreter**: reduce `Value` clones (Rc repr for heap data — related to
   Phase 04 memory design); measure clone-heavy workloads before/after.
2. **IR**: existing optimizer (const-fold/unreachable) add correctness tests;
   CSE/inlining only with differential tests + benchmarks.
3. **Native**: feature expansion (Float→String→List→struct/enum/match) is
   prerequisite for real-application performance; per feature: lowering + differential tests.
4. **Startup**: consider AOT as the main application path (JIT compilation
   included in the 40 ms figure above); measure separately.
5. Forbidden: claiming Rust/LLVM parity without the benchmark table above;
   sacrificing correctness/determinism for numbers.
