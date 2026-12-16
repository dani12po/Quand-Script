# Post-Push Certification Audit — c5b0e8f

Date: 2026-12-16 · Auditor: automated session (no commit/push performed)
Status: **READY_FOR_OWNER_REVIEW** · Highest proven readiness: **Level 2 — Locally Verified**

> This file is intentionally untracked. No owner file was modified by this audit.

## 1. Repository identity and audited commit

- Repo: `https://github.com/dani12po/Quand-Script.git`, branch `main`
- `HEAD` = `origin/main` = live `ls-remote`: `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
- Message: `fix(certify): handle detached HEAD without crashing`
- Parent: `fc821a4e3d3c925df10b40caac1dd09e1a86af64`
- Commit contents (diff-tree): exactly one path — `M scripts/certify.ps1` (7 insertions, 3 deletions)
- Preflight status classification:
  - Modified tracked: `docs/installer/FINAL_PRODUCTION_READINESS_REPORT.md` (pre-existing, preserved)
  - Staged: none
  - Untracked: 13 `docs/production/*` files + 3 owner-only docs in `docs/release/` (all preserved)

## 2. Regression matrix — scripts/certify.ps1

### A. Normal branch — PASS
- Quick: exit 0, `branch=main`, `source_commit=c5b0e8f…` (exact `git rev-parse HEAD`), overall PASS.
- Full (9 stages: environment, fmt-check, clippy, test, build-release, cargo-audit,
  cargo-deny, reproducible-build, sdk-package-and-installer-smoke): all PASS, exit 0,
  run_id `d549201a-2d7b-46c6-8948-db73f476d3bb`. `working_tree_clean=false` (honest: dirty tree).
- Report schema valid (consumed successfully by verify-evidence.ps1, §3).

### B. Detached HEAD — PASS
- Isolated worktree detached at `c5b0e8f` (`git branch --show-current` empty):
  - Quick: no `.Trim()` crash; report written with `branch=DETACHED`,
    `source_commit=c5b0e8f…`, `working_tree_clean=true`, overall PASS, exit 0,
    run_id `1b77c95b-624b-4d64-b8c6-99fe772ca5ed`.
  - Full: 9/9 stages PASS, exit 0, `branch=DETACHED`, run_id
    `d3e55da9-9e20-4f62-82f6-b6d88c858af0`.
- Environment incident (not a product failure): first full attempt in a TEMP worktree on
  drive C: failed with `os error 112` (disk full; C: free ≈1.5 GB). The session-created
  fixture worktree was moved to `D:\Quand-AuditB-c5b0e8f` and re-run cleanly PASS.
  The pre-existing certification worktree was not touched.

### C. Invalid / missing Git context — PASS (core), one residual risk noted
- Script copied into a non-repository fixture (`D:\quand-notrepo-audit`), run as subprocess:
  - Exit code **1** (nonzero), explicit error:
    `git rev-parse HEAD failed: cannot establish source identity (fail-closed)`
  - No fabricated commit identity; **no new report file created** in a fresh OutDir.
- **Stale-report risk (documented, medium):** when a previous PASS
  `certification-report.json` already exists in the reused OutDir, the failing run leaves
  it byte-identical (SHA-256 unchanged). A consumer that accepts the file without pinning
  expectations could mistake it for a fresh result.
  - Mitigation verified (§3): `verify-evidence.ps1` with `-ExpectedCommit`,
    `-ExpectedRunId` (GitHub-run identity; local reports cannot substitute),
    `-RequireFull`, and/or `-RequireCleanTree` rejects such stale/dirty/quick reports.
  - Recommendation (not implemented in this audit): have certify.ps1 remove/overwrite the
    report at start, or emit a BLOCKED report on identity failure. Owner decision.

## 3. Evidence verifier (scripts/verify-evidence.ps1)

Test bundles built under `D:\quand-audit-bundles\` from the v3 handoff skeleton with
freshly generated reports and regenerated `RC_SHA256SUMS`. Results (subprocess exit codes):

| Case | Expectation | Result |
|---|---|---|
| B-full (detached, clean, full) `-RequireFull -RequireCleanTree -ExpectedCommit c5b0e8f… -ExpectedBranch DETACHED` | PASS exit 0 | **exit 0 PASS** |
| A-full (dirty) `-RequireCleanTree` | reject | **exit 1** |
| A-full (dirty) no clean requirement, `-RequireFull -ExpectedBranch main` | PASS exit 0 | **exit 0 PASS** |
| A-quick `-RequireFull` | reject | **exit 1** |
| B-full `-ExpectedCommit fc821a4…` (wrong) | reject | **exit 1** |
| B-full `-ExpectedBranch main` (wrong) | reject | **exit 1** |
| A-quick (stale local) `-ExpectedRunId 12345` | reject | **exit 1** |

This is digest/integrity verification only — **not** cryptographic attestation.

## 4. Local quality gates (this host, Windows)

| Gate | Command | Exit | Result |
|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | PASS |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | PASS |
| test | `cargo test --workspace` | 0 | 55 unit + 76 integration PASS |
| release build | `cargo build --workspace --release` | 0 | PASS |
| audit | `cargo audit` (cargo-audit 0.23.0, pinned) | 0 | PASS (138 deps scanned) |
| deny | `cargo deny check` (cargo-deny 0.22.3, pinned) | 0 | PASS |
| targeted certify tests | `cargo test --test cli certify` | 0 | 2 passed (`certify_quick_produces_valid_report_schema`, `certify_harness_stage_parity`) |
| PS parser | ParseFile over `scripts/*.ps1` (6 files) | — | all parse OK |
| whitespace | `git diff --check` | 0 | PASS |

Certify full runs (§2 A/B) independently re-executed fmt/clippy/test/build/audit/deny
inside the harness, all PASS.

## 5. RC v6 digest verification

`Quand-SDK-0.2.0-windows-x86_64.zip` SHA-256 =
`EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC` — **unchanged** ✓.
No RC v1–v8 or evidence bundle was modified.

## 6. GitHub Actions and cross-platform blockers

- GitHub Actions: **BLOCKED** — account billing lock (last observed: CI run `49648685398`
  never started; certification `49648685288` queued, `runner_id=0`). Not re-checked live in
  this session (`gh` CLI unavailable on host); no dispatch attempted.
- Native Windows runner evidence: **NOT AVAILABLE** (local Windows 5.1 only).
- Native Linux/macOS runner evidence: **NOT AVAILABLE / BLOCKED**.
- Bash execution of `scripts/certify.sh`: **NOT TESTED** (no bash on host).
- PowerShell 7 execution: **NOT TESTED** (`pwsh` unavailable; Windows PowerShell 5.1 used).
- Cosign/provenance: **BLOCKED** (cosign unavailable; cryptographic provenance not claimed).

## 7. Security / trust blockers

- Production trust roots: intentionally **empty** (`PRODUCTION_ROOT_KEYS`); no production
  signing service, ceremony, or official release endpoint exists yet. Owner/external.
- Installer loads are integrity-verified only; authenticity explicitly NOT verified for
  unsigned local packages (stderr warning observed during certify smoke stage).
- Digest verification ≠ attestation (§3).

## 8. Known limitations and unresolved items

1. **Stale-report reuse risk** in certify OutDir (§2C) — mitigated by verifier pinning;
   script-level fix recommended, not applied (audit-only task).
2. **Drive C: nearly full** (≈1.8 GB free observed) — caused one environmental FAIL
   (os error 112) during §2B first attempt; unrelated to the fix. Host hygiene needed.
3. Historical intermittent `certify_quick_produces_valid_report_schema` failures:
   detached-HEAD crash mechanism reproduced and fixed (§2B), but any main-worktree
   occurrence remains `ROOT_CAUSE_UNCONFIRMED`.
4. No native Linux/macOS/PS7/Bash evidence (§6).

## 9. Highest honest production readiness level

**Level 2 — Locally Verified.** Local gates and the A/B/C regression matrix PASS
completely on Windows/PowerShell 5.1, but nothing cross-platform, pipeline, or
production-trust related is proven. No level increase is claimed on local PASS alone.

## 10. Recommended next steps (owner-gated, in order)

1. Decide on the stale-report remediation for `scripts/certify.ps1` (clear-at-start or
   BLOCKED-report-on-identity-failure) as a separate authorized commit.
2. Resolve the GitHub billing lock, then dispatch the pinned cross-platform certification
   workflow and collect native Windows/Linux/macOS evidence (Levels 3–4).
3. Execute the owner production key ceremony / signing service setup (Level 5) before
   any Level 6 claim.
