# Quand — Next Generation Implementation Plan

Execution plan per phase (gates per parent roadmap). This document is a plan —
not an implementation claim.

## Phase 04 — Type System & Memory Safety Foundation
- Deliverables: ADR-0012 memory model; audit of `Value` representation + clone cost
  (clone-heavy benchmark); Rc repr prototype for List/String in interpreter
  behind identical semantics.
- Gate: before/after benchmarks + 80+ green tests; owner decision on ADR.
- Risk: value-semantics regression — mitigation: differential suite.

## Phase 05 — Compiler & Native Performance
- Deliverables: C1/C5 compiler roadmap; gradual native expansion
  (Float→String→List→struct/enum/match); median-30 benchmark harness.
- Gate: differential test per feature; reproducible benchmark table in `bench/`.
- Parallel: C1 diagnostics may proceed alongside Phase 04.

## Phase 06 — Standard Library & Runtime
- Deliverables: `std/*` modules per stdlib roadmap; tested pure `std.json`;
  network grant + minimal HTTP client (security ADR); `std.testing` assertion helpers.
- Gate: real application example (read file, parse JSON, HTTP GET) without workarounds.

## Phase 07 — Package Manager & Project System
- Deliverables: version-constraint manifest, deterministic resolver (local first),
  lockfile integrity, `add/remove/update` only if implemented+tested;
  registry/signing design as ADR before registry code.
- Gate: multi-dependency project reproducible offline from clean checkout.

## Phase 08 — Async & Concurrency
- Deliverables: async model (local executor), tasks, channels; anti-data-race rules
  following Phase 04 value model (shared immutable / messages, not shared mutable).
- Gate: tested concurrent examples + partial determinism preserved.

## Phase 09 — Full-Stack Framework
- Deliverables per framework design: HTTP server+router → API/JSON →
  SSR string rendering → static export → dev server. WASM/streaming/ISR only
  with separate prototypes.
- Gate: simple full-stack application works end-to-end with real HTTP tests.

## Phase 10 — Production Tooling
- Deliverables: LSP (diagnostics first), `lint` based on existing checker rules,
  `doc` from comments/AST, VS Code `.qd` grammar. Debugger evaluated separately.
- Gate: developer completes examples without non-standard external tools.

## Phase 11 — Production Readiness
- Deliverables: security audit (green cargo audit/deny), Windows/Linux/macOS matrix,
  SBOM, reproducible release, full documentation verified against the actual CLI.
- Gate: all README/roadmap claims supported by that session's test/benchmark evidence.

## Owner decisions needed (before relevant phase starts)

1. Approve/revise hybrid memory model recommendation (Phase 04).
2. Framework trade name + registry domain (Phase 07/09).
3. Network grant & registry trust policy (Phase 06/07).
4. Whether Cranelift suffices, or evaluate LLVM with a measured prototype (Phase 05).
