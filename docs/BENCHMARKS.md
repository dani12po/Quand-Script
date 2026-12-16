# Benchmark Baseline (V09)

Date: 2026-12-15. Machine: Windows x86_64 development machine (nightly-2026-09-01 toolchain). Workload: `bench/fib25.qd` vs `bench/fib25.rs`, both computing naive recursive fib(25), with identically verified output: `75025`.

## Results (wall-clock, PowerShell Measure-Command)
| Program | Run 1 | Run 2 | Run 3 | Notes |
|---|---|---|---|---|
| Quand interpreter (release, `quand run`) | 0.308 s* | 6.661 s | 6.063 s | *first run inconsistent (executable probably not yet stable coming from the build), discarded; use 6.1–6.7 s |
| Rust native (`rustc -O`) | 0.331 s (cold) | 0.029 s | 0.053 s | warm ≈ 0.03–0.05 s |

Rough interpreter/native ratio ≈ **150×** on this workload. Binary sizes: quand.exe 1,932,995 bytes; fib_rust.exe 5,103,582 bytes.

## Reproduction
```
cargo build --release
rustc -O bench\fib25.rs -o bench\fib25_rust.exe
Measure-Command { .\target\release\quand.exe run bench\fib25.qd }
Measure-Command { .\bench\fib25_rust.exe }
```

## Claim limits
A single recursive microbenchmark is not evidence of general performance. There is no claim of being "as fast as Rust". Further benchmarks are required: loops/list processing, strings, startup time, compile time — before/during the backend prototype (ADR-0009).
