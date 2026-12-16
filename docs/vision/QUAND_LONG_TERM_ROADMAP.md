# Quand Long-Term Roadmap

Following phases of the mission master roadmap. Each phase stops at its gate; the next phase
only on owner instruction. Current status: **Phase 01–03 complete** (audit,
`.qd`, compiler foundation) — all still local working tree, not yet committed.

| Phase | Goal | Exit gate | Prerequisite |
|---|---|---|---|
| 04 | Type system & memory design | Memory ADR approved; measurable value representation; no breaking change | Memory design (vision document) |
| 05 | Native performance | Differential tests per new native feature; reproducible benchmarks | Phase 04 |
| 06 | Stdlib & runtime | Tidy `std/json`, fs/io modules; real example application without workarounds | Network grant design |
| 07 | Package manager | Multi-dependency projects installed deterministically + tamper tests | Phase 06 stdlib surface |
| 08 | Async & concurrency | Tested data-safe executor + channels | Phase 04 model, 06 runtime |
| 09 | Full-stack framework | Simple full-stack application works (SSR+API) | Phase 06 HTTP/JSON, 08 async |
| 10 | Production tooling | Basic LSP (diagnostics) + formatter/linter/doc | Stable Phase 05 pipeline |
| 11 | Production readiness | Green audit, OS matrix, SBOM, reproducible release | All of the above |

## Safe parallelism

- C1 diagnostic migration (compiler) ∥ Phase 04 memory design.
- Benchmark infrastructure (Phase 05 preparation) ∥ Phase 06 stdlib JSON.

## Deliberately deferred (too expensive/risky now)

- Rust-style borrow checker, full tracing GC, LLVM backend,
  WASM frontend, public registry, monorepo workspaces — each needs
  prototype/benchmark/architectural confidence first (see implementation plan).
