# Owner Review Package — Certification Hardening (working tree vs `c5b0e8f`)

Date: 2026-12-16 · Decision: **OWNER_REVIEW_READY** · Readiness: **Level 2 — Locally Verified**
Nothing in this package is committed, pushed, tagged, released, or dispatched.
All changes remain in the working tree for owner inspection.

## A. Repository identity

- Remote: `https://github.com/dani12po/Quand-Script.git`, branch `main`
- `HEAD` = `origin/main` = live `ls-remote` = `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
  (message: `fix(certify): handle detached HEAD without crashing`, parent `fc821a4…`)
- Worktree counts at preflight: **7 modified tracked, 0 staged, 0 deleted, 22 untracked**
  (23 after this package file is added).
- RC v6 (`dist/rc-0.2.0-v6/Quand-SDK-0.2.0-windows-x86_64.zip`, gitignored):
  size `3,440,466` bytes, SHA-256
  `EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC` ✓ unchanged.
- All five prior audit reports present and unmodified:
  `POST_PUSH_CERTIFICATION_AUDIT_C5B0E8F.md`, `STALE_CERTIFICATION_REPORT_SECURITY_AUDIT.md`,
  `ADVERSARIAL_CERTIFICATION_OUTPUT_AUDIT.md`, `TEMPORARY_ARTIFACT_ISOLATION_AUDIT.md`,
  `FINAL_CERTIFICATION_RELIABILITY_AUDIT.md`.

## B. Change inventory (since baseline `c5b0e8f`)

### Modified tracked files (7)

| Path | Δ (ins/del) | Class | Change & reason | Supporting evidence | Regression risk |
|---|---|---|---|---|---|
| `scripts/certify.ps1` | +88/−5 | Source (harness) | Early `run_id`; per-OutDir fail-fast OS lock; stale-report quarantine (rename-only); GUID run workspace + ownership marker + guarded cleanup; atomic publish (tmp+rename, JSON last); JSON parse-before-publish; prints `run_id` | 13 certify tests; adversarial + isolation audits | Low–med: new lock could refuse a legitimate overlapping run (intended fail-fast); PS 5.1 proven, PS7 unproven |
| `scripts/certify.sh` | +57/−8 | Source (harness, POSIX mirror) | Parity mirror of all above (`flock -n`/mkdir lock, `mktemp -d` workspace, quarantine, atomic publish) + fail-closed git identity (was `unknown` fallback) | Source parity test only — **runtime NOT TESTED** | Medium: unexecuted on a real shell; first CI run is the proof |
| `scripts/verify-evidence.ps1` | +10/−0 | Source (verifier) | `-ExpectedLocalRunId` pinning + assurance documentation (integrity ≠ freshness ≠ attestation) | Verifier spot cases exit 0/1 this session | Low: optional parameter, default behavior unchanged |
| `scripts/package-sdk.ps1` | +4/−3 | Source (helper) | GUID-unique template stage dir (was fixed `%TEMP%` path), fail-closed creation | Concurrent full-smoke manual runs PASS | Low |
| `tests/cli.rs` | +657/−0 | Test | 9 new certification tests (stale quarantine, invalid-Git, detached, partial-tmp, concurrent same/different OutDir, success-vs-failure, failure-vs-failure, interruption+retry, workspace cleanup/foreign-preserved, leftover-ignored) + parity markers | Suite 55+87 PASS | Low: added tests only |
| `.github/workflows/cross-platform-certification.yml` | +16/0, then +2 (this task) | Workflow | Report identity binding (`source_commit==GITHUB_SHA`, `github_run_id==GITHUB_RUN_ID`, overall PASS, run_id present) in both verify steps; `persist-credentials: false` on checkout | YAML parsed (PyYAML); **never executed** | Low–med: new asserts could fail a green run if a field drifts — that is their purpose; unproven until first dispatch |
| `docs/installer/FINAL_PRODUCTION_READINESS_REPORT.md` | +20/−0 | Documentation (**pre-existing owner change, not part of hardening tasks**) | Addenda from earlier sessions | — | None (docs); **exclude from hardening commit unless owner decides otherwise** |

### Untracked files (22 at preflight, +this package = 23)

- Audit reports from this hardening series (5): `POST_PUSH_…`, `STALE_…`,
  `ADVERSARIAL_…`, `TEMPORARY_…`, `FINAL_CERTIFICATION_RELIABILITY_AUDIT.md` — evidence, untracked by design.
- Pre-existing owner/untracked production docs (14): `CI_CERTIFICATION_LAUNCH_CHECKLIST`,
  `CROSS_PLATFORM_CERTIFICATION_REPORT`, `FINAL_PRODUCTION_READINESS_REPORT` (production copy),
  `FRESH_INSTALL_CERTIFICATION`, `GITHUB_ACTIONS_RELEASE_RUNBOOK`, `KEY_REVOCATION_RUNBOOK`,
  `KEY_ROTATION_RUNBOOK`, `OWNER_PRODUCTION_REVIEW`, `PRODUCTION_GAP_AUDIT`,
  `PRODUCTION_KEY_CEREMONY`, `PRODUCTION_READINESS_MATRIX`, `PRODUCTION_SIGNING_SERVICE`,
  `RC_INTEGRITY_AUDIT`, `ROOT_RECOVERY_PLAN`.
- Owner-only release docs (3): `docs/release/FINAL_COMMIT_SCOPE_AUDIT.md`,
  `OWNER_COMMIT_REVIEW.md`, `OWNER_FINAL_APPROVAL.md` — preserved untouched.
- No experiment files, local logs, test artifacts, or prompt drafts are in the
  candidate set: test logs/fixtures live outside the repo (`D:\quand-*-log.txt`,
  `D:\quand-audit-bundles\`, TEMP workspaces). Nothing was deleted to achieve this.

**Suggested owner commit scope (for a future, separately authorized commit):**
the 6 hardening files (`scripts/certify.ps1`, `scripts/certify.sh`,
`scripts/package-sdk.ps1`, `scripts/verify-evidence.ps1`, `tests/cli.rs`,
`.github/workflows/cross-platform-certification.yml`) — plus, at owner's choice,
the 5 audit reports. Explicitly excluded: `docs/installer/FINAL_PRODUCTION_READINESS_REPORT.md`
and all other untracked owner docs until owner directs otherwise.

## C. Security review

Workflow (`.github/workflows/cross-platform-certification.yml`):
- All third-party actions pinned to **full 40-hex SHAs** (verified programmatically):
  `checkout@11bd719…`, `rust-toolchain@e3de266…`, `upload-artifact@ea165f8…`.
- `permissions: contents: read` only; no `id-token` (provenance stays BLOCKED, honestly);
  no secrets/keys/tokens referenced or printed; **no `continue-on-error` anywhere**
  (verified) — a failed certify/verifier step fails the job.
- Checkout now uses `persist-credentials: false` (this task): the read-only token is
  not left in `.git/config` where build/test code could read it.
- Native shells per OS (`pwsh` Windows, `bash` Unix); fresh `RUNNER_TEMP` per job so
  evidence cannot be a leftover file; verify steps now bind report →
  `GITHUB_SHA` + `GITHUB_RUN_ID` of the *current* run and require overall PASS.
- Malformed JSON: Unix `json.load` throws → step fails; Windows `ConvertFrom-Json`
  error leaves `$rep` null → identity assert fires `exit 1`. Missing/wrong-typed
  fields fail the asserts (`run_id` empty, overall ≠ PASS, commit/run mismatches).
- Artifact upload: `if-no-files-found: error` plus explicit existence checks first.
- YAML-valid ≠ executed: this workflow has **never run** (billing lock).

Certification harness: lock-before-quarantine fail-fast, rename-only quarantine,
GUID workspace with marker-guarded exact-path cleanup, no fixed TEMP paths
(re-grepped: clean), no wildcard deletes, atomic publish with JSON last and
parse-before-publish, fail-closed identity, `DETACHED` support. No path in the
harness can publish PASS except after all required stages PASS.

Verifier: exact run pinning (local GUID via `-ExpectedLocalRunId`, GitHub numeric
via `-ExpectedRunId` with `identity_source` gate), commit/branch pinning,
`-RequireFull`, `-RequireCleanTree`; digest checks are integrity-only and are
documented as never constituting attestation.

## D. Validation evidence (this session, Windows host, PS 5.1)

| Command | Exit | Result |
|---|---|---|
| `git ls-remote origin refs/heads/main` + fetch | 0 | all refs `c5b0e8f…` |
| RC v6 `Get-FileHash` + size | 0 | `EB5C8A0A…`, 3,440,466 B |
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | PASS |
| `cargo test --workspace --no-fail-fast` | 0 | 55 unit + 87 integration PASS (log: `D:\quand-ownerpkg-test-log.txt`) |
| `cargo test --test cli certify` | 0 | 13 PASS |
| `cargo build --workspace --release` | 0 | PASS |
| `cargo audit` (0.23.0) | 0 | PASS |
| `cargo deny check` (0.22.3) | 0 | PASS |
| PS parser over `scripts/*.ps1` | — | all parse OK |
| `python -c yaml.safe_load(workflow)` + pin/permissions asserts | 0 | YAML OK, 3/3 SHAs 40-hex, `contents: read`, no continue-on-error |
| `verify-evidence.ps1` correct pin / stale pin (prior bundles) | 0 / 1 | PASS / rejected as designed |
| `git diff --check` | 0 | PASS |
| Bash syntax/runtime | — | **NOT TESTED** (no bash/Git Bash/WSL distro/docker on host) |
| PowerShell 7 runtime | — | **NOT TESTED** (`pwsh` absent; PS 5.1 used) |

Evidence taxonomy, kept distinct: static source audit ✓ · YAML validation ✓ ·
local PowerShell runtime ✓ · native Bash runtime ✗ · GitHub Actions execution ✗ ·
cross-platform evidence ✗ · cryptographic provenance ✗.

## E. Unresolved risks

1. **Historical transient failure: UNRESOLVED.** One test failed in a prior
   sequential run and one test-stage failed under doubled parallel load; neither
   failing test name was retained in evidence. Fresh serial + parallel runs pass
   (prior task). No cause is claimed; disk pressure (C: ≈1.9 GB free) is a suspect.
2. **Bash runtime NOT TESTED** — `certify.sh` lock fallback, trap cleanup, and
   publish have never executed on a real shell.
3. **Native GitHub Actions never executed** (billing lock; last observed runs
   never started) — Windows/Linux/macOS evidence does not exist yet.
4. **Power-loss durability NOT TESTED** — atomic rename proven for process-kill
   only; no fsync/dir-fsync implemented (recommendation: separate future task).
5. **Production signing/trust unavailable** — `PRODUCTION_ROOT_KEYS` intentionally
   empty; no signing service, ceremony, or cosign provenance.
6. **Official release distribution unavailable** — no endpoint, release, or tag.

## F. Owner action checklist

1. Review the 6-file hardening scope (§B) and decide commit scope/message; authorize
   staging/commit/push separately per file set (recommended: exclude
   `docs/installer/FINAL_PRODUCTION_READINESS_REPORT.md` and owner-only docs).
2. Resolve the GitHub account billing restriction if it still applies.
3. Dispatch `Cross-Platform Certification` (or push `main` after committing) and
   collect native Windows/Ubuntu/macOS artifacts; verify each report's
   `github_run_id`/`source_commit` binding against the run page.
4. Provide a Bash-capable environment (or rely on CI) to execute the sh checklist:
   `bash -n`, quick/full certify, same-OutDir concurrency, different-OutDir
   concurrency, interruption/retry, lock fallback (macOS), workspace cleanup.
5. Optionally install PowerShell 7 locally to close the PS7 runtime gap
   (CI Windows leg already uses `pwsh`).
6. Free host disk space (C: ≈1.9 GB free) before heavy parallel test sessions.
7. Only in a separately approved stage: key ceremony, production trust roots,
   signing service, and first official release. **Never share private keys via
   chat or repository.**

## G. Readiness decision

**OWNER_REVIEW_READY** — the complete hardening change set, its evidence, and its
honest limitations are packaged above for owner decision. This is a statement
about review readiness, not production readiness: readiness remains
**Level 2 — Locally Verified** until native CI executes successfully on all
three OSes and cross-platform evidence is verified. **Not Production Ready.**
