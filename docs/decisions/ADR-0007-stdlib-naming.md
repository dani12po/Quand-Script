# ADR-0007 — Stdlib Naming & Builtin Surface (V04)

## Decision
- Builtin functions use `snake_case`; module-specific names use a function prefix, not module syntax, at this stage: `fs_read`, `fs_write`, `time_now`, `random_int`, `list_contains`, `pq_kem_*`.
- Builtin names are **reserved** (user programs may not redefine them): print, len, to_int, to_float, to_string, contains, starts_with, ends_with, upper, lower, split_once, abs, min, max, assert, list_contains, fs_read, fs_write, time_now, random_int, pq_kem_keygen, pq_kem_encap, pq_kem_decap, plus the Some/None/Ok/Err constructors.
- One standard way per thing: a failed conversion always yields `Result[_, String]`; Unicode text comparison uses Rust `char`/`str` (scalar) semantics, documented per function in `docs/language/stdlib.md`.
- Adding a new builtin = a new ADR (the language surface = the public API).

## Consequences
Existing programs using these names as their own functions are now rejected by the compiler (deliberate; no repo example is affected, all existing tests green).
