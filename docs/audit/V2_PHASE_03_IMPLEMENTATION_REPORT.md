# QUAND V2 — Phase 03 Implementation Report

Date: 2026-12-15 · Baseline: `ecc9386` + Phase 02 working tree (52 tests).

## Code changes

### Structured diagnostics (Step 04, core of the phase)

- `crates/quand/src/diag.rs` rewritten: `Diag` is now
  `{file, span, msg, code: &'static str, help: Option<&'static str>}`;
  `Diag::coded(...)` + `.with_help(...)`; `Diag::new` = a documented legacy
  fallback (`code_for` retained, adding mappings forbidden);
  `Display` uses the explicit `code`. +4 unit tests (format, explicit code
  wins over wording, help stored, pinned fallback).
- Sites migrated to `coded` (generated codes **unchanged**):
  - `lexer.rs`: the `err` helper → E004; line/token-limit sites → E001 (`err_code`).
  - `parser.rs`: `err` → E004; match-no-arms → E004; depth → E001 + help.
  - `main.rs`: entry/resolver (`E001` limits, `E000` module/circular/escape);
    `print_diag` renders `= help:` after the snippet.
  - `checker.rs`/`interp.rs`: new `diag_code` helper; unknown
    type/identifier/function/variant/field sites → explicit E002.
  - The remaining `diag()` funnel (substring fallback) is recorded in TD-02/ADR-0011.

### Tests (Steps 02/03/05/06/07)

- `lexer.rs` +7 unit: empty EOF, line/col span, unterminated E004, tab E004,
  invalid escape E004, long line E001, unicode in strings.
- `parser.rs` +5 unit: precedence `*` > `+` (AST shape), params+return,
  recorded import, missing-colon E004, nesting 500 → E001 without a crash.
- `checker.rs` +6 unit: valid, mismatch E003, unknown ident E002,
  unknown fn E002, immutable E008, legal shadowing.
- `ir.rs` +5 unit: duplicate function/block rejected, const type mismatch,
  undefined local, function without a block.
- `tests/cli.rs` +1 integration: differential interpreter vs IR-interpreter
  on a loop+branch+return program (`25/0/0` identical exactly on both backends).
- Total: 34 unit + 46 integration = **80 tests** (up from 52).

### Documentation

Architecture audit, `COMPILER_PIPELINE_V2.md`, `DIAGNOSTIC_SYSTEM.md`,
`SEMANTIC_ANALYSIS.md`, ADR-0011, this completion report, updates to the
feature matrix/technical debt/progress.

## Deliberately NOT changed

Lexer/parser/checker/IR/lowering/interpreter/native semantics; the `.qd`/legacy `.quand`
extensions; the `.qbuild` format; the Int/Bool native bound; resource
limits; the local `SECURITY.md` (pre-session, untouched). No new dependencies
(property-based testing evaluated: rejected for this phase — existing fuzz-smoke +
malformed unit tests cover the need without dependency cost, see the audit).

## Process note

One initial test failed due to the author's mistaken AST-shape assumption (`print(...)` is a
Call, not a BinOp) — fixed in the test, not in production code. One
clippy lint (`question_mark` in build.rs) from Phase 02 has been clean since that phase.
