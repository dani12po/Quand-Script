# Quand Ownership & Borrowing (Phase 04)

## Decision summary

Quand does **not** adopt Rust-style single ownership. Owner model:
counted shared ownership (Rc) over immutable data + no raw references
in the language. This section details the rules applying **now**
and requirements for future features.

## Currently applicable rules (fulfilled & tested)

1. Heap-backed values (List now; String/struct/enum conceptually)
   are copied as values; copies share unobservable immutable data.
2. No language operation moves a value out of its source variable;
   source variable remains usable (value semantics copied).
3. Mutation only by assignment to a local `mut` variable owned by that scope itself;
   no assignment through indexing/field (language does not support it).
4. Future capture: copies/shared-immutable only (no closures yet).

## If reference types are introduced (mandatory requirements, design)

- Reference target must live longer than its user: checker rejects
  references escaping the target definition scope or stored into a structure
  with longer lifetime (escape prevention).
- One active `ref mut` per target at a time; many immutable `ref`s allowed.
- Reborrow follows the same scope hierarchy.
- Violation = coded checker error (new E012 code prepared in that phase),
  not unchecked assertion.

Until reference types exist, the above rules are a design contract — **not**
a feature. Implementing them now without reference types is a placeholder:
forbidden by phase instructions.

## Destruction

Deterministic: end of scope (interpreter host drop), end of execution (future
native arena), and error paths (`Err` propagation still drops
temporary values). No finalizers from Quand code.
