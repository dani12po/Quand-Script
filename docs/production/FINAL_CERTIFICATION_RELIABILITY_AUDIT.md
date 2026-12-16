# Final Certification Reliability Audit

Date: 2026-12-16 · Audited commit: `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
(`HEAD` = `origin/main` = live ls-remote, branch `main`)
Decision: **CERTIFICATION_RELIABILITY_PARTIAL** + **READY_FOR_OWNER_REVIEW**
Readiness: **Level 2 — Locally Verified** (unchanged). No commit/push/dispatch performed.

## Repository identity

- Remote `https://github.com/dani12po/Quand-Script.git`; baseline verified at preflight.
- Working tree: 6 modified tracked files (5 from prior tasks + this task's workflow
  edit), 0 staged, untracked owner/audit docs intact (all 4 prior audit reports present).
- RC v6 SHA-256: `EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC` ✓ unchanged.

## Transient failure investigation

Historical failures (names never captured):

1. Prior session: one sequential full-suite run failed 1 test (86 passed / 1 failed);
   only the `test result` line was retained — **test name not recorded anywhere**.
2. Prior session: parallel manual full certify Job A failed its `test` stage
   (exit 101); its report `log_excerpt` keeps only the first 4 000 chars, which end
   mid-integration-run — the failing test and its panic output are **not in the
   stored evidence** (verified by searching `D:\quand-smokeA\certification-report.json`;
   no `FAILED`/`failures:` content beyond the truncation point).

Root-cause status: **UNRESOLVED (historical)**. No cause is invented. Disk pressure
(C: ≈1.9 GB free throughout) remains a suspect for temp-heavy tests but is unproven
for either incident; no shared-path, leftover-lock, or child-process evidence ties
to either failure.

Fresh reproduction this session (logs saved at `D:\quand-parallel-log.txt`,
`D:\quand-serial-log.txt`):

| Run | Command | Result | Exit |
|---|---|---|---|
| Parallel full | `cargo test --workspace --no-fail-fast` | 55 unit + 87 integration PASS | 0 |
| Serial full | `cargo test --workspace --no-fail-fast -- --test-threads=1` | 55 + 87 PASS | 0 |
| Targeted certify | `cargo test --test cli certify` | 13 PASS | 0 |

Disk free before/after parallel run: C: 1.92 → 1.93 GB, D: 59.53 → 59.53 GB
(no space exhaustion during runs; test temp cleanup is effective).
No test was disabled and no worker count was tuned to obtain PASS.
Recommendation: keep full-suite logs (`--no-fail-fast` + saved output) in future
sessions so any recurrence is nameable; treat C: hygiene as host maintenance.

## TEMP artifact inventory recheck

Re-grepped `scripts/` for `$env:TEMP`, `mktemp`, `/tmp`, and legacy fixed names:

- `certify.ps1`: `$env:TEMP` used only as the validated root for the GUID run
  workspace; smoke pkg/home are workspace subpaths. No fixed names remain.
- `certify.sh`: `mktemp -d` workspace + `mktemp` stages file. No fixed names.
- `package-sdk.ps1`: GUID template stage under TEMP. No fixed names.
- `package-sdk.sh`: `mktemp -d` stage. No fixed names.
- `verify-evidence.ps1`: creates no temporary artifacts.
- `tests/cli.rs`: per-test `temp_dir()/quand-<name>-<pid>` bases (distinct names;
  pid separates processes); certification tests cleaned exact bases. No gap found;
  no regression added (per instructions, tests only for proven gaps).

Foreign-file safety, marker-guarded cleanup, and ignored-leftover behavior were
proven in the prior task and are covered by the 13 certify tests re-run above.

## Concurrency regression (carried evidence, re-run this session)

Targeted certify suite (13 tests, exit 0) includes: same-OutDir lock fail-fast
process pair, different-OutDir concurrent success, success-vs-failure,
failure-vs-failure, interruption-after-quarantine + retry, workspace
cleanup/foreign-preservation, leftover-workspace-ignored, detached identity,
invalid-Git fail-closed, partial-tmp, stage parity. No lock/publication code was
changed in this task.

## Native Bash availability

Checked: `bash` not on PATH; Git Bash absent; WSL present with **0 distros**
(`wsl -l -q` empty; `wsl sh` reports no installed distributions; nothing
installed); `docker`/`podman` absent. Bash runtime remains **NOT TESTED** —
no `bash -n`, no sh concurrency/interruption runs were possible on this host.

## CI workflow readiness (`.github/workflows/cross-platform-certification.yml`)

Verified good: all actions SHA-pinned (`checkout@11bd719…`, `rust-toolchain@e3de266…`,
`upload-artifact@ea165f8…`); `permissions: contents: read` (least privilege, no
id-token → provenance correctly stays BLOCKED); matrix windows/ubuntu/macos with
`fail-fast: false`; per-ref concurrency `cancel-in-progress: false`; explicit
native shells (`pwsh`/`bash`); pinned audit tools (0.23.0 / 0.22.3);
artifact upload with `if-no-files-found: error`.

Concrete gap found and fixed (only workflow change this task, +16 lines):
verification steps previously checked only that output files *exist* — they could
not bind a report to the run that produced it. Both verify steps now also parse
`certification-report.json` and assert `schema_version == 1`, non-empty `run_id`,
`overall_status == PASS`, `source_commit == GITHUB_SHA`, and
`github_run_id == GITHUB_RUN_ID` (fail-closed `exit 1` otherwise). YAML re-validated
locally with PyYAML (`jobs.certify`, 18 steps). `actionlint` is not available on
this host; the workflow has still **never executed** (billing lock), so this edit
is configured-and-parsed, not proven.

Evidence levels (kept distinct):

| Level | Status |
|---|---|
| Local PASS (Windows PS 5.1) | Proven (this report) |
| CI workflow configured | Yes (incl. new identity binding) |
| CI workflow executed | **No** — billing lock; last observed runs never started |
| Cryptographic provenance verified | **No** — cosign unavailable, no id-token permission |

## Durability limitations

Unchanged from prior audit: same-directory atomic rename and parse-before-publish
are implemented; **no fsync / directory-fsync** in either harness; power-loss
durability **NOT TESTED** and not claimed. Crash-recovery semantics (kill →
no canonical report, lock release, retry) are proven for process death, which is
a different claim from power loss.

## Full local gates (this session, Windows host)

| Gate | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | PASS |
| `cargo test --workspace --no-fail-fast` (parallel) | 0 | 55 + 87 PASS |
| `cargo test --workspace --no-fail-fast -- --test-threads=1` (serial) | 0 | 55 + 87 PASS |
| `cargo test --test cli certify` | 0 | 13 PASS |
| `cargo build --workspace --release` | 0 | PASS |
| `cargo audit` (0.23.0) | 0 | PASS |
| `cargo deny check` (0.22.3) | 0 | PASS |
| PowerShell parser (`scripts/*.ps1`) | — | all OK |
| Bash syntax/runtime | — | **NOT TESTED** (no runtime on host) |
| YAML parse (workflow) | 0 | OK (PyYAML; actionlint unavailable) |
| `git diff --check` | 0 | PASS |

## Remaining risks & external blockers

1. Historical transient root cause unresolved (name/evidence not retained);
   fresh serial + parallel runs pass, but recurrence cannot be excluded.
2. `certify.sh` runtime unproven (lock fallback, trap cleanup, publish) until a
   native Linux/macOS run — now the *only* significant harness unknown.
3. Workflow identity-binding edit is parsed locally but unexecuted (billing lock).
4. Power-loss durability unproven (no fsync).
5. Host disk C: ≈1.9 GB free — operational fragility for temp-heavy suites.
6. Production trust roots empty; no signing service/endpoint; cosign unavailable.

## Recommendation

Owner review of the accumulated working-tree scope (5 script/test files from the
prior three tasks + this task's 16-line workflow hardening). Suggested order:
(1) commit locally on approval; (2) free host disk C:; (3) resolve billing lock and
dispatch the cross-platform workflow — its Linux/macOS legs are the first real
`certify.sh` execution and will also exercise the new identity binding;
(4) only then consider Level 3. Readiness remains **Level 2** until (3) succeeds.
