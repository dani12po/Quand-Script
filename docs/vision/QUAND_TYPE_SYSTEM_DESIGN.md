# Quand Type System Design (Phase 04)

## Principles

One authoritative checker; interpreter/IR/native do not redefine
type compatibility. Types are nominal (named struct/enum) with
limited generic builtins (`List/Option/Result`).

## Compatibility & inference (actual)

- Structural equality over `Type` after name resolution; no subtyping
  and no implicit conversions (Int≠Float≠String).
- Local inference based on hints from annotation/expectation context
  (`check_expr_hint`); positions without hint and without annotation that are ambiguous
  (`None`, `Ok`, empty list) are explicitly rejected — not guessed.
- Inference evolution (Phase 04 design): extend hint propagation to function
  arguments & struct fields; keep rejecting ambiguous cases with message + help.
  Full Hindley-Milner **rejected** for now (cost/complexity,
  low value for a language with required annotations in many positions).

## Generics (design, no syntax yet)

Order: (1) simple type alias (`type Name = T`) once parser supports it;
(2) limited functional generics with monomorphization at lowering;
(3) type parameters on struct/enum. Trait constraints **deferred** until
(2) is proven; do not add generic syntax before checker+IR+native
semantics are complete.

## Function types & closure (design)

Functions are currently named top-level declarations. Future closures must
answer: capture mode follows memory model (§ hybrid doc): capture
value copies/shared-immutable (Rc bump) — no mutable capture-by-reference
until Phase 04 aliasing rules are implemented and tested.
Function type as a value: only if the above capture mode is satisfied.

## Module visibility

Currently flat (everything from an imported module is visible). Design: explicit `pub`
on the module surface is a potential breaking change — separate ADR decision
before any syntax.

## Relations between stages (no duplication)

Name resolution + type checking remain a single checker pass (Phase 03 decision:
do not split without proven need). Future ownership/borrow validation =
additional checker pass *only* if reference types are introduced,
and the IR verifier remains the authority for representation invariants. Runtime does not
re-validate types (trust in checker+verifier), except
capability & limits checks.
