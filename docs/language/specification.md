# Quand Script — Specification (MVP, Phase 1)

Status: MVP defined by the implementation in `crates/quand/src/` + tests. Formal grammar: `grammar.ebnf`.

## Principles
Python-like, indentation (spaces; tab = error), static typing, immutable `let` by default, explicit mutability via `mut`.

## Types
`Bool`, `Int` (i64), `Float` (f64), `String`, `List[T]` (homogeneous). No return annotation = `Unit`. Not yet available: structs/enums, `Option`/`Result`, pattern matching, async, imports/modules (V02 next step; see ADR-0005). Float literals must have a digit after `.` (`1.5`, not `1.`); there is no exponent notation in the MVP.

## Lists and iteration (V02)
- Literal: `[1, 2, 3]`; all elements must have the same type. An empty list must have a typed context (`let xs: List[Int] = []`), otherwise it is a compile error.
- Indexing: `xs[i]`, `i` must be `Int`; out of bounds (including negative) = runtime error "index out of bounds". There is no Python-style negative indexing.
- `len(xs)` = number of elements; `len(s:String)` = number of Unicode scalars (`chars().count()`, not bytes/graphemes). `len` is reserved like `print`.
- Lists are immutable (there is no element mutation syntax at this stage).
- `for x in xs:` iterates a `List[T]`; `x` is immutable and scoped per iteration. Iterating another type = compile error.
- Limit: list literal ≤ 100,000 elements.

## Resource limits
Source ≤ 1,048,576 bytes (before lexing), tokens ≤ 200,000, lines ≤ 65,536 bytes; plus the existing limits: parser expression depth ≤ 100, call depth ≤ 512, execution steps ≤ 10,000,000. All violations are deterministic errors with a location, not crashes.

## Non-finite floats
The result of a float operation that is NaN or infinite (including `1.0 / 0.0`) is a runtime error. No NaN/infinity value can be stored or compared.

## Functions
```
fn greet(name: String) -> String:
    return "Hello, " + name

fn main():
    let user: String = "Developer"
    print(greet(user))
```
Parameters must be annotated. Functions without `-> T` have type `Unit`. Identifiers start with a letter/`_`.

## Variables & scoping
- `let name [: Type] = expr` — immutable; the annotation, if present, must match the type of expr exactly (strict, with no implicit Int→Float conversion).
- `mut name [: Type] = expr` — may be assigned: `name = expr` (the type must be the same).
- Scope: a block (`if`/`while`/branch) creates a child scope; a `let` in a child block shadows the outer one. Use before declaration / outside scope = `unknown identifier` error.
- Binding a `Unit` value is prohibited.

## Control flow
`if cond:` / `elif cond:` / `else:` (cond must be `Bool`), `while cond:`, `return [expr]`. The suite must be an indented block on the next line (there is no one-line suite in the MVP). A typed function must guarantee a return: the last statement is `return`, or a complete `if`/`elif`/`else` in which every branch ends in a return. Unreachable code after `return` is not checked (a documented MVP limitation).

## Expressions & precedence (low→high)
`or` < `and` < `not` < `== != < <= > >=` < `+ -` < `* / %` < unary `-` < primary (literal, variable, call, `(expr)`).
Operator semantics:
- `+`: Int+Int, Float+Float, String+String (concat). `- * /`: numeric, same type. `%`: Int only. Int division/remainder by 0 → runtime error; detected Int overflow (checked) → runtime error, not wraparound.
- Comparison: Int/Float/String, same type. `==`/`!=`: same non-Unit type.
- `and`/`or` short-circuit, `Bool` operands. `not` has a `Bool` operand.
- Mixing Int/Float = type error (strict MVP).

## Builtins
`print(expr)` — 1 non-Unit argument, writes to stdout + newline. Format: Int in decimal, Float in Rust `{}` format, Bool `true/false`, String as-is, List as `[a, b, c]`. `print` is a reserved name.
`len(expr)` — 1 argument, either `List[T]` (number of elements) or `String` (number of Unicode scalars), producing `Int`. `len` is a reserved name.

## Comments
`#` to the end of the line.

## Option, Result, struct, enum, match (V02)
- `Option[T]`: constructors `Some(v)` / `None` (bare or `None()`). `None` without a typed context = inference error. `Result[T,E]`: `Ok(v)`/`Err(e)`; the type of the other side must come from context (annotation/return/parameter).
- Values are obtained only via `match`. Pattern: `Variant`, `Variant(binding)`, a bare nullary variant, or `_` (wildcard). `match` must be exhaustive (all variants or `_`); if incomplete = compile error naming the missing variant. Payload bindings are immutable.
- `struct Name:` with typed fields; positional construction `Name(v1, v2)` in declaration order; access via `expr.field`. Fields are immutable (there is no field mutation syntax at this stage).
- `enum Name:` variants with at most one payload type (`V(T)`) or no payload. Variant names must be unique across enums and must not use reserved names (`Some/None/Ok/Err`).

## Local modules
`import nama` loads `nama.qd` from the main program folder (safe path: the name is an identifier, canonicalisation must stay inside the project folder). Circular import = error; namespaces are merged flat at this stage (colliding function/type names = duplicate error from the checker). There are no imports from the internet.

## System permissions & stdlib (V03/V04)
See `docs/language/stdlib.md` and ADR-0006/0007. In summary: `fs_read/fs_write/time_now/random_int` default deny; grants come only from `quand.manifest` (`read:`, `write:`, `time`, `random`) and the effective permissions are printed before running. `random_int` is NOT a CSPRNG.

## Post-quantum cryptography
`pq_kem_keygen/encap/decap`: ML-KEM-768 via the RustCrypto library `ml-kem` (ADR-0008, including its residual risks). This is a single-algorithm API, not an overall security claim.

## Diagnostics
Deterministic format `path:line:column: error[E0xx]: message` followed by a source-line snippet + caret (for errors in the main file). Codes: E001 resource, E002 unknown name, E003 type, E004 syntax, E005 index, E006 permission, E007 assert, E008 immutable, E009 return, E010 match, E011 numeric (`quand explain E0xx` for an explanation). Exit code 1 for compile/runtime errors, 2 for CLI usage errors.

## Security limits (DoS)
Parser expression nesting depth ≤100; interpreter call depth ≤512; total execution steps ≤10,000,000. A violation = error, not a host crash.

## CLI
- `quand version` — toolchain version.
- `quand check file.qd` — lex+parse+typecheck, without execution. Success: `file: ok`.
- `quand run file.qd` — check, load the permission manifest, then execute `main()` (must exist, no parameters, no return type).
- `quand test file.qd` — run all parameterless `test_*` functions (or `main` if there are none); passed/failed summary; exit 1 if any fail.
- `quand fmt [--check] file.qd` — canonical formatting (rewrite, or only check with `--check`).
- `quand new <nama>` — create an example project.
- `quand explain <E0xx>` — explanation of a diagnostic code.
- `quand install <folder>` / `quand verify <folder>` — local package + SHA-256 lockfile (V07; see `docs/decisions/ADR-0008-pqc-ml-kem.md` for crypto and the package section in `IMPLEMENTATION_STATUS.md`).

There is not yet a `quand build` — the native backend is follow-up V09 work (ADR-0009). Claiming Quand is "compiled/native" at this stage is prohibited.
