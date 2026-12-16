# QUAND V2 — Phase 03 Compiler Architecture Audit

Date: 2026-12-15 · Baseline: `ecc9386` + Phase 02 changes (uncommitted, used as the working tree).
Method: read the actual source of all 15 modules + count diagnostic construction sites; re-ran the test baseline (52 PASS).

## 1. Current architecture (actual, not the target diagram)

```text
.qd/.quand (+ .qbuild bundle as an entry)
  -> ext.rs          extension classification, module resolution, entry validation
  -> Lexer           lexer.rs: token + Span(line,col); limits (200k tokens, 64KiB/line)
  -> Parser          parser.rs: recursive descent -> AST; expression-depth bound
  -> AST             ast.rs: spanned Type/Expr/Stmt/Pattern; Func/StructDef/EnumDef without a full span
  -> Checker         checker.rs: name resolution + type checking + exhaustiveness (ONE pass, 976 lines)
  -> (the validated program is used directly; no separate Typed AST/HIR)
  -> Interpreter     interp.rs (tree-walking, Grants capability)
     IR path         lower.rs -> ir.rs (verify/optimize) -> irinterp.rs
     Native path     lower.rs -> cranelift_backend.rs (JIT :598, AOT :579) ; native = Int/Bool subset
  -> Build           build.rs: import graph, SHA-256 cache, bundle/AOT exe
  -> Formatter       fmt.rs: AST -> source
  -> Diagnostics     diag.rs: Diag{file,Span,msg}; E00x codes via substring (code_for)
```

Orchestration: `main.rs compile()` (load → parse → resolve imports → check) is the
single funnel for the interpreter path; `build.rs` orchestrates the build/native path
itself (separate import scan via `scan_imports`). The parser entry, lexer, and checker
are free functions (`lex`, `parse`, `check`) — testable in isolation, and
starting in Phase 03 they are indeed unit-tested.

## 2. Component dependency map

| Module | Depends on | Used by |
|---|---|---|
| `diag.rs` | — (standard) | all |
| `lexer.rs` | diag | parser, (build via parser in main) |
| `parser.rs` | lexer, ast, diag | main, build (via main compile) |
| `checker.rs` | ast, diag | main |
| `interp.rs` | ast, diag | main (run/test) |
| `lower.rs` | ast, ir | main (irinterp/native), build (native AOT) |
| `ir.rs` | — | irinterp, lower, cranelift_backend |
| `cranelift_backend.rs` | ir | main run native, build AOT |
| `pkg.rs`, `pq.rs`, `fmt.rs` | std (+ml-kem) | main |
| `ext.rs` | std path | main, build |

## 3. Separate vs mixed stages

- Well separated: lexer/parser/AST/checker/IR/backend as modules; `ext.rs`
  is a successful precedent for policy separation from Phase 02.
- Mixed: (a) name resolution unified inside the checker; (b) pipeline orchestration
  scattered across `main.rs compile()` + `build.rs` (dual import scan: AST imports
  in main vs the `scan_imports` text scan in build — a potential inconsistency source);
  (c) diagnostic codes derived from message text (diag.rs `code_for`), not
  from where the error is created.

## 4. Architectural weaknesses (priority order)

1. **TD-02 — Substring diagnostics.** 26 direct `Diag::new` sites + 3 funnel
   helpers (`checker::diag`, `interp::diag`, `irinterp::diag`, `lexer::err`,
   `parser::err`) with ±140 call sites. E00x codes depend on message wording;
   renaming a message silently changes the code/`explain`. → Phase 03 Step 04.
2. **Point spans**: `Span{line,col}` without offset/end; `Func/StructDef/EnumDef`
   carry no full declaration span; tokens carry only a start span. Enough for
   a single-point caret today; a full `SourceSpan{start,end}` is deferred until
   the renderer needs multi-character highlighting (do not add fields without a need).
3. **Monolithic checker** (976 lines): hard to unit-test per rule; the Phase 03 mitigation
   is tests, not an aggressive split (a split without tests = a regression).
4. **Dual import scan** (AST vs text): risk that the build graph ≠ the runtime resolution.
   Documented; unification is a risky refactor candidate (noted in Phase 03,
   implemented only if tests cover it).
5. **Almost no unit tests** in lexer/parser/checker (0 of 15 src files before
   Phase 03; only ir.rs 2 + pq.rs 1). Behaviour was covered by black-box integration tests.
6. Index-based IR variables without SSA; a verifier exists (`ir.rs verify`) — the explicit
   lowering contract (12 unsupported rejections) is already correct and retained.

## 5. Technical risks

- 118 panic points (43 in the parser): malformed-input paths are covered by corpus+fuzz-smoke
  integration tests, not yet by per-module unit tests (TD-06, partly closed in Phase 03).
- The single JIT transmute `unsafe` (`cranelift_backend.rs:612`) — depends on
  the IR verifier; unchanged in this phase.
- Parser error = the first error stops (no recovery/cascade) —
  acceptable deterministic behaviour; full recovery is deferred.

## 6. Phase 03 recommendations (done this session)

1. Structured `Diag`: an explicit `code` field + optional `help`; `Diag::coded`
   at all direct/lexer/parser sites; checker/interp funnels migrated
   for the unknown/type categories; `code_for` retained only as a
   documented fallback for funnels not yet migrated.
2. Unit tests for lexer/parser/checker/diag/IR + differential interpreter-vs-IRinterp.
3. Pipeline/diagnostic/semantic documentation + ADR-0011; no stage rewrite.

## 7. Components that must NOT be rewritten in this phase

Lexer (proven + limits), recursive-descent parser, IR+verifier, native-subset lowering
with explicit rejections, interpreter, SHA-256 build cache,
the `ext.rs` resolver. Changes are confined to diagnostics + tests + documentation.
