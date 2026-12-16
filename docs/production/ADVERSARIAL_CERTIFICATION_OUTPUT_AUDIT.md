# Adversarial Certification Output Audit

Date: 2026-12-16 · Baseline: `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
Decision: **ADVERSARIAL_AUDIT_PARTIAL** + **READY_FOR_OWNER_REVIEW**
Readiness unchanged: **Level 2 — Locally Verified**. No commit/push performed.

Scope note: `certify.sh` runtime execution remains **NOT TESTED** (see §5). All
PowerShell findings below are proven by real separate-process tests (§6).

## Threat model

| # | Adversary / accident | Target property |
|---|---|---|
| T1 | Two certification runs share one `OutDir` (CI retry, operator error, parallel jobs) | Exactly one run owns output; loser must not quarantine/publish over winner's evidence |
| T2 | Run fails/killed after quarantining a previous report | No canonical report may masquerade as fresh |
| T3 | Run killed while writing temp / before rename | Partial or unpublished temp must never be consumed as final |
| T4 | Foreign/planted `certification-report.json` in `OutDir` or evidence bundle | Must be quarantined/preserved-labeled locally; rejected by verifier when identity pinned |
| T5 | Stale evidence bundle presented as current | Verifier pinning (commit/branch/run) must reject; unpinned assurance documented as integrity-only |
| T6 | Power loss during publish | Atomicity/durability — explicitly **NOT TESTED** |

## Concurrency scenario matrix (post-lock implementation)

Implementation order per run: create `OutDir` → generate `run_id` → **acquire
fail-fast lock** → quarantine canonical reports → stages → validate JSON →
write run-unique temps → rename MD, then JSON (commit point).

| Scenario | Canonical exists? | Canonical owner | Stale distinguishable? | Temp mistaken as final? | Notes |
|---|---|---|---|---|---|
| A. Two runs start together, same OutDir | Yes (winner at publish) | Lock winner only | Yes (`.stale-*`, loser quarantines nothing) | No | Loser exits 1 with lock message before quarantine/stages |
| B. A quarantined; B starts before A finishes | Eventually A's | A | Yes | No | B lock-fails, touches nothing |
| C. A publishes while B still running | Impossible same-OutDir: B cannot be running (lock) | — | Yes | No | Only sequential runs publish |
| D. Failure vs success (simultaneous) | Absent if failure won lock (it quarantines then fails); absent-or-winner accordingly | Never the planted stale | Yes | No | Loser must be retried by operator/CI; availability trade-off, safety preserved |
| E. Success vs failure (simultaneous) | Winner's | Winner only | Yes | No | Mirror of D |
| F. Distinct run_ids, same OutDir | Serialized by lock | Each sequential run in turn | Yes | No | Per-process GUIDs; attribution by printed `run_id` |
| G. Kill after quarantine, before publish | **No** | — | Yes (stale preserved) | No | Proven by interruption test incl. lock-release retry |
| H. Kill during temp write | **No** | — | Yes | No (run-unique `.tmp-` name) | Partial temp remains as ignored garbage |
| I. Kill after temp complete, before rename | **No** | — | Yes | No | Complete-but-unpublished temp ignored; window too small to hit deterministically — simulated by construction (partial-tmp test) + kill tests |

Pre-lock analysis (for contrast): atomic rename alone prevented torn reports but a
later-starting failing run could quarantine an earlier run's *fresh valid* report
(evidence denial, preserved as `.stale-*` but canonical lost) and attribution in a
shared `OutDir` was ambiguous. The fail-fast lock closes both.

## Locking decision

**Added: per-OutDir fail-fast lock. No lock directory wipe, no timeout stealing.**

- PowerShell: `[System.IO.File]::Open(certification-report.lock, OpenOrCreate,
  ReadWrite, FileShare.None)` held in `$script:certifyLockStream` for process life.
  Acquisition failure → error message + exit 1 **before** quarantine. The OS
  releases the handle on exit *and* on kill — a crash cannot deadlock the OutDir
  (proven by interruption test's successful retry).
- POSIX sh: `exec 9>certification-report.lock` + `flock -n 9` when `flock` exists
  (kernel releases on process death — same properties). Fallback without `flock`
  (e.g. macOS): atomic `mkdir .certification-report.lockdir`, removed by EXIT trap
  on normal exit; after `kill -9` a human must remove the stale lockdir
  (documented limitation, sh-only, untested here).
- Ownership: lock is a process-held OS resource, never a deletable token file.
  We never unlink another holder's lock; the inert `.lock` file may persist.
- Rejected alternative: run-specific subdirectories — breaks the canonical report
  name relied on by CI upload and the evidence verifier.
- Trade-off accepted: in a simultaneous success/failure race the loser must be
  retried (by operator/CI) instead of racing to completion.

## Atomic publication analysis

- Temp files are created **in `OutDir`, same filesystem** as canonical names.
- PowerShell validates generated JSON (`ConvertFrom-Json`) **before** writing temp;
  sh validates with `python3` when available, else skips (documented).
- MD renames first, JSON last (commit point). PASS is only reachable after all
  required stages ran PASS (unchanged overall computation); FAIL/BLOCKED publish a
  fresh report and exit 1; identity failure throws before publish → no canonical.
- `run_id` fixed at run start, used for temps, report field, and stdout line.
- Source commit/branch come from live `git` (`DETACHED` when branch empty;
  fail-closed throw when commit unobtainable) — regression-proven in prior task.
- Durability: writes close files before rename (same-volume rename is atomic on
  NTFS/POSIX), but **no explicit fsync** is performed; power-loss durability is
  **NOT TESTED**. A torn *canonical* report after power loss cannot be excluded
  by this design alone; consumers must parse-verify (verifier does).

## Bash/PowerShell parity

Runtime search on this host: Git Bash absent; `wsl.exe` present but **no distro
installed** (`wsl sh` → "no installed distributions"); no install attempted.
Therefore sh runtime = **NOT TESTED**; parity below is static/source-level only,
backed by the extended source parity test (stage names/order + fields +
`.stale-`/`.tmp-`/`certification-report.lock` markers).

| Aspect | certify.ps1 | certify.sh | Parity |
|---|---|---|---|
| run_id timing | Generated before lock/quarantine | Same (`date +%s-$$`) | ✓ source |
| Lock | `FileShare.None` handle, fail-fast | `flock -n` / mkdir fallback, fail-fast | ✓ source (semantics differ by OS, properties aligned) |
| Quarantine | Rename canonical json+md before stages | Same `mv` | ✓ source |
| Temp publish | `.tmp-<run_id>`, MD then JSON | Same | ✓ source |
| JSON pre-validation | `ConvertFrom-Json` (always) | `python3` when present, else skip | ⚠ partial (documented) |
| Invalid Git | Throw exit 1, no report | Exit 1, no report | ✓ source |
| Detached HEAD | `DETACHED` | `DETACHED` | ✓ source |
| PASS/BLOCKED/FAIL exits | 0 / 1 / 1 | 0 / 1 / 1 | ✓ source |
| Concurrent same-OutDir | Lock loser exits 1 | Lock loser exits 1 | ✓ source |

**No runtime parity PASS is claimed.** First native execution must come from CI
(Linux/macOS runners) once the billing lock is resolved.

## Verifier security (`scripts/verify-evidence.ps1`)

- `-ExpectedLocalRunId`: exact string compare against report `run_id`
  (PowerShell `-ne` is case-insensitive; for GUID hex ids this is semantically
  equivalent — documented, accepted). Missing/empty `run_id` in report is
  rejected unconditionally (before pin check).
- Proven this session: correct local run → exit 0; stale/wrong local run → exit 1;
  invalid JSON bundle → exit 1; report without `run_id` (pinned) → exit 1.
  Prior session matrix still holds: wrong commit/branch, quick-as-full
  (`-RequireFull`), dirty (`-RequireCleanTree`), stale+`-ExpectedRunId` → exit 1.
- Identity taxonomy (kept distinct, never conflated):
  - *Local run identity*: random GUID `run_id` — anti-stale pin only, **not** a
    secret and **not** cryptographic identity; anyone can mint a GUID.
  - *Source identity*: 40-hex git SHA + branch + clean flag from the harness host.
  - *CI run identity*: numeric `github_run_id` gated on `identity_source =
    github-actions` (`-ExpectedRunId` refuses local substitution).
  - *Cryptographic provenance*: absent (cosign BLOCKED) — digest checks are
    integrity-only and are never presented as attestation.

## Test evidence (real separate processes)

`cargo test --test cli certify` — **11 passed**, exit 0, including:

- reused-OutDir PASS quarantine/fresh-identity; invalid-Git reused (no canonical);
  detached reused; partial-tmp ignored; concurrent same-OutDir (lock semantics:
  canonical run_id ∈ winning runs' printed ids, loser lock message, never torn);
- **concurrent different-OutDir**: both succeed, distinct fresh run_ids;
- **success vs failure shared OutDir**: invalid-Git run always fails; canonical
  absent-or-successful-A-run only, never planted stale; planted quarantined once;
- **failure vs failure shared OutDir**: both fail, no canonical, planted
  quarantined exactly once;
- **interruption after quarantine**: real full-mode process killed mid-run →
  no canonical → immediate retry succeeds (OS lock release, no deadlock).

Full gates: fmt 0 · clippy 0 · test **55 + 85 PASS** exit 0 · release 0 ·
audit (0.23.0) 0 · deny (0.22.3) 0 · PS parser OK · `git diff --check` 0 ·
targeted certify 11/11. RC v6 digest unchanged
(`EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC`).

## Known limitations

1. `certify.sh` execution NOT TESTED on this host (no bash/sh/WSL distro).
2. Power-loss durability NOT TESTED; no fsync before rename (both harnesses).
3. Kill exactly in the rename window (scenario I) cannot be timed deterministically;
   covered by construction (unpublished temp ≠ canonical) + partial-tmp simulation.
4. POSIX lockdir fallback (no `flock`, e.g. macOS): `kill -9` leaves a stale
   lockdir requiring manual removal; the `flock` path has no such issue.
5. Simultaneous loser runs must be retried — intentional availability trade-off.
6. Concurrent *different*-OutDir runs share fixed temp paths inside
   `certify.ps1`'s smoke stage (`%TEMP%\quand-certify-pkg`) — pre-existing harness
   limitation outside this task's report-output scope; quick-mode concurrency is
   unaffected and proven.

## Unresolved risks

- First native Linux/macOS execution of the new sh lock/quarantine code (CI blocked
  by billing lock) — the main residual risk, carried as PARTIAL.
- A hostile actor with write access to `OutDir` can still race the lock winner's
  publish window or plant reports between runs; verifier pinning is the defense,
  and `OutDir` write access must be treated as trusted-input territory.

## Recommendation

Owner review of the 4-file working-tree scope. On approval: commit locally, then
validate `certify.sh` on the first available native Linux/macOS runner before
claiming cross-platform parity. Readiness stays **Level 2 — Locally Verified**.
