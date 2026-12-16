# Semantic Analysis (Checker)

One pass in `checker.rs` (`check(file, &Program)`) combining:

- **Name resolution**: global function/struct/enum declarations; per-function local
  scope with shadowing allowed (an inner `let` shadows the outer one, discarded
  when the block ends — scope does not leak between functions).
- **Type resolution/validation**: builtin types + `List`/`Option`/`Result`
  + named types must be registered (struct/enum); unknown → E002.
- **Strict type checking**: no implicit conversions; annotations required in positions
  that cannot be inferred (e.g. empty `None`/`Ok`).
- **Calls**: unknown function → E002; argument count & types are checked;
  builtins (`print`, `len`, conversions, text, grants-limited fs, pq_*) are validated
  per arity/type.
- **Assignment**: only `mut` variables (E008); types must match (E003).
- **Return**: return type is checked; a non-Unit function without a return on every
  path → E009.
- **Operators**: per-operator type rules (same-type numerics, bool for
  logic, comparable for comparison) → E003.
- **Match**: per-enum exhaustiveness + duplicate arm/wildcard → E010.
- **Struct/enum**: access to a nonexistent field → E002 (`has no field`); unknown enum
  variant → E002.

What the checker does **not** do (accepted limitations):

- No cross-function generic inference; homogeneous `List[T]` only.
- Unreachable code after `return` is not checked.
- Module visibility: all functions of an imported module are visible (flat namespace);
  no `pub`/private.
- Ownership/borrow checking: none (Phase 04).

Contract: a program passing `check()` is safe for the interpreter & lowering to use;
the native backend still explicitly rejects unsupported subsets in
`lower.rs` (not the checker's task). Unit-tested in `checker.rs` (valid, E003,
E002 identifier/function, E008, shadowing) + integration `tests/cli.rs`.
