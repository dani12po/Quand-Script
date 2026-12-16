# QUAND V2 — Phase 04 Type System Audit

Date: 2026-12-15 · Baseline verified this session: 80 tests PASS (34 unit + 46 integration), HEAD `ecc9386` + Phase 02/03 working tree.

## 1. Actual type system

Types (`ast::Type`): `Int Float Bool String Unit List[T] Option[T] Result[T,E] Named`.
Single-pass checker (`checker.rs`): named-type validation, local hint-based inference
(`check_expr_hint`), strict with no implicit conversion, argument arity+types,
return, mutability, exhaustiveness, duplicates (type/field/variant/function/parameter
rejected — `checker.rs:69-149`), local shadowing allowed.

## 2. Capability classification

| Capability | Status | Evidence |
|---|---|---|
| Primitives + List/Option/Result | IMPLEMENTED | checker+interp+tests |
| Nominal struct/enum + fields/variants | IMPLEMENTED | `validate_type`, duplicates rejected |
| Type inference (optional local annotation + hint) | PARTIAL | `check_expr_hint`; unannotated `None/Ok` explicitly rejected |
| Function signatures (params+return) | IMPLEMENTED | `Func{params,ret}`; arg count/type checked |
| Mutability (`let` vs `mut`) | IMPLEMENTED | E008 |
| Scope/shadowing, deterministic lookup | IMPLEMENTED | `scopes` stack; shadowing unit test |
| Duplicate declarations | IMPLEMENTED | checker:69-149 |
| Unreachable after return | IMPLEMENTED (Phase 04) | newly added this session (E004+help) |
| Match exhaustiveness | IMPLEMENTED | E010 |
| Generics (user-defined) | MISSING | Builtin List/Option/Result only; design in `QUAND_TYPE_SYSTEM_DESIGN.md` |
| Function types / closure | MISSING | Absent from the AST |
| Reference types / lifetimes | MISSING | No syntax & checker |
| Ownership/move checking | MISSING | Values are copied; design in `QUAND_OWNERSHIP_AND_BORROWING.md` |
| Traits/interfaces, type alias | MISSING | Design only |
| Module visibility (pub/private) | MISSING | Flat import namespace |
| Interpreter values | IMPLEMENTED | `Value` enum; List now `Rc<Vec<Value>>` (Phase 04) |
| IR types & verifier | IMPLEMENTED | `IrType{Int,Bool,Unit}`; complete verify incl. ret/args/terminator |
| Native type representation | PARTIAL | Cranelift subset; no heap types yet |
| Checker↔runtime consistency | PARTIAL | Differential tests exist for the Int/Bool subset; heap types are interp-only |

## 3. Key findings

1. Duplicates & arguments & returns & exhaustiveness are already strong — not a gap.
2. The real Phase 04 gap: no ownership/reference concept at all;
   `Value::List(Vec)` cloning is expensive (measured: clone-heavy workload 815 ms).
3. `Str(String)` still fully cloned (35 sites) — the next Rc candidate,
   deferred (wide-reaching change; value measured per string workload).
4. The checker did not reject unreachable code (now fixed).
5. The IR verifier is complete for the current model; return verification already existed
   (`ir.rs:338-357`) — no verifier changes this session.
