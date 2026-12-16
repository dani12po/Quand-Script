# Quand — Architecture Overview

## System
Quand = language (`.qd`, Python-like, indentation, static typing) + Rust toolchain.

Pipeline: `source → lexer → parser → AST → semantic/type checker → backend`

Staged backends (ADR-0002):
1. **Interpreter** (Phase 1, active now) — proves the language end-to-end: `quand run`.
2. **Cranelift** (Phase 2 candidate) — native code, easy distribution, fast compile.
3. **LLVM** (optional Phase 2+) — full optimization if the toolchain is available in CI.

## Components
| Component | Responsibility | Status |
|---|---|---|
| `quand` CLI (Rust, zero-dependency) | `version`, `check`, `run` | Phase 1 ✅ |
| Lexer/Parser/AST | tokens, indentation grammar, spans for diagnostics | Phase 1 ✅ |
| Type checker | minimal static typing: Bool/Int/Float/String/Unit, mismatch, unknown ident, scope, mutability | Phase 1 ✅ |
| Interpreter runtime | tree-walking execution, scoped environment, recursion limit (safe from host stack overflow) | Phase 1 ✅ |
| Native backend | Cranelift/LLVM | Phase 2 ⏳ |
| Stdlib/SDK, PM, Web, PQC, AI | see roadmap | ⏳ |

## Backend trade-offs
- Interpreter: portable, dependency-free, suited to language validation; slow, not native.
- Cranelift: lightweight JIT/AOT, Rust-native API, fast compile; limited optimization.
- LLVM: best optimization; heavy, requires LLVM/clang (absent on the audit machine) → distribution risk.
Decision: start with the interpreter, evaluate Cranelift vs LLVM in Phase 2 with real benchmarks. No "native/as fast as Rust" claim before codegen+benchmarks exist.
