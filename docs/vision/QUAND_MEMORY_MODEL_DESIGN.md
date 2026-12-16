# Quand Memory Model — Design Proposal (Phase 04 input)

Status: **DESIGN, not yet implemented, awaiting owner decision.**
Written as input to the Phase 04 ADR, not a security claim.

## Actual state (verified)

- Interpreter: values (`interp::Value`) are copied (cloned) between scopes/calls;
  no explicit ownership/borrow/GC. Current safety = Rust host
  (no `unsafe` in interpreter) + resource limits (steps, depth,
  list/source size). Caller cannot trigger use-after-free from Quand
  code because there are no raw pointers in the language.
- Native: only Int/Bool/Unit on stack/register — no heap objects yet,
  so heap memory problems have **not yet appeared** in native.
- One `unsafe` (JIT fn ptr transmute) depends on IR verifier.

## Options evaluated

| Option | Fit with current architecture | Cost | Risk |
|---|---|---|---|
| 1. Ownership + borrowing (Rust-style) | Low: clone-based checker + interpreter semantics must be rewritten; DX far from Python-like | Very high | Broad regressions; new syntax without enforcement = danger |
| 2. Region/arena for immutable data (list/string/struct computed results) | High: fits existing immutable value semantics; arena reset per run/program | Medium | Arena leaks in long-running programs → needs per-request/per-function sub-arenas |
| 3. Reference counting (Rc/Arc in value representation) | Medium: clones become cheap; cycles impossible (language has no cyclic references currently) | Medium (Value repr) | Shared mutation if RefCell-style added — avoid shared mutability |
| 4. Tracing GC | Low now: Rust-host interpreter already manages memory; full GC only relevant with standalone runtime/native heap | High | Complexity, unmeasured GC pauses |
| 5. **Hybrid (recommended)** | (2)+(3) incrementally | Incremental | Controlled per stage |

## Recommendation (for decision in Phase 04)

1. **Declare the official model**: value semantics; immutable collection data;
   no user-observable aliasing; mutation only via local `mut` variables
   (not via references). This honestly describes existing semantics.
2. **Stage 1 (interpreter)**: replace large list/string representation with
   internal reference counting (`Rc`) behind the same `Value` —
   semantics unchanged, cheap clones. Verification: clone-heavy benchmark +
   entire suite green.
3. **Stage 2 (native heap)**: when String/List enter native (Phase 05),
   use per-execution arena + explicit free at end of program (not per-object),
   because native Quand programs are short-lived (CLI/batch). For
   long-running server (Phase 09), per-request arena — decision measured from
   real need, not speculation.
4. **Borrow checker: deferred indefinitely** until a feature
   needs it (references/shared mutation). Do not add lifetime syntax
   that is not enforced.

## Consequences & migration

No breaking language change. Changes limited to internal representation +
benchmark validation before/after. ADR-0012 (written in Phase 04) becomes
the final decision; this document is its input material.
