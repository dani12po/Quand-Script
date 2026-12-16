# QUAND — Next Generation Gap Analysis

Date: 2026-12-15 · Basis: actual source at HEAD `ecc9386` + Phase 02/03 working tree (80 tests verified by `cargo test` in the Phase 03 session).
Status: IMPLEMENTED / PARTIAL / PROTOTYPE / PLANNED / MISSING / BLOCKED.

## 1. Capability assessment

| Capability | Status | Evidence / notes |
|---|---|---|
| Lexer (indentation, limits, spans) | IMPLEMENTED | `lexer.rs` + 7 unit tests |
| Recursive-descent parser + spanned AST | IMPLEMENTED | `parser.rs`, `ast.rs` + 5 unit tests |
| Strict static type checker | IMPLEMENTED | `checker.rs` + 6 unit tests |
| Type inference (local) | PARTIAL | Annotation-position inference; no generics/cross-function inference |
| Generics | MISSING | Only the builtin `List[T]`/`Option[T]`/`Result[T,E]` |
| Struct/enum/match exhaustiveness | IMPLEMENTED | checker + interpreter |
| Closure / first-class function | MISSING | Functions are named top-level declarations only |
| Module/import + `.qd` canonical + legacy `.quand` | IMPLEMENTED | `ext.rs`, deterministic resolver + ambiguity error |
| Interpreter (limits, checked arith) | IMPLEMENTED | `interp.rs` |
| IR + verifier + optimizer + IR interpreter | IMPLEMENTED | `ir.rs` (verify/optimize) |
| Native JIT/AOT (Cranelift) | PARTIAL | Int/Bool/Unit subset; explicit rejection in `lower.rs` |
| Native String/Float/List/struct/enum/match | MISSING | Explicitly rejected |
| Deterministic/idempotent formatter | IMPLEMENTED | `fmt.rs` |
| Test runner (`quand test`) | IMPLEMENTED | `test_*` functions |
| Project generator (`quand new`) | IMPLEMENTED | `main.qd` |
| Build system (graph, SHA-256 cache, bundle) | IMPLEMENTED | `build.rs` |
| Local packages (install/verify checksum) | PARTIAL | No registry/version resolver/signing |
| fs Capability (default-deny, language level) | PARTIAL | Not an OS sandbox; network/process do not exist yet |
| Stdlib builtins (print/len/conversion/text/math/fs/time/random) | PARTIAL | Functions embedded in the interpreter, not `std/` modules |
| Crypto ML-KEM-768 (KEM) | PARTIAL | `pq.rs` via `ml-kem 0.3.8`; upstream not yet independently audited |
| HTTP client/server, JSON, TOML, YAML, database | MISSING | No implementation |
| Async/concurrent | MISSING | No runtime |
| Ownership/borrow/GC | MISSING | Design only (`QUAND_MEMORY_MODEL_DESIGN.md`) |
| LSP, debugger, REPL, doc generator, linter | MISSING | Do not exist yet |
| Web framework (routing/SSR/dev server) | PLANNED | Design in `QUAND_FULLSTACK_FRAMEWORK_DESIGN.md` |
| Package registry/Git dependency/workspace | PLANNED | Phase 07 |
| CI (fmt/clippy/test/examples) | PARTIAL | Ubuntu only; no matrix/release/native/audit (BLOCKED) |
| `cargo audit`/`cargo deny` | BLOCKED | Components unavailable in the toolchain |

## 2. Initial benchmarks (not a performance claim)

Identical workload: naive recursive `fib(25)`, median of 3 runs, Windows, release binary:

| Backend | Median | Notes |
|---|---:|---|
| Interpreter | ~511 ms | includes process startup |
| IR interpreter | ~350 ms | |
| Native JIT (Cranelift, incl. JIT compilation) | ~40 ms | |
| Rust `rustc -O` (finished exe) | ~25 ms | Rust compilation time **not** included |

Honest conclusion: the native JIT is comparable in order of magnitude to Rust on this integer micro-workload; no I/O/memory workload has been measured. Full methodology:
`QUAND_PERFORMANCE_STRATEGY.md`.

## 3. Gap vs comparators (technical capabilities)

| Area | Python | Rust | Next.js/TS | Quand today |
|---|---|---|---|---|
| Productivity/ecosystem libraries | Very broad | Compiled | Mature framework | Language core works; minimal stdlib |
| Static typing | Optional (mypy) | Strong + generics/traits | TS generics | Strong subset; no generics/traits |
| Native performance | Interpreter | Optimal native | JS runtime/V8 | JIT subset Int/Bool (~competitive on fib) |
| Memory safety | GC | Ownership | GC (JS) | Limits-only; model not yet chosen |
| Async | asyncio | tokio/executor | Event loop | Absent |
| Full-stack web | Django/etc. | axum/etc. | Complete Next.js | Absent |
| Tooling (LSP/debug/test) | Mature | Mature | Mature | fmt/test/new work; no LSP/debugger |

## 4. Biggest gap risks

1. **Memory model not yet decided** — blocks native heap expansion & concurrency.
2. **Stdlib embedded, not modular** — the API is hard to document/evolve.
3. **Network I/O & JSON absent** — blocks HTTP/framework/database.
4. **Narrow native subset** — real applications cannot yet be compiled natively.
5. **Lagging tooling** — without LSP/debugger, DX is far behind Python/TS.
6. **Supply-chain toolchain not yet green** — `cargo audit` repeatedly BLOCKED.

## 5. Decisions needed from the owner

See `QUAND_NEXT_GENERATION_IMPLEMENTATION_PLAN.md` §Decisions: the memory model,
whether the stdlib `std/` scope is `.qd` source vs Rust builtins, the order of
HTTP-server before framework, and the registry policy (Phase 07).
