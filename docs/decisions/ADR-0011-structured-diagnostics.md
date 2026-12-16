# ADR-0011 — Structured Diagnostic Codes

- Status: **Accepted (staged partial implementation)** (V2 Phase 03, 2026-12-15)
- Context: TD-02 — E00x codes derived from message substrings (`diag.rs code_for`).

## Problem

Diagnostic codes (the API used by `quand explain` and potentially future tooling) change whenever message wording changes. ±140 checker/interp call-site funnels depend on the text.

## Options considered

1. Total migration of every call-site to explicit codes at once — correct
   architecturally, but large and risks silent regressions at 140 points.
2. **Staged (chosen)**: add the `code`+`help` fields and `Diag::coded`;
   migrate stable boundaries (lexer, parser, main/entry/resolver,
   unknown categories in checker/interp); keep `code_for` as a
   documented fallback for funnels not yet migrated.
3. A centralized error enum replacing message strings — ideal in the long term,
   but rewriting error signatures across every module: rejected for this phase.

## Decision

Option 2. `Diag::new` = legacy fallback (clear doc comment); the codes
produced for the same message do not change in this migration (tested).
Optional `help` is rendered by the CLI as `= help: ...`.

## Consequences

- Positive: migrated sites immune to wording renames; infrastructure ready for the next funnel migration
  per category with guard tests.
- Negative: two paths coexist for now; TD-02 not yet fully closed.
- Further migration: checker E003/E008/E009/E010, interp E005/E006/E007/E011 —
  mechanical per category, each with code unit tests.

## Rejected alternatives

- Deleting `code_for` now: breaks ±140 sites.
- Adding new substring mappings: extends the debt.
