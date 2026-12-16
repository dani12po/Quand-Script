# QUAND V2 — Phase 02 Completion Report

Date: 2026-12-15 · Status: **COMPLETE** (all acceptance criteria met; stopping at the gate before Phase 03)

## 1. Executive summary

`.qd` is now the official canonical Quand Script extension. Policy is centralized in one
new module, `crates/quand/src/ext.rs`; the CLI (check/run/test/fmt/build), the interpreter's import
resolver, the build dependency scanner, `quand new`, the formatter, the test
runner, and the package manager (with no format change) all go through the same
module. `.quand` remains fully supported with a deprecation warning to
stderr. Both extensions present for the same module = a deterministic ambiguity error.
The official examples and benchmarks were renamed to `.qd`; the 41 old tests stay green, for a total
of 52 tests now.

## 2. Baseline

- Commit: `ecc9386a1a335514092c57aa44250844eb7486ed` (= origin/main; the local branch was
  renamed `master` → `main` to match upstream).
- Pre-migration baseline (Phase 01, previous session): fmt/clippy/test/build/
  release/examples PASS; `cargo audit`/`deny` BLOCKED (still BLOCKED).

## 3. Files changed

| File | Change |
|---|---|
| `crates/quand/src/ext.rs` | NEW — centralized extension policy + 4 unit tests |
| `crates/quand/src/main.rs` | `mod ext`; `.qd` usage; import resolver via `ext::resolve_module` + legacy warn; `compile()` entry validation; `fmt` validation; `cmd_new` → `main.qd` |
| `crates/quand/src/build.rs` | Dep resolver via `ext::resolve_module`; build-entry validation; legacy warn per module |
| `tests/cli.rs` | Extension-aware `{MAIN}` helper; generator assertion `main.qd`; +6 `.qd` integration tests |
| `examples/*.qd` (7), `bench/*.qd` (2) | Renamed from `.quand` (staged `R`, identical contents) |
| `.github/workflows/ci.yml` | `.qd` examples |
| `README.md` | Canonical `.qd` extension + legacy note |
| `docs/language/specification.md`, `stdlib.md`, `docs/architecture/overview.md`, `docs/BENCHMARKS.md`, `docs/performance/*.md` | `.quand` → `.qd` references |

## 4. Files added

- `docs/audit/V2_EXTENSION_MIGRATION_INVENTORY.md`
- `docs/language/EXTENSION_POLICY.md`
- `docs/migrations/QUAND_TO_QD.md`
- `docs/decisions/ADR-0010-source-extension-qd.md`
- `docs/audit/V2_PHASE_02_COMPLETION_REPORT.md` (this file)
- (from Phase 01, still untracked: 5 `V2_*_AUDIT/FEATURE/DEBT` documents + `QUAND_V2_PROGRESS.md`)

## 5. Files removed

No content deletions. The 9 `.quand` → `.qd` renames are recorded as renames
in git (not delete+add). The local `SECURITY.md` was deleted unstaged **before**
this session — not touched at all.

## 6. Hardcoded `.quand` before/after

| Area | Before | After | Notes |
|---|---:|---:|---|
| Non-test Rust | 17 | 8 | Remainder = metadata/internal deliberately retained |
| `tests/cli.rs` | 30 | 39 | Legacy fixtures retained + new tests |
| **Total Rust** | **47** | **47** | Same total, completely changed composition: resolver/generator/help = 0 hardcoding |
| Docs/CI/README (outside audit) | 36 | ±7 | Remainder is historical only (ADR-0001/0004, next-gen-arch) |

## 7. `.quand` references deliberately retained

`.quand-cache/` (build cache), `.quand/packages/` (local packages), the temp prefix
`.quand-tmp-` (interp), legacy fixtures in tests, and historical notes
(old ADRs + pre-V2 audit). See inventory §3.

## 8. `.qd` implementation

- `ext::classify` (exact via `Path::extension`, anti-substring), `validate_entry`
  (`.qd`/`.quand`/`.qbuild` accepted; error text mentions `.qd`/`.quand`),
  `resolve_module` (priority + fallback + ambiguity), `warn_legacy` (stderr).
- The existing traversal containment check (canonicalize + `starts_with(dir)`) is intact in
  both resolvers.
- Cache: the build key includes the extended relative path → renames are automatically
  detected; no bump to the cache/lockfile/qbuild format.
- Native backend: unchanged (Int/Bool subset, explicit rejections remain).

## 9. Compatibility test results

New (all PASS): `qd_run_check_and_mixed_imports` (`.qd` entry + `.qd` import
+ `.quand` import in one program, run & check),
`qd_legacy_import_fallback_and_legacy_fmt`, `legacy_quand_entry_warns_on_stderr_only`
(clean stdout), `ambiguous_module_extension_is_deterministic_error`,
`unsupported_extension_is_clear_error`, `qd_fmt_test_runner_and_build`,
`qd_build_cache_invalidates_on_source_change`, the generator test now requires
`main.qd`. Unit: classify/validate/resolve/ambiguity (4 tests).

## 10. Build and regression results

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS (0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS (0) — 1 initial-wiring `question_mark` lint fixed |
| `cargo test --workspace` | PASS — 7 unit + 45 integration = 52, 0 failed (41 old tests with no regression) |
| `cargo build --workspace` | PASS (0) |
| `cargo build --workspace --release` | PASS (0) |
| 6 official `.qd` examples | PASS (hello/fib/loop/list/core/withmod; util = module) |
| `quand check examples/hello.qd`, `--help` | PASS (usage shows `.qd`) |
| `cargo audit` / `cargo deny` | BLOCKED (unavailable; not claimed) |

## 11. Known limitations

- The legacy warning appears once per file per process (entry + each legacy module
  loaded for the first time); there is no `--quiet` flag to turn it off yet.
- Historical documents (ADR-0001/0004, old audit) deliberately still mention `.quand`.
- CLI version 0.2.0 vs Cargo 0.1.0 unchanged in this phase (TD-04).
- Native remains an Int/Bool subset for both `.qd` and `.quand`.

## 12. Remaining technical debt

TD-02 (substring diagnostics), TD-03 (checker split), TD-04 (versions), TD-05
(thin unit tests), TD-06/07/08 (panic/unsafe/C-invocation audit), TD-09 (CI),
TD-10 (`cargo audit` BLOCKED), TD-12 (local `SECURITY.md`). Details:
`V2_TECHNICAL_DEBT.md`.

## 13. Recommended next phase

Phase 03 — Compiler V2 (starting from TD-02 structured diagnostics), per the
gate; awaiting the owner's instructions.

## 14. Final git status

No commit/push in this session (Phase 02 instructions). Working tree:
21 tracked files changed (9 staged renames in `examples/bench`, the rest unstaged modifications
), new untracked files (the `ext.rs` code + V2 documents), and
` D SECURITY.md` from before the session, untouched.
