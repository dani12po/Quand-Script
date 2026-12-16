# Quand Hybrid Memory Model (V2 Phase 04)

Owner decision: **hybrid** — value semantics + ownership-aware values +
reference counting + arena + controlled borrowing + deterministic lifecycle.
This document is the formal specification; implementation is incremental (status in each section).

## 1. Value semantics

- Primitives (`Int/Float/Bool/Unit`): copy by value, stack/scalar.
- Heap-backed immutable (`String`, `List[T]`, struct, enum payload):
  **shared-immutable** — value copies share data, cannot be observably
  different because there is no shared mutation in the language. Equality remains structural.
- No mutation through alias: assignment only to local `mut` variables;
  indexing cannot be assigned. Large: `List` clone = `Rc` bump (v1);
  `Str` follows (next stage, measured).

## 2. Ownership

- Every heap-backed value has counted shared ownership (Rc),
  not Rust-style single owner. "Ownership-aware" means data lifecycle is
  determined by refcount+runtime scope, not static move-checking.
- Transfer: function arguments & returns **transfer/copy counted references**
  (value semantics preserved); no use-after-move
  because there is no move-out — prior borrower remains valid while refcount > 0
  (guaranteed by Rc). Consequence: no dangling from moving a user.
- Destruction: deterministic — refcount zero at end of scope / last value
  dropped (Rust host drop in interpreter; arena bulk-reset in native
  heap stage, see ABI doc). No unpredictable GC pause.
- Across modules: same (values, not raw pointers).

## 3. Reference counting (Rc now, Arc later)

- Lifecycle: clone = +1; drop = −1; deterministic dealloc at 0.
- Cycles impossible *at present*: no weak refs & no structure
  can reference itself through the language (tree values). If future features
  allow cycles, weak references must be added first.
- Thread-safety: `Rc` is single-threaded only. Concurrency features (Phase 08)
  must use `Arc` (or message-passing) — value representation must be replaceable
  Rc→Arc without changing language semantics (internal `Shared<T>` abstraction).
- Rc is **not** a substitute for borrow checking for shared mutation — shared
  mutation does not exist in the language.

## 4. Arena

- Role: grouped allocations with execution lifetime for native heap (Object
  post-expansion): create arena at start of execution, allocate while running,
  bulk-free at end (or per-request for server).
- Rule: arena references must not be stored beyond arena boundary;
  interpreter needs no arena (host Rc). Cross-arena reference = rejected by
  design (no representation in the API allows it).
- Nested arena: stack discipline only (inner freed before outer).

## 5. Borrowing/aliasing (minimal, honest)

The language currently **has no reference types**, so no borrowed
reference can dangle from Quand code. What applies now:
aliasing is shared-immutable only (safe). If reference types are introduced
(Phase 04+), requirement: lifetime validation in checker (reference must not
escape its target's scope) — **not copying the full Rust borrow checker**;
minimal rules: one active mutable reference per target, immutable references
unrestricted, escape prevented by scope checker.

## 6. Resource lifecycle

- Future file/network/lock resources are wrapped in typed values with
  deterministic drop (RAII-style): closure at end of scope including
  error paths (interpreter propagates error with host drops).
- Async/cancellation (Phase 08): resources owned by task; cancellation =
  forced drop in reverse acquisition order (documented in that phase).

## 7. Invariants & enforcement

| Invariant | Enforcement |
|---|---|
| No use-after-free/dangling from Quand code | Rc (refcount>0 while a user exists) + no raw references in language |
| No double destruction | Single refcount per allocation |
| No invalid mutable aliasing | Shared mutation does not exist in language |
| Arena not used after destroy | Arena boundary in native API; interpreter N/A |
| No interp↔IR type confusion | Single checker + IR verifier |
| Resource lifecycle leak | Deterministic drop; future typed resources |

Not yet fulfilled (honest): native arena, Arc, static borrow validation for
reference types (type does not exist yet), network resource cleanup (does not exist yet).
**Full memory safety not claimed** beyond invariants fulfilled above.
