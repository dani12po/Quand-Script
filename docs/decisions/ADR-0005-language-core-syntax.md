# ADR-0005 — Language Core Syntax & Semantics (V02)

Status: accepted for the implemented steps (2026-12-15); later steps follow the V02/P01 prompt step by step.

## Context
Phase 1 MVP: 13 keywords (fn let mut if elif else while return true false and or not), types Bool/Int/Float/String/Unit. V02/P01 adds collections, for, Option/Result, struct/enum/match, Unicode strings, explicit conversions, local modules — with a maximum keyword limit of 20 (V00) and one standard way for one thing.

## Decision
1. **Final keywords (max 19):** the original 13 + `for`, `in` (implemented in this session) + `match`, `struct`, `enum`, `import` (implemented in the next V02 step; reserved now, not yet tokens). `break`/`continue` are NOT added (requires its own ADR; remaining slot = 1). `Some/None/Ok/Err` are builtin constructors, not keywords. `print` and `len` are reserved builtin names.
2. **List:** homogeneous `List[T]`; literal `[a, b]`; an empty list must be inferred from a typed annotation/context (`let xs: List[Int] = []`), without context = compile error. Indexing `xs[i]` is bounds-checked: negative/≥len = located runtime error. `len(xs)` = number of elements. Lists are immutable at this stage (no element-mutation syntax; list-variable mutation remains via `mut`).
3. **For:** `for x in list:` — iteration over `List[T]` only; the loop variable is immutable, scope is per-iteration (checker/interpreter parity). String iteration is not allowed at this stage.
4. **Unicode strings:** `len(s)` = number of Unicode scalars (`chars().count()`), NOT bytes and NOT grapheme clusters. Consequence: a string with combining characters has len > the grapheme count; documenting this in the spec is mandatory before a substring API is added (V02 step 6).
5. **Resource limits (P1 audit):** source ≤ 1.048.576 bytes (checked before lexing), tokens ≤ 200.000, lines ≤ 65.536 bytes, list-literal elements ≤ 100.000; plus the previous limits (expr depth 100, call depth 512, steps 10.000.000). Every violation = deterministic error, not a crash/unbounded allocation.
6. **Float:** the result of a non-finite float operation (NaN/±∞), including from division by 0.0, is a runtime error. Float literals are always finite (the parser rejects literal overflow via Rust parsing). With this, float `==` never encounters NaN in the interpreter.

## Consequences
- Keywords used as identifiers (`for`, `in`, `len` as a function name) now become errors — breaking for hypothetical MVP programs using those names; no repo example does so (verified: existing examples/tests remain green).
- `Type` is no longer `Copy` (because of `List(Box<Type>)`) — internal impact only.

## Rejected alternatives
- Python-style indexing (negative from the end): adds unexpected semantics; explicit bounds-checking was chosen.
- String indexing/character iteration now: deferred to V02 step 6 with an explicit grapheme definition.
- `break`/`continue` now: consumes the last keyword slot without a real example-driven need.
