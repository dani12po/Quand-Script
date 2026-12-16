# Diagnostic System

## Structure

`diag::Diag { file, span: Span{line,col}, msg, code: &'static str, help: Option<&'static str> }`

- `Diag::coded(file, span, code, msg)` — structured constructor (preferred).
- `Diag::new(file, span, msg)` — legacy fallback: the code is derived by
  `code_for(msg)` via substring matching. Retained only for
  not-yet-migrated funnel call-sites (the checker/interp/irinterp `diag()`
  helper); do not add new mappings in `code_for`.
- `.with_help("...")` — a one-line hint; rendered by the CLI after the snippet:

```text
main.qd:12:5: error[E001]: expression nesting too deep (...)
  |     print((((...))))
  |     ^...
  = help: simplify deeply nested expressions
```

`Display` format: `{file}:{line}:{col}: error[{code}]: {msg}` — stable and
tested (`diag.rs` unit tests). Codes can be explained via `quand explain <E0xx>`.

## Codes (stable)

| Code | Meaning |
|---|---|
| E000 | Generic / modules & I/O (load, ambiguity, circular, escape) |
| E001 | Resource limit (size, tokens, depth, steps, call depth) |
| E002 | Unknown name (identifier, function, type, variant, field) |
| E003 | Type mismatch |
| E004 | Syntax / malformed input / manifest |
| E005 | List index out of bounds (runtime) |
| E006 | Capability permission denied |
| E007 | Assertion failed |
| E008 | Assignment to immutable variable |
| E009 | Missing return |
| E010 | Non-exhaustive match / duplicate arm |
| E011 | Runtime numeric (div-zero, overflow, non-finite) |

## Phase 03 migration status

Explicitly migrated: lexer (all), parser (all), main resolver/entry,
checker+interp for the unknown categories (E002). The substring fallback still
serves the remaining checker/interp/irinterp funnels — TD-02 is **partially
resolved**; full migration is scheduled gradually per category without changing
the codes produced for the same message.

## Honest limitations

- A span is only a starting point (line+col), not a start..end range; the caret points at
  a single position. Multi-character highlighting awaits an extended Span (new TD).
- Severity: every `Diag` is an error; there is no warning/note level in the
  structure (legacy extension warnings are a separate `eprintln!` in `ext.rs`).
- Secondary labels are not supported.
