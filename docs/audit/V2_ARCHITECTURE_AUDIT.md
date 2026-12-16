# QUAND V2 — Architecture Audit (Phase 01)

Date: 2026-12-15 · Based on the actual source at HEAD `ecc9386`.

## 1. Actual pipeline

```text
Source (.quand; .qd not yet official — Phase 02)
  -> Lexer            lexer.rs   indentation INDENT/DEDENT, # comment, escapes;
                                   MAX_TOKENS=200_000, MAX_LINE_BYTES=65_536
  -> Parser           parser.rs  recursive descent; MAX_EXPR_DEPTH; error = Diag
  -> AST              ast.rs     Type/Expr/Stmt/Pattern + Span
  -> Checker          checker.rs name resolution + type checking in a single pass
                                   (no separate Name Resolution stage / Typed HIR)
  -> Diagnostics      diag.rs    Span+Diag; E00x codes via message substring-match
                                   (code_for) — NOT a structured error enum
  +-------------------+-------------------+-------------------+
  v                   v                   v                   v
Interpreter       IR + IRInterp      Lowering -> Cranelift   Formatter (fmt.rs)
interp.rs         ir.rs (verify/     lower.rs ->              Package mgmt (pkg.rs)
Grants capability optimize)          cranelift_backend.rs     Build/cache (build.rs)
                   irinterp.rs        JIT :598 / AOT :579
```

CLI dispatch: `main.rs` — the `run` subcommand chooses the backend
`interpreter|irinterp|native` (`main.rs:353,360`); `build` uses
`build.rs` (dependency graph from imports, SHA-256 cache, `.qbuild` bundle,
native executable via Cranelift object + external C runtime).

## 2. Gaps against the V2 target (Phase 03)

| Target | Actual state | Assessment |
|---|---|---|
| Separate Name Resolution | Unified in `checker.rs` (976 lines, largest file) | Architectural debt; split only when touching the checker |
| Typed HIR | Absent; the AST goes directly to interpreter/IR | Do not add a stage for the diagram's sake — only on a real need (diagnostics/inference) |
| Typed, verifiable IR | Present: `IrType`, `ir.rs:134 verify`, `ir.rs:372 optimize`, deterministic via lowering | Meets the target's core requirement |
| IR independent of the frontend | IR uses frontend types loosely (Int/Bool subset in lowering) | Partially — the native subset is bounded by `lower.rs` |
| Structured diagnostics | Codes derived from message substrings (`diag.rs code_for`) | **Fragile**: wording changes silently change `explain` codes. Phase 03 priority |
| Parser error recovery | The first error stops parsing (`Diag`) | Partially — enough for an MVP, no recovery yet |
| Memory model | Interpreter values + runtime limits; no ownership/GC | Unsupported (by design at present) — design audit in Phase 04, do not claim memory-safe |

## 3. Per-module responsibilities (actual)

| Module | Responsibility | Notes |
|---|---|---|
| `ast.rs` | Language type definitions + Span | Clean, 221 lines |
| `lexer.rs` | Tokenization + anti-DoS limits | 0 unit tests |
| `parser.rs` | Grammar → AST | 43 panic!/unwrap/expect — the main path remains `Diag` |
| `checker.rs` | Scope, types, match exhaustiveness, mutability | Largest file; split candidate |
| `interp.rs` | Tree-walking execution, builtins, `Grants` | `MAX_CALL_DEPTH=512`, `MAX_STEPS=10^7` |
| `ir.rs`/`irinterp.rs` | IR, verifier, optimizer, IR interpreter | 2 unit tests (the only ones in the compiler core) |
| `lower.rs` | AST→IR, native subset | 12 explicit rejections of non-Int/Bool features |
| `cranelift_backend.rs` | Cranelift JIT+AOT | The repo's only `unsafe` (:612) |
| `build.rs` | Graph, hash cache, bundle, native exe | Cache SHA-256-verified before use |
| `pkg.rs` | Local packages + lockfile | No registry/version resolver (Phase 07) |
| `pq.rs` | Hex ML-KEM-768 wrapper | No home-grown algorithm (correct) |
| `fmt.rs` | Deterministic AST→source | Idempotence tested via integration |
| `main.rs` | CLI for all subcommands | Help still `<file.quand>` |

## 4. Architectural decisions NOT changed by this audit

- The single-package structure is retained (not a workspace) until there is a technical reason.
- The three execution paths (interpreter/IR/native) are retained with the existing differential
  test (`parity_three_backends_agree`).
- Lowering explicitly rejects unsupported features — correct behaviour,
  must not be replaced by a silent fallback.
