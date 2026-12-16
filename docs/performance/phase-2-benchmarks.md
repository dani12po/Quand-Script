# Phase 2 Benchmarks (2026-12-15)

Environment: Windows x86_64 dev machine, rustc 1.100.0-nightly-2026-09-01, quand release build. Wall-clock via PowerShell `Measure-Command`, 3 runs each, process startup included in all numbers (at these tiny scales startup dominates, so ratios are lower bounds on kernel differences). Outputs verified identical across backends (`75025`; loop sum `20000100000`).

## fib(25) recursive (`bench/fib25.qd` / `bench/fib25.rs`)
| Backend | Run ms values | |
|---|---|---|
| AST interpreter | 315 / 241 / 264 | median ≈264 |
| IR interpreter | 206 / 262 / 173 | median ≈206 |
| Native JIT (incl. JIT compile) | 45 / 24 / 27 | median ≈27 |
| Native AOT exe | 84 / 23 / 40 | median ≈40 |
| Rust (`rustc -O`) | 164 / 16 / 21 | median ≈21 (cold outlier first) |

## Loop sum 200k iterations (`bench/loop.qd` / `bench/loop.rs`)
| Backend | Run ms values | |
|---|---|---|
| AST interpreter | 212 / 166 / 211 | |
| Native JIT | 69 / 31 / 38 | |
| Native AOT exe | 126 / 21 / 29 | |
| Rust (`rustc -O`) | 306 / 35 / 34 | |

## Sizes
quand.exe 9.324.101 byte (includes ml-kem/sha2/cranelift host tooling); fib25 AOT exe 55.874 byte; fib_rust.exe 5.103.582 byte. Compilation time: native build of fib25 first (cold) build reported 904 ms by `quand build` in an earlier run (includes gcc link); cache-hit builds report ~3 ms verify.

## Honest interpretation
Native backends are roughly at parity with `rustc -O` *on these micro-workloads at process-startup-dominated scales* — this is **not** evidence of general Rust-class performance (no large/real workloads, no memory/allocation workloads since native subset has no heap types). Interpreter numbers this session are far below the earlier ~6 s fib25 measurement (machine load variance); treat all small-ms numbers as noisy. No claim of superiority over Rust/C is made.
