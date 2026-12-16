# QUAND V2 — Feature Matrix (Phase 01)

Date: 2026-12-15 · Status: Implemented / Partially / Experimental / Planned / Unsupported / Deprecated.
Basis: actual source + 41 green tests this session (not claims from old documents).

## 1. Language & compiler

| Feature | Status | Evidence |
|---|---|---|
| Lexer (indentation, string escapes, comments) | Implemented | `lexer.rs`; token/line limits |
| Parser (fn/var/control flow/struct/enum/match/import) | Implemented | `parser.rs`, `docs/language/grammar.ebnf` |
| Strict static type checker (no implicit conversion) | Implemented | `checker.rs` (976 lines) |
| `List[T]`, bounds-checked indexing, `for x in list` | Implemented | interpreter + checker; `examples/list.quand` |
| `Option`/`Result`, explicit conversions | Implemented | AST `Type::Option/Result`; integration tests |
| Match + exhaustiveness | Implemented | checker rejects non-exhaustive matches (tests exist) |
| Generics | Unsupported | Absent from AST/checker (only builtin `List[T]`/`Option[T]`) |
| Type inference for unannotated declarations | Partially | Local inference in the checker; not full Hindley-Milner |
| Coded diagnostics + caret + `quand explain` | Implemented (structured, funnel migration partial) | `diag.rs` `Diag::coded` + help; lexer/parser/main & unknown-category migrated (Phase 03, ADR-0011); remaining fallback = TD-02 |
| Deterministic + idempotent formatter | Implemented | `fmt.rs`; integration test |

## 2. Execution

| Feature | Status | Evidence |
|---|---|---|
| Interpreter (recursion ≤512, step limit, checked arith) | Implemented | `interp.rs` |
| IR + verifier + optimizer + IR interpreter | Implemented | `ir.rs`, `irinterp.rs` |
| Native JIT (Cranelift) | Implemented — Int/Bool/Unit subset | `cranelift_backend.rs:598`; differential parity test |
| Native AOT (.exe via object + C runtime) | Implemented — same subset | `build.rs:286`; native provenance test exists |
| Native String/Float/List/struct/enum/match/for | Unsupported (explicitly rejected) | `lower.rs`, 12 unsupported messages |
| Ownership/borrowing/lifetimes | Unsupported | Absent from checker/AST |
| Async/concurrency | Unsupported | No supporting runtime |
| WASM backend | Planned | No separate target yet |

## 3. Ecosystem & tooling

| Feature | Status | Evidence |
|---|---|---|
| CLI: version/check/run/test/fmt/new/explain/build/clean | Implemented | `main.rs` dispatch |
| Official `.qd` extension | **Unsupported** (Phase 02) | 0 `.qd` files; 47 hardcoded `.quand` references |
| Legacy `.quand` | Implemented (the only path) | All resolvers/help/CI |
| Deeper: default-deny fs capability | Implemented (language level) | `Grants` + `quand.manifest`; not an OS sandbox |
| Local package manager (install/verify, checksum) | Implemented (local only) | `pkg.rs`; no registry/version resolver |
| Registry, version constraints, update/remove | Planned | Phase 07 — no CLI yet |
| ML-KEM-768 KEM | Experimental | `pq.rs` via `ml-kem 0.3.8` (upstream not yet independently audited) |
| Stdlib builtins (len, conversions, limited fs/time/random) | Partially | Interpreter builtins; `random_int` is not a CSPRNG |
| LSP / debugger | Unsupported | No source |
| Web framework / `quand dev` | Planned | Roadmap only |
| `.quand` (as an extension) | Planned-deprecated | Becomes legacy after Phase 02 (not yet deprecated) |

## 4. Quality

| Aspect | Status |
|---|---|
| Per-module unit tests | Partially — 3 unit tests across 15 src files |
| Black-box integration tests | Implemented — 38 tests including 3-backend parity, tamper, fuzz smoke |
| CI (fmt/clippy/test/examples) | Partially — Ubuntu only, no release/native/audit |
| Reproducible benchmarks | Partially — `docs/performance/` exists, V2 re-run needed |
