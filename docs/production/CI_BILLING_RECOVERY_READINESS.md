# CI Billing Recovery Readiness

Date: 2026-12-16 · Status: **CI_RECOVERY_PARTIALLY_READY** (preparation complete;
execution remains BLOCKED by GitHub billing until the owner restores it).
Readiness: **Level 2 — Locally Verified**. No workflow was dispatched and no
files were changed by this audit other than this report (untracked, unstaged).

## Verified repository and commit identity

- Repository: `https://github.com/dani12po/Quand-Script` (public, default branch `main`)
- Remote `main`, admission HEAD, and `origin/main`: all
  `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
- Author `Danixyz <51404769+dani12po@users.noreply.github.com>`, parent
  `b798125…` (owner initial commit), 253 files vs LICENSE-only parent.
- Working tree clean; no tags (ls-remote --tags empty); no releases (API: 0).

## Previous blocked runs (exact)

| Run ID | Workflow | Event | Status at last check | Conclusion |
|---|---|---|---|---|
| `49711755199` | CI | push | completed | failure (provisioning, 03:38:59→03:39:02Z) |
| `49711755206` | Cross-Platform Certification | push | **queued** | — (Windows/Ubuntu jobs failure at provisioning; macOS job still queued) |

Exact GitHub annotation (all three started jobs): *"The job was not started
because your account is locked due to a billing issue."* Runner names empty,
zero steps executed — the failures are account/billing provisioning failures,
not code, test, or workflow-logic failures.

## Workflow and platform matrix (configuration audit)

| Workflow | Triggers | Jobs/Runners | Key steps |
|---|---|---|---|
| `ci.yml` | push, pull_request | `test` on ubuntu-latest | checkout (persist-credentials: false) → toolchain → fmt → clippy → test → 3 example runs → SHA256SUMS verification |
| `cross-platform-certification.yml` | workflow_dispatch, push to main | `certify` matrix: windows/ubuntu/macos-latest | fmt/clippy/test/build → SDK package → installer E2E smoke (doctor asserted) → install audit tools (0.23.0/0.22.3) → full certify → output+identity verification → artifact upload (`if-no-files-found: error`) |
| `release.yml` (draft) | workflow_dispatch, push tags `v*` | `build` matrix: windows/ubuntu/macos | version-vs-Cargo.toml validation → signing-configured gate (tags) → test/build → SDK package → CycloneDX SBOM generate+validate → provenance attestation → artifact upload |

All third-party actions SHA-pinned (40-hex, verified); top-level permissions
`contents: read` (release job adds `id-token`/`attestations: write` only);
checkout does not persist credentials in any workflow; no `continue-on-error`.

Minor non-blocking observations (not defects causing the billing failure):
`ci.yml` uses `cargo clippy/test` without explicit `--workspace/--all`
(certification workflow uses the explicit forms; unify opportunistically);
no dependency caching anywhere (cold builds, slower but correct); the release
workflow uploads workflow artifacts but creates **no GitHub Release object**
— actual publication remains a manual owner step by design.

## Post-unlock verification procedure (sequence)

1. **Owner confirms billing restored** (account unbanned; spending limit/minutes OK).
2. Confirm runners available: a trivial queued job starts and gets a runner name.
3. Inspect previous runs `49711755199` / `49711755206` (do not edit them).
4. **Owner-authorized rerun** of failed jobs/workflows via GitHub UI
   (re-run failed jobs is sufficient for the two provisioning-failed runs;
   the queued macOS job either finishes or is re-run the same way).
   No agent dispatch, no dummy commits.
5. Wait for **all** matrix jobs to reach terminal state; a run stuck `queued`
   is BLOCKED evidence, not PASS.
6. Inspect check-runs, job logs, and step conclusions via API/UI
   (`gh` authenticated, or REST): verify steps actually *executed*
   (non-empty step lists, runner names present, durations > provisioning).
7. Capture per run: run ID + attempt, commit SHA, platform/runner, shell and
   Rust versions, job/step conclusions, test counts, artifact names +
   SHA-256 recomputed from downloads, SBOM digest, attestation presence.
8. Investigate every genuine failure (fmt/clippy/test/certify/SBOM) as a
   normal bug — fix forward, never relax asserts.
9. Confirm no required job remains queued/blocked; only then record evidence
   in `FIRST_CI_EVIDENCE_TEMPLATE.json` from the actual run.

## Expected evidence per job

- CI (ubuntu): fmt/clippy/test conclusions, 3 example runs, SHA256SUMS step green.
- Certification ×3 OS: 9/9 certify stages, SDK package + installer smoke,
  audit tools installed, report identity binding (source_commit/github_run_id),
  `cert-<os>` artifacts with recomputed checksums matching.
- Release (only when run): version validation, signing gate behavior,
  SBOM validate green, attestation attached to the exact artifact digests.

## Status vocabulary (used strictly)

- **NOT EXECUTED** — workflow/job never started a step (includes provisioning failure before step 1… recorded distinctly below).
- **QUEUED** — created, waiting for runner (current macOS certification job).
- **BLOCKED** — cannot start due to billing/account (current root cause; annotation-quoted).
- **FAILED** — started and a step concluded failure (none observed yet).
- **PASSED** — started, all required steps succeeded, artifacts verified.

## Explicit statement

**No CI PASS evidence currently exists.** Local gates are green and workflows
are configured, but GitHub has not executed a single job step for this
repository. Level 3/4 must not be claimed from configuration or local runs.

## Owner action required (exact)

Resolve the GitHub billing lock on the account that owns
`dani12po/Quand-Script` (fix payment method / outstanding balance / spending
limit in GitHub billing settings), confirm Actions minutes are available,
then authorize a rerun as in the procedure above. Nothing else is required
from the owner for CI recovery; no agent action can substitute for billing.
