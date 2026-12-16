# ADR-0012 — Hybrid Memory Model & Type System Direction

- Status: **Accepted** (owner decision; staged implementation)
- Date: 2026-12-15 (V2 Phase 04)

## Decision

1. **Hybrid memory model**: value semantics + shared-immutable heap data
   via reference counting (Rc now, Arc for concurrency) + arena for
   native bulk allocation + deterministic lifecycle. A full Rust-style
   borrow checker is **rejected**; minimal reference validation only if reference
   types are introduced.
2. **Cranelift** is the priority native backend; types/memory are designed
   backend-independent with an ABI contract in `QUAND_CRANELIFT_MEMORY_ABI.md`.
3. **Deterministic-capability networking**: explicitly scoped network grants in
   the manifest (Phase 06 design), denial coded E006.
4. **"Quand Framework"** is the official full-stack framework name (Phase 09+).
5. Type system: nominal + limited builtin generics; local hint-based
   inference expanded gradually; user-defined generics via
   monomorphization once the memory foundation is stable.

## Phase 04 implementation (minimal foundation)

- `Value::List(Rc<Vec<Value>>)` in the interpreter (clone = refcount bump;
  identical value semantics) + clone-heavy benchmark 815→355 ms (single-run).
- The checker rejects unreachable-after-return (E004+help).
- Invariants not yet satisfied are stated explicitly in the hybrid model doc.

## Rejected alternatives

- Single Rust-style ownership: rewrite cost on semantics + checker, deviating DX.
- Tracing GC now: the problem it solves does not exist yet (short process
  lifetime; host-Rust manages the interpreter).
- Arena only: poor for values escaping across functions/modules.
- Rc only for native: per-object allocation overhead; arena for bulk.
