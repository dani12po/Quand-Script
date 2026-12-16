# Quand Cranelift Memory ABI (Phase 04 design, not an implementation)

Selected backend: **Cranelift** (owner decision). This document is the
future contract so that the type/memory design remains backend-independent.

## Target representation

| Language type | Target native representation |
|---|---|
| Int/Bool/Unit | Cranelift scalars (currently: i64/i8/unit) |
| Float | f64 (Phase 05 expansion) |
| String/List/struct/enum | Pointer to runtime object (refcount header + payload); fixed layout per type, explicit enum discriminant |
| Reference (future) | Plain pointer + validity enforced by checker (not runtime) |

## Runtime operations (helpers, not raw inline)

- `q_rc_clone(ptr) -> ptr`, `q_rc_drop(ptr)`: bump/decrement; last drop
  calls the type-specific destroyer.
- `q_arena_alloc(arena, size, align) -> ptr`, `q_arena_reset(arena)`.
- Error: no unwinding; functions return discriminant status
  (like the interpreter IR pattern) — the error contract is explicit in the ABI, not
  assumed. Traps (div-zero/overflow) remain defined traps, tested differentially.

## ABI transfer rules

- Heap-backed arguments: caller clones (Rc bump) before the call;
  callee is responsible for dropping its reference (owned parameter).
- Heap-backed return: callee transfers one count belonging to the caller.
- Unit: no result register (consistent with current IR verifier).

## What does not change (Phase 04)

Existing JIT/AOT for the Int/Bool subset remains exactly as now;
no new ABI code in this phase. Existing JIT unsafe transmute is
documented as TD-07 debt to audit during heap expansion.
