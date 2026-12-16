# Stale Certification Report — Security Audit & Remediation

Date: 2026-12-16 · Baseline: `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
Decision: **REMEDIATION_PARTIAL** + **READY_FOR_OWNER_REVIEW**
(PowerShell remediation complete and proven; POSIX `certify.sh` mirrored but its
execution remains **NOT TESTED** — no bash/sh exists on this host.)
Readiness level unchanged: **Level 2 — Locally Verified**. No commit/push performed.

## Root cause

`scripts/certify.ps1` created `OutDir`, ran stages, generated `run_id` only at report
build time, and wrote `certification-report.json` with a direct `Set-Content` at the very
end. Therefore:

- Any failure before the write (e.g. identity throw in a non-Git context) left a
  **previous run's canonical report untouched** in a reused `OutDir`, indistinguishable
  by filename from a fresh result.
- A kill mid-write could leave a **torn** canonical report.
- Consumers (CI existence check + artifact upload, evidence bundles, humans) key on the
  fixed canonical name, so stale/torn content at that name is taken as "the" result
  unless the consumer pins commit/run expectations.

`scripts/certify.sh` had the identical stale flaw, plus two extra parity defects:
fabricated `unknown` source commit/branch fallbacks and a direct `>` truncate-write.

## Threat model (short)

| Scenario | Impact | Mitigation (this change) |
|---|---|---|
| Operator/CI reuses `OutDir`; new run fails early (non-Git, crash) | Stale PASS report mistaken for current run → false certification evidence | Quarantine canonical report at run start (rename, never delete); failed run leaves **no** canonical report |
| Process killed during report write | Torn JSON accepted downstream / confusing failures | Run-unique temp file + same-directory atomic rename; JSON moves last (commit point) |
| Two runs share one `OutDir` | Interleaved/torn writes, cross-run confusion | Unique temp names; atomic rename = last publisher wins, never torn; quarantine race degrades to warning + atomic replace still applies |
| Attacker/error plants foreign `certification-report.json` in `OutDir` | Forged PASS evidence | File is renamed to `.stale-*` (content preserved, clearly labeled) before stages; verifier identity pinning (`-ExpectedLocalRunId`/`-ExpectedRunId`/`-ExpectedCommit`) rejects mismatches |
| Consumer verifies bundle without any run pinning | Integrity proven, freshness not | Documented assurance levels in verifier synopsis; pinning parameters provided (`-ExpectedLocalRunId` added) |

## Design decision

Chosen: **B (unique temp + atomic publish) + C (ownership-limited cleanup)**.
Rejected: A (run-specific subdirectories) — breaks the fixed canonical name relied on by
`.github/workflows/cross-platform-certification.yml`, the evidence verifier, and tests;
D (separate failure metadata) — a BLOCKED/FAIL report under the canonical name already
exists and is the right channel; the flaw was *stale* content, not missing failure files.

Properties implemented:

- `run_id` is generated **before** stages run.
- At start, existing canonical `certification-report.json`/`.md` in `OutDir` are
  **renamed** (never deleted, content preserved) to
  `certification-report.stale-<old_run_id|unknown>-<new_run_id>.json/.md`.
  Only the two harness-reserved canonical names are touched; `OutDir` is never wiped.
  If quarantine fails (e.g. locked by another process), a warning is printed and the
  atomic publish still replaces the canonical name at the end.
- Publish writes `certification-report.{md,json}.tmp-<run_id>` in the same directory,
  then renames MD first and JSON last (commit point). Pass publishes only after all
  required stages completed (unchanged overall logic).
- FAIL/BLOCKED still publish a fresh canonical report and exit nonzero; identity
  failure throws before publish, leaving no canonical report (fail-closed, no fabricated
  commit). Detached HEAD still reports `DETACHED`.
- `certify.ps1` prints `run_id: <id>` so consumers can pin the verifier.
- `verify-evidence.ps1`: new `-ExpectedLocalRunId` parameter (pins the local `run_id`;
  previously only GitHub run pinning existed) + synopsis documenting that without
  pinning, assurance is integrity-only. Digest verification is **not** attestation.
- `certify.sh` mirrored: early `RUN_ID`, same quarantine `mv`s, fail-closed commit
  identity, `DETACHED` branch, temp-write + `mv -f` publish with JSON last.

## Source changes (working tree, uncommitted)

- `scripts/certify.ps1` — early `run_id`, stale quarantine block, atomic publish, `run_id` printout.
- `scripts/certify.sh` — parity mirror + fail-closed identity (see above). **Execution NOT TESTED on this host** (no bash/sh available; changes are minimal POSIX `mv`/`printf` and were source-reviewed).
- `scripts/verify-evidence.ps1` — `-ExpectedLocalRunId` + assurance documentation.
- `tests/cli.rs` — 5 new stale-report regression tests + parity markers (`.stale-`, `.tmp-`) in `certify_harness_stage_parity`.

No other source files changed. Owner files, RC artifacts, and prior audit reports untouched.

## Regression results

New/updated Rust tests (`cargo test --test cli certify`, exit 0, 7 passed):

1. `certify_reused_outdir_quarantines_stale_and_publishes_fresh_run` — planted stale PASS (run `11111111-…`): fresh canonical has new run_id ≠ old, overall PASS, exactly one `.stale-` file preserving old content.
2. `certify_invalid_git_reused_outdir_leaves_no_canonical_report` — non-Git fixture: exit nonzero, canonical absent, stale quarantined-preserved.
3. `certify_detached_head_reused_outdir_publishes_detached_identity` — detached worktree (working-tree script copied in): `DETACHED` identity, fresh run_id, stale preserved.
4. `certify_partial_tmp_report_is_ignored_not_published` — planted torn `.tmp-` file ignored and untouched; canonical complete.
5. `certify_concurrent_runs_same_outdir_never_torn_report` — two parallel quick runs, both succeed; canonical ends `}`, fresh run_id; no unexpected filenames.
6. `certify_quick_produces_valid_report_schema` (pre-existing) — PASS.
7. `certify_harness_stage_parity` (extended) — PASS.

Manual matrix re-run (exit codes observed):

- **A branch reused**: quarantine log line, PASS exit 0, `branch=main`, exact HEAD, fresh run_id.
- **B detached reused** (isolated worktree `D:\Quand-AuditB-c5b0e8f`): PASS exit 0, `branch=DETACHED`, exact SHA, stale preserved; fixture script restored afterwards.
- **C invalid Git reused**: exit 1, explicit fail-closed error, canonical absent, stale preserved.
- **BLOCKED-containing run**: with `cargo-audit`/`cargo-deny` hidden via a stub `PATH`
  (proxies only), both stages recorded BLOCKED, a fresh report (new run_id) was published,
  exit 1, stale quarantined. Caveat: the distorted stub `PATH` also produced collateral
  FAILs (test/reproducible stages), so a *pure* BLOCKED-overall report was not isolated;
  the overall-status computation itself is unchanged and BLOCKED-stage publication is proven.

Evidence verifier (bundles from prior audit, re-run):

- `-ExpectedLocalRunId <correct>` → PASS exit 0.
- `-ExpectedLocalRunId <stale/wrong>` → exit 1.
- Prior matrix still holds: clean+full+DETACHED PASS; dirty+`-RequireCleanTree`, quick+`-RequireFull`, wrong commit/branch, stale+`-ExpectedRunId` all exit 1.

Bash execution of `certify.sh`: **NOT TESTED** (no bash/sh on host). Not claimed as passed.

## Local quality gates (Windows host)

| Gate | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | PASS |
| `cargo test --workspace` | 0 | 55 unit + 81 integration PASS |
| `cargo build --workspace --release` | 0 | PASS |
| `cargo audit` (0.23.0 pinned) | 0 | PASS |
| `cargo deny check` (0.22.3 pinned) | 0 | PASS |
| targeted `cargo test --test cli certify` | 0 | 7 passed |
| PowerShell parser (`scripts/*.ps1`) | — | all parse OK |
| `git diff --check` | 0 | PASS |

## Compatibility impact

- Canonical report name/path/schema unchanged; CI workflow, verifier bundles, and tests
  keep working. `OutDir` may additionally contain `.stale-*` files (preserved evidence)
  and, after a killed run, a `.tmp-<run_id>` partial (ignored by all consumers).
- `certify.ps1` stdout gains one `run_id: …` line and possible quarantine log lines.
- `certify.sh` gains the same lines; its non-Git behavior changes from publishing an
  `unknown`-commit report to failing closed (intended parity/security fix).
- Verifier gains an optional parameter only; existing invocations unchanged.

## Known limitations

1. `certify.sh` execution NOT TESTED on this host (no bash/sh). Mirrored changes are
   minimal POSIX, but require a Linux/macOS run to prove.
2. Pure BLOCKED-overall publication not isolated (stub-PATH collateral FAILs, §Regression).
3. Concurrent runs sharing one `OutDir` are safe (no torn reports) but last-publisher-wins;
   run-specific `OutDir` remains the recommended usage for parallel certification.
4. Quarantine is best-effort under file locks (warning printed); atomic publish still
   guarantees the canonical name is never torn or stale-after-success.
5. Drive C: nearly full (prior finding) — environmental, unrelated to this change.

## Remaining external blockers (unchanged)

GitHub billing lock (no Actions evidence), no native Linux/macOS runners locally,
PowerShell 7 / Bash execution NOT TESTED, cosign unavailable, production trust roots
intentionally empty, no signing service or official endpoint.

## Recommendation

Owner review of the 4-file scope (`scripts/certify.ps1`, `scripts/certify.sh`,
`scripts/verify-evidence.ps1`, `tests/cli.rs`). On approval: commit locally, then — when
the billing lock is resolved — let the cross-platform workflow provide the first native
execution of the `certify.sh` changes. Readiness stays **Level 2** until then.
