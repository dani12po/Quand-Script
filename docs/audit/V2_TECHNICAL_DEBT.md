# QUAND V2 — Technical Debt (Phase 01)

Date: 2026-12-15 · TD-* IDs; priority follows the V2 phase gates.

| ID | Debt | Evidence | Phase |
|---|---|---|---|
| TD-01 | `.quand` extension hardcoded at 47 points; no centralized policy, no ambiguity/deprecation handling | `build.rs:66`, `main.rs:103,283`, help, `tests/cli.rs`, `ci.yml` (0 `.qd` files) | 02 |
| TD-02 | E00x diagnostic codes: structured infrastructure completed in Phase 03 (`Diag::coded`+help; lexer/parser/main/unknown migrated); checker/interp funnel E003/E005-E011 still uses the `code_for` substring fallback (pinned by tests, no new mappings allowed) | `diag.rs`, ADR-0011 | 04 (migration per category) |
| TD-03 | `checker.rs` (976 lines) unifies name resolution + type checking; splitting risks regressions | `checker.rs`, largest file | 03 (carefully) |
| TD-04 | Three inconsistent version sources (Cargo 0.1.0 / CLI 0.2.0 / compiler `quandc-phase2-1`) | `Cargo.toml`, `main.rs:20`, `build.rs:117` | 06/10 |
| TD-05 | Unit tests improved in Phase 03 (34 unit: lexer 7, parser 5, checker 6, ir 7, diag 4, ext 4, pq 1); interp/fmt/pkg/lower/cranelift still have no direct unit tests | `#[test]` count per file | 10 |
| TD-06 | 118 panic!/unwrap/expect points (43 in the parser) not yet audited per-point for malicious-input paths | grep | 03/08 |
| TD-07 | One `unsafe` JIT transmute — needs a documented guard/verifier proof | `cranelift_backend.rs:612` | 05/08 |
| TD-08 | Native build invokes an external C compiler — quoting/injection not yet audited | `build.rs:286` | 08 |
| TD-09 | CI: Ubuntu only, no release build/native test/matrix/audit/SHA-pin | `.github/workflows/ci.yml` | 10 |
| TD-10 | `cargo audit`/`deny` have never been green on this machine (repeated BLOCKED) | V2_REPOSITORY_AUDIT §3 | 08 |
| TD-11 | Some historical documents are stale (claims of "no native / zero-deps" in old sections of the status doc) | pre-V2 audit §5 | 10 |
| TD-12 | Local `SECURITY.md` deleted unstaged (pre-session) — remote intact; owner decision pending | `git status` §1 of the repo audit | Owner |
| TD-13 | Benchmarks exist but have not been re-run for V2 with the median/variance methodology re-recorded | `docs/performance/` | 05 |
| TD-14 | `random_int` is not a CSPRNG, yet remains exposed as a builtin with no runtime warning | `interp.rs` | 06/08 |
| TD-15 | Single-package structure (not a workspace) — deliberately retained; split into crates only if there is a real need | root `Cargo.toml` | Deliberate decision |

## Debt DELIBERATELY not addressed now

- Ownership/borrowing, GC, async, LSP, WASM, web framework: Planned/Unsupported
  — not debt, but features not yet built (Feature Matrix).
- A separate Typed HIR: build only if there is a real diagnostic/inference need,
  not merely to follow the target diagram.
