# ADR-0009 — Native Backend: Evaluation & Direction Decision (V09, partial)

Status: evaluation complete with baseline benchmarks; **the codegen prototype has not yet been done** (the checker/interpreter is the only backend). The direction decision below binds the next steps.

## Data (2026-12-15, Windows development machine, rustc nightly-2026-09-01)
Identical workload: recursive `fib(25)`, verified identical output (75025):
- Quand interpreter (release): ~6,1–6,7 seconds (3 runs: 6,66 / 6,06 / one inconsistent initial run discarded).
- Native Rust (`rustc -O`): ~0,03–0,05 seconds warm (first run 0,33 s including cold start).
- Binary sizes: quand.exe 1.932.995 bytes; fib_rust.exe 5.103.582 bytes.
Full methodology & figures: `docs/BENCHMARKS.md`. Quantitative conclusion: the interpreter is ≈ 150× slower than native on this workload. **No claim of "as fast as Rust."**

## Options
- Cranelift: Rust-native API, no external LLVM toolchain, fast compile; medium optimization.
- LLVM: best optimization; requires an LLVM/clang toolchain that is **not present** on this machine (verified in Phase 0) → a real distribution risk at present.
- Stay with the interpreter: zero toolchain risk, but a low performance ceiling (data above).

## Decision
Next direction: **a Cranelift prototype behind a shared IR** (optional feature, not a default runtime dependency), evaluated with the same test suite (interpreter vs native parity). LLVM is deferred until a toolchain is available in CI. The prototype has not yet been written in this session — adding the Cranelift crate without consuming code would only add supply-chain surface, so its addition waits for the first prototype commit.

## Consequences
- `quand build` still does not exist; do not claim native.
- Prototype entry requirement: preserve ADR-0005 semantics (overflow = error, non-finite float = error, bounds = error) as parity tests; a backend violating them is rejected.
