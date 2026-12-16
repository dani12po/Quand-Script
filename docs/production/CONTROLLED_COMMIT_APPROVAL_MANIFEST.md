# Controlled Commit Approval Manifest

Date: 2026-12-16 · Status: **PREPARED — NOT APPROVED, NOT STAGED, NOT COMMITTED**
This manifest is a plan only. `OWNER_REVIEW_READY` is not publication permission.

## 1. Repository identity and baseline

- Remote: `https://github.com/dani12po/Quand-Script.git`, branch `main`
- `HEAD` = `origin/main` = live `ls-remote` = `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
- Preflight counts: **7 modified tracked, 0 staged, 23 untracked, 0 deleted**
- RC v6: size `3,440,466`, SHA-256
  `EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC` ✓ (gitignored, untouched)

## 2. Full modified/untracked inventory with classification

Classes: A=required source hardening · B=required regression tests ·
C=required CI/workflow security · D=audit/owner-review documentation ·
E=existing owner change outside scope · F=temporary/experimental/generated artifact

### Modified tracked (7)

| Path | Δ | Class | Notes |
|---|---|---|---|
| `scripts/certify.ps1` | +88/−5 | A | Lock, quarantine, GUID workspace, atomic publish, parse-before-publish |
| `scripts/certify.sh` | +57/−8 | A | POSIX parity mirror + fail-closed identity (runtime NOT TESTED) |
| `scripts/package-sdk.ps1` | +4/−3 | A | GUID template stage (helper called by certify smoke) |
| `scripts/verify-evidence.ps1` | +10/−0 | A | `-ExpectedLocalRunId` pinning + assurance docs |
| `tests/cli.rs` | +657/−0 | B | 9 new certify tests + parity markers; additions only, no test weakened |
| `.github/workflows/cross-platform-certification.yml` | +18/−0 | C | Evidence identity binding in both verify steps; `persist-credentials: false` |
| `docs/installer/FINAL_PRODUCTION_READINESS_REPORT.md` | +20/−0 | **E — exclude** | Pre-existing owner change, outside hardening scope; needs separate owner approval |

### Untracked (23)

Class D — hardening audit trail (proposed Commit C, 7 files):
`docs/production/POST_PUSH_CERTIFICATION_AUDIT_C5B0E8F.md`,
`STALE_CERTIFICATION_REPORT_SECURITY_AUDIT.md`,
`ADVERSARIAL_CERTIFICATION_OUTPUT_AUDIT.md`,
`TEMPORARY_ARTIFACT_ISOLATION_AUDIT.md`,
`FINAL_CERTIFICATION_RELIABILITY_AUDIT.md`,
`OWNER_REVIEW_PACKAGE.md`, and this manifest
`CONTROLLED_COMMIT_APPROVAL_MANIFEST.md`.

Class E — owner/pre-existing docs, **exclude from A/B/C** (14 + 3):
`docs/production/CI_CERTIFICATION_LAUNCH_CHECKLIST.md`,
`CROSS_PLATFORM_CERTIFICATION_REPORT.md`, `FINAL_PRODUCTION_READINESS_REPORT.md`,
`FRESH_INSTALL_CERTIFICATION.md`, `GITHUB_ACTIONS_RELEASE_RUNBOOK.md`,
`KEY_REVOCATION_RUNBOOK.md`, `KEY_ROTATION_RUNBOOK.md`,
`OWNER_PRODUCTION_REVIEW.md`, `PRODUCTION_GAP_AUDIT.md`,
`PRODUCTION_KEY_CEREMONY.md`, `PRODUCTION_READINESS_MATRIX.md`,
`PRODUCTION_SIGNING_SERVICE.md`, `RC_INTEGRITY_AUDIT.md`, `ROOT_RECOVERY_PLAN.md`;
`docs/release/FINAL_COMMIT_SCOPE_AUDIT.md`, `OWNER_COMMIT_REVIEW.md`,
`OWNER_FINAL_APPROVAL.md`.

Class F in-repo: **none found**. Test logs/bundles/workspaces from sessions live
outside the repo (`D:\quand-*-log.txt`, `D:\quand-audit-bundles\`, `%TEMP%` GUID
dirs) and are not commit candidates.

## 3–6. Proposed commits, allowlists, messages, exclusions

Order A → B → C recommended. No file is split across commits, so every commit is
self-consistent: A compiles/tests standalone at baseline; B's asserts target fields
the baseline harness already emits (`run_id`, `github_run_id`, `source_commit`,
`overall_status`), so B is safe even before A; C is documentation-only.

### Commit A — Certification reliability and evidence safety (5 files, class A+B)

Allowlist (exact):
- `scripts/certify.ps1`
- `scripts/certify.sh`
- `scripts/package-sdk.ps1`
- `scripts/verify-evidence.ps1`
- `tests/cli.rs`

Message: `fix(certify): harden report publication, isolation, and evidence pinning`

Why: harness lock/quarantine/workspace/atomic-publish + sh parity + verifier pinning
are one behavioral change; `package-sdk.ps1` is the smoke-stage helper whose fixed
TEMP stage was part of the same collision bug; `tests/cli.rs` contains the proving
regressions (including the ps1/sh parity markers) and must land with the behavior.
Dependencies: none (independent of B/C). Excludes: workflow, all docs.
Validating tests: `cargo test --test cli certify` (13 PASS), full
`cargo test --workspace` (55+87 PASS, prior gate run), PS parser.

### Commit B — Cross-platform workflow security (1 file, class C)

Allowlist (exact):
- `.github/workflows/cross-platform-certification.yml`

Message: `ci(certification): bind evidence to run identity and drop persisted credentials`

Why: identity-binding asserts + `persist-credentials: false` (+18 lines, 0 deletions;
permissions block untouched). No repo test harness exists for workflow YAML, so
validation is the PyYAML assert script (§7), not a Rust test — stated honestly.
Dependencies: none hard; logically follows A. Excludes: everything else.

### Commit C — Audit and review documentation (7 files, class D)

Allowlist (exact):
- `docs/production/POST_PUSH_CERTIFICATION_AUDIT_C5B0E8F.md`
- `docs/production/STALE_CERTIFICATION_REPORT_SECURITY_AUDIT.md`
- `docs/production/ADVERSARIAL_CERTIFICATION_OUTPUT_AUDIT.md`
- `docs/production/TEMPORARY_ARTIFACT_ISOLATION_AUDIT.md`
- `docs/production/FINAL_CERTIFICATION_RELIABILITY_AUDIT.md`
- `docs/production/OWNER_REVIEW_PACKAGE.md`
- `docs/production/CONTROLLED_COMMIT_APPROVAL_MANIFEST.md`

Message: `docs(certification): add hardening audit trail and owner review package`

Why: these reports are the evidence chain for A and B (including this manifest,
which describes C itself). POST_PUSH audits the already-committed baseline fix and
anchors the chain. Dependencies: content-wise after A+B. Excludes: all class-E docs.

### Explicit exclusion list (all commits)

- `docs/installer/FINAL_PRODUCTION_READINESS_REPORT.md` (E, +20 owner lines)
- The 14 class-E `docs/production/*` files and 3 `docs/release/*` owner docs (§2)
- Any `dist/` RC artifact (gitignored; RC v6 must remain byte-identical)
- All session logs/bundles/workspaces outside the repo

## 4. Change & regression review (this session)

- Full diff vs baseline re-inspected: additions match the four audit reports;
  `tests/cli.rs` is additions-only (no assertions weakened/removed).
- Secret/credential/local-path scan over changed source: **clean** (no private
  keys, passwords, tokens, `C:\Users\…`, or `D:\QUAD…` literals in scripts/workflow).
- No debug code (`dbg!`/DEBUG prints) added; no hardcoded host paths added.
- Documentation claims cross-checked against evidence limits (Bash NOT TESTED,
  durability NOT TESTED, workflow never executed — all stated, none overstated).
- Workflow permissions unchanged (`contents: read`); diff is +18/−0.
  `persist-credentials: false` is safe for later steps: nothing after checkout
  needs git credentials (no push/fetch; cargo uses public network; certify uses
  local git reads only).
- Known parity asymmetry (documented, accepted): sh JSON pre-validation runs only
  when `python3` exists; PS always validates. No trust/signing behavior changed.

## 7. Test evidence per commit

Re-run this session (preparation task): `cargo fmt --all -- --check` exit 0 ·
`cargo test --test cli certify` **13 passed** exit 0 · workflow PyYAML asserts
(`persist-credentials is False`, `permissions == contents:read`, binding strings
present, 18 steps) exit 0.
Carried from prior gate runs on identical tree content: full suite 55+87 PASS,
clippy/audit 0.23.0/deny 0.22.3/release build/PS parser/`git diff --check` all exit 0.
Not demonstrated anywhere: Bash runtime, PS7 runtime, native CI execution,
power-loss durability, cryptographic provenance, production trust.

## 8. Risks and unresolved blockers

- Historical transient test failure: **UNRESOLVED** (failing test name never
  recorded; fresh serial+parallel runs pass). Retained in reports, not hidden.
- `certify.sh` runtime unproven until first native Linux/macOS CI execution.
- Workflow identity-binding edit is YAML-validated only; first dispatch is its test.
- No fsync anywhere in publish path — power-loss durability unproven.
- GitHub billing lock may still prevent CI execution; production trust/signing
  and official distribution remain unavailable (owner-gated, separate stages).

## 9. RC v6 integrity

SHA-256 `EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC`,
size 3,440,466 bytes — verified this session, unchanged. No RC artifact, audit
report, evidence bundle, or owner file was overwritten or deleted by any task in
this series (all edits were additive working-tree changes listed in §2).

## 10. Exact staging commands (PLAN ONLY — do not execute without owner approval)

Run from repo root on branch `main`; verify `git rev-parse HEAD` still equals
`c5b0e8f8e1340c50ba5078faa651e10ba7f6265d` immediately before each commit.

Commit A:
```
git add -- scripts/certify.ps1 scripts/certify.sh scripts/package-sdk.ps1 scripts/verify-evidence.ps1 tests/cli.rs
git diff --cached --name-status
git diff --cached --stat
git diff --cached --check
git commit -m "fix(certify): harden report publication, isolation, and evidence pinning"
```

Commit B:
```
git add -- .github/workflows/cross-platform-certification.yml
git diff --cached --name-status
git diff --cached --stat
git diff --cached --check
git commit -m "ci(certification): bind evidence to run identity and drop persisted credentials"
```

Commit C:
```
git add -- docs/production/POST_PUSH_CERTIFICATION_AUDIT_C5B0E8F.md docs/production/STALE_CERTIFICATION_REPORT_SECURITY_AUDIT.md docs/production/ADVERSARIAL_CERTIFICATION_OUTPUT_AUDIT.md docs/production/TEMPORARY_ARTIFACT_ISOLATION_AUDIT.md docs/production/FINAL_CERTIFICATION_RELIABILITY_AUDIT.md docs/production/OWNER_REVIEW_PACKAGE.md docs/production/CONTROLLED_COMMIT_APPROVAL_MANIFEST.md
git diff --cached --name-status
git diff --cached --stat
git diff --cached --check
git commit -m "docs(certification): add hardening audit trail and owner review package"
```

Never `git add -A` / `git add .`. After each commit: `git log -1 --format=fuller`,
`git show --stat --oneline HEAD`, `git status --short` (exclusions must remain).

## 11. Statement

**No commit has been created. Nothing is staged.** This manifest, like every
change it describes, sits in the working tree awaiting explicit owner approval
per commit group. Readiness remains **Level 2 — Locally Verified**.
