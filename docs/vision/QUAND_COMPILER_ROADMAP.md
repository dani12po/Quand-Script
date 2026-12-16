# Quand Compiler Roadmap

Verified initial state (Phase 03): modular pipeline lexer→parser→AST→
checker(1 pass)→interp/IR/native; structured diagnostics partially (TD-02);
80 tests. This roadmap continues without a rewrite.

## Work order

| # | Item | Value | Risk | Gate |
|---|---|---|---|---|
| C1 | **Complete checker/interp diagnostic-funnel migration** by category (E003/E005–E011) to `Diag::coded` | Medium | Low (mechanical + guard tests per category) | Unit tests for codes per category |
| C2 | **Range spans** (`end_line/end_col`) only if LSP/diag renderer needs highlighting — not now | Low now | Medium (touches lexer+AST) | Defer until a real consumer |
| C3 | **Unify import scan** in build.rs (text) with AST resolution in main.rs | Medium (graph consistency) | Medium | Differential graph test for ambiguous `.qd/.quand` |
| C4 | **Split checker** (name resolution vs type checking) only after C1 + unit tests per rule | Medium | High without tests | All checker unit tests green before & after |
| C5 | Expand IR verifier (ret-type mismatch, duplicate block terminator) + tests | Medium | Low | Invalid-IR unit tests |
| C6 | Gradual native expansion: Float → String → List → struct/enum/match (Phase 05) | High | High | Differential test per feature; explicit rejection remains for the rest |
| C7 | Measured optimization passes: const-fold/IR already partially exists (`ir.rs optimize`); add CSE/inlining only with correctness tests | Medium | Medium | Benchmarks + differential |
| C8 | Separate HIR/IR (MIR) **only if** generics/memory model requires it | Unclear | High | Phase 04/05 decisions based on prototypes |

## What will not be done

- Rewrite of pipeline/lexer/parser/IR (proven to work, 80 tests).
- LLVM migration without a benchmark/prototype comparison against Cranelift on a real workload.
- Any new syntax without checker+interpreter+tests (language iteration in
  `QUAND_LANGUAGE_VISION.md`).
