# QUAND — Final Production Readiness Report

Date: 2026-12-15 · Initial=final HEAD `ecc9386` · no commits/pushes/release.

## A. Executive Summary
Dependency certification closed this session (cargo audit + cargo deny PASS
after upgrading ed25519-dalek 2.2→3.0 fixing RUSTSEC-2026-0620). Linux
compile-check passes; native Linux/macOS E2E remain BLOCKED (no runner/WSL).
Unsigned local RC artifacts produced with digests. Production trust remains
NOT READY pending owner key ceremony — Level 2 (Locally Verified) confirmed,
Level 3+ not claimed.

## B. Phase Status
01 Security: VERIFIED locally · 02 Dependency: VERIFIED (audit+deny PASS) ·
03 Windows: VERIFIED locally · 04 Linux: PARTIAL (compile-check) ·
05 macOS: BLOCKED · 06 Bootstrap: PARTIAL · 07 Release pipeline: PARTIAL
(SHA-pinned+attestation; GitHub execution BLOCKED) · 08 Trust: BLOCKED
provisioning · 09 Official channel: BLOCKED · 10 SDK: VERIFIED ·
11 Lifecycle: IMPLEMENTED · 12 Security audit: IMPLEMENTED ·
13 Clean E2E: VERIFIED locally/simulation · 14 RC: PARTIAL (unsigned locally) ·
15 Activation: BLOCKED.

## C. Architecture Changes (this session)
ed25519-dalek v3 (curve25519-dalek 5.1.0); `deny.toml` license policy;
Cargo version unified 0.2.0; ZIP installer channel; attestation step.

## D. Security
Finding fixed: RUSTSEC-2026-0620 (curve25519-dalek 4.1.3 AVX-512) via dalek v3.
Residual: TOCTOU window narrowed not eliminated; lock local-host only;
authenticity BLOCKED without production root. Regression: full suite green.

## E. Cross-Platform
Windows x86_64 VERIFIED locally · Linux x86_64 compile-check PASS ·
macOS/ARM PLANNED. Details: `CROSS_PLATFORM_CERTIFICATION.md`.

## F. Release Pipeline
Pins verified via GitHub API PGP-valid commits (checkout, rust-toolchain,
upload-artifact, attest-build-provenance). Execution: BLOCKED (has not run).

## G. Trust
Root: empty (intentionally). Delegation/revocation/anti-rollback: VERIFIED
with a test key. Production signature: none.

## H. Distribution
Offline dir/ZIP + signed URL (loopback). Local unsigned RC:
`Quand-SDK-0.2.0-windows-x86_64.zip` sha256
`897F18C4C276E33F9B217490B089BC87860F2B472F5BDB44CAB9A0BE4B924466` (3,439,875 B; regenerated in the Level-6 session after fixing the packager) —
not a public release, in gitignored `dist/`.

## I. Test Evidence
fmt 0 · clippy 0 · test 113 PASS (55+58) exit 0 (two full runs in the previous master session
+ this session's run) · build/release 0 · audit 0 (138 crates) ·
deny 0 (advisories/bans/licenses/sources ok) · examples PASS ·
linux-gnu check PASS. Environment: local Windows x86_64.

## J. Dependency Audit
1 vulnerability found & remediated (see D). Licenses: the `deny.toml` allowlist
(MIT/Apache/BSD/CC0/CDLA/Unicode/Unlicense/Zlib + the scoped LGPL
r-efi exception). Bans: duplicate-version warnings accepted (windows-sys).

## K. Git Safety
HEAD `ecc9386` initial=final; branch `main`; 60 working-tree entries;
`SECURITY.md` untouched; no commits/pushes/release.

## L. Production Readiness
**Level 2 — Locally Verified.** Development-ready; NOT production-ready.

## M. Blockers
Owner key ceremony; production root provisioning; signing service;
GitHub workflow execution; Linux/macOS native E2E; Apple notarization.

## N. Owner Actions
1. Perform the ceremony (`OWNER_KEY_CEREMONY.md`) on your offline machine.
2. Provide the root PUBLIC key (fingerprint) via a separate channel for provisioning.
3. Provide a signing service/KMS + a protected environment on GitHub.
4. Approve execution of the first release workflow (tag) + manual publication.

---

## Addendum — External Certification Session

- Environment verified: no Docker, no WSL distro, no
  `gh`/`cosign`/`actionlint` on this machine → Linux/macOS native E2E and
  GitHub execution remain **BLOCKED** (not simulated as PASS).
- New: `scripts/validate-public-key.ps1` (format+fingerprint+duplicate validation
  of a proposed public key; does not create a key, does not change trust.rs) and
  `scripts/verify-attestation.ps1` (digest+binding check; tested PASS/REJECT locally).
- The certification workflow + `package-sdk.sh` from the previous session remain UNEXECUTED.
- Level remains **2 — Locally Verified**; no level is raised without external evidence.

---

## Addendum — Fault Injection & Tooling Session

- Crash hook `during-copy` added & tested; concurrency stress now 5 rounds.
- PowerShell trust tooling now automatically tested (integration): valid pubkey PASS,
  zero/short key REJECT, digest-only attestation PASS, wrong digest & missing
  attestation REJECT. Cryptographic verification remains BLOCKED (cosign absent).
- RC v4 generated (zip sha256 `B889ADF1…`, unsigned locally); v3 marked stale.
- Level remains **2**; external blockers unchanged.

---

## Addendum — Isolated Clean-Worktree Certification

- Isolated worktree (detached→branch `quand-cert-fc821a4` at the same commit,
  TEMP outside the repo) at `fc821a4`: **full certification 9/9 PASS, exit 0,
  `working_tree_clean=true`, `source_identity=fc821a4…` exactly**, run_id
  `70fbb362-7f47-4a51-afb7-8afe41e85398`; the worktree remained clean after the run.
- Independent verification: a fresh bundle (worktree report + aligned commit identity)
  passed `verify-evidence.ps1 -RequireCleanTree -RequireFull
  -ExpectedCommit fc821a4… -ExpectedBranch quand-cert-fc821a4` (exit 0).
  Branch deviation documented: report branch = quand-cert-fc821a4, not main.
- **Real bug found:** certify.ps1 crashed on a detached HEAD
  (`git branch --show-current` empty → `.Trim()` on null) — also the root cause of the
  historical flaky `certify_quick_produces_valid_report_schema` failure.
  A null-safe fix was applied in the main working tree (not yet committed);
  this certification used the committed pristine script via the branched worktree.
- Decision: **OFFICIAL_LOCAL_EVIDENCE_PASS** (local only; not native GitHub evidence,
  not Level 3). The main worktree & RC v1–v6 are unchanged.

---

## Addendum — Pre-Commit Security Gate Session

- Verifier: the `-RequireCleanTree` parameter is now declared & actually
  runs (previously undeclared); the GitHub
  run/workflow/ref/attempt/sha binding is fixture-tested (valid PASS; wrong → FAIL).
- Harness: BLOCKED no longer exits 0 (both harnesses); ps1/sh stage order
  aligned (a real difference found by the new parity test).
- Historical flake: not reproduced on consecutive runs in this session apart from
  one unnamed failure on the first gates run — ROOT_CAUSE_UNCONFIRMED.
- Level remains **2**; no commits/pushes in this session.

---

## Addendum — Adversarial Verifier Session

- **Critical bug fixed:** the harness returned exit 0 on overall BLOCKED —
  now only PASS exits 0 (FAIL/BLOCKED exit 1, proven by
  temporarily hiding cargo-audit: overall BLOCKED, exit 1).
- The verifier's `-RequireCleanTree` parameter was previously undeclared
  (the check never actually ran) — now declared and
  tested; ExpectedCommit/ExpectedRunId/ExpectedRepository bindings added.
- A ps1/sh stage-order divergence was found by the new parity test and aligned.
- Fixture: nested-dup FAIL, escaped-key FAIL, case-variant FAIL, junction FAIL,
  unicode-in-value PASS, uppercase-commit PASS (normalized).
- Historical transient test failure: not reproduced on 3 full runs in previous sessions
  + this session's certify run (test stage PASS 2×); ROOT_CAUSE_UNCONFIRMED remains.
- Level remains **2**.

---

## Addendum — Full Certification Workflow Session

- The cross-platform workflow now runs the FULL harness (not quick) +
  cargo-audit 0.23.0 / cargo-deny 0.22.3 pinned before the audit stage.
- actionlint 1.7.12 PASS (checksum-verified), YAML PASS, PS parser 0 errors,
  131 local gates PASS. Bash syntax NOT TESTED locally.
- No GitHub run yet (billing lock) — workflow status: CONFIGURED.
- Level remains **2**.

---

## Addendum — Adversarial Verifier Session

- Identity reconciled: HEAD `ec827df` (HEAD==origin, same merge-base,
  no force-push/divergence); `61bf107` is its direct parent —
  the previous "61bf107 is latest" report was merely chronologically behind.
- Evidence verifier hardened: nested/case-insensitive duplicate detection,
  \u escapes in headers rejected, commit format validation (40-hex, case-normalized),
  name/status counts per stage, unknown stages rejected under RequireFull,
  sums: path traversal/reparse components/empty/FormC-case duplicates rejected.
- Fixtures: valid PASS; nested-dup FAIL; escaped-key FAIL; junction FAIL;
  uppercase-commit PASS (normalized). Two initial fixture-construction failures
  proved to be test-harness errors, not verifier errors — then fixed & passing.
- Level remains **2**.

---

## Addendum — Owner Approval Gate Session (no commits)

- Precise change inventory in `docs/release/OWNER_COMMIT_REVIEW.md`
  (staged renames, modified, untracked by category; the SECURITY.md deletion is
  recommended for the owner to restore before committing — owner's decision).
- RC regeneration from a dirty tree: **BLOCKED_OWNER_APPROVAL** (post-commit procedure documented).
- Handoff v3 remains the active bundle; v4 not created (no new information
  qualifying for creation — awaiting commit/clean tree).
- Level remains **2**; freeze status: ENGINEERING_FREEZE_CANDIDATE awaiting the owner's commit.

---

## Addendum — Freeze & Owner Handoff Session

- Canonical crash inventory: **8 hooks / 4 boundaries** (replacing the old 5/6 count).
  Hooks are now compiled out in release (`cfg(debug_assertions)`); a regression test
  proves the release binary ignores crash env vars.
- Certification source identity: the report now includes `working_tree_clean` +
  `source_identity` (`<commit>` or `<commit>-dirty`); the verifier's
  `-RequireCleanTree` rejects dirty reports for official certification
  (proven exit 1 on the current tree). Schema remains v1 (additive fields).
- The RC v1 digest proved to have changed from the historical record → declared BROKEN;
  v2–v6 verified to match their respective records.
- Handoff v3 verified consistent (new run_id); RC regeneration from a
  committed tree: BLOCKED_OWNER_APPROVAL (procedure in OWNER_COMMIT_REVIEW.md).
- **ENGINEERING_FREEZE_CANDIDATE**: local criteria met.
- Level remains **2**.

---

## Addendum — Freeze & Handoff Session

- Freeze integrity audit: the transaction model is consistent with the code
  (2 commit points); canonical crash inventory = 8 hooks / 4 boundaries;
  hooks compiled out in release (cfg debug_assertions + regression test).
- RC v6 digest re-verified matching; **RC v1 declared broken**
  (digest now ≠ the recorded historical one — overwritten at some point; do not use).
- Doctor contract intact (PASS/WARNING/BLOCKED/FAIL; fail-closed exit).
- Real process-kill test PASS (kill during copy; not power-loss).
- The evidence verifier now binds source_commit; bundle v2 verified
  consistent (new run_id `fea3e774…`), tampering & binding mismatches detected.
- **ENGINEERING_FREEZE_CANDIDATE** (local): no open critical defects;
  subsequent source changes only for proven defects/blockers.
- Level remains **2**.

---

## Addendum — Freeze & Handoff Session

- **CRASH_HOOK_INVENTORY canonical**: 8 hooks / 4 boundaries (lock; copy/staging;
  artifact-commit; activation). Hooks are now **compiled out in release**
  (`cfg(debug_assertions)`, no-op stub) + a regression test proves the
  release binary ignores crash env vars.
- **RC v1 identity broken**: the current v1 ZIP digest (`81B168C2…`) ≠ the recorded
  historical one (`897F18C4…`) — overwritten at some point; declared BROKEN, do not use.
  v2–v5 verified to match their documents; **RC v6** is the active RC
  (zip EB5C8A0A…, unsigned). The evidence bundle `dist/external-certification-handoff/`
  verified consistent (fresh run_id, tampering detected by the verifier).
- **ENGINEERING FREEZE CANDIDATE**: local criteria met (tests green,
  transaction model consistent, harness fail-closed & fresh per run, complete handoff).
  Freeze ≠ production-ready; the source changes only for proven defects.
- Level remains **2**.

---

## Addendum — Transaction Boundary Session

- Active-pointer hooks tested: `active-tmp-written` (old version intact) and
  `after-active-rename` (commit at rename, new version validly active).
  Commit point documented; idempotent recovery (a test fix found that
  a lock left by a dead process must indeed be reclaimed — correct behavior).
- Doctor now classifies PASS/WARNING/BLOCKED/FAIL separately:
  empty trust root = BLOCKED (not PASS, not integrity FAIL), exit still
  non-zero; missing PATH = WARNING; corrupt = FAIL. Unsigned RCs diagnosed clearly.
- RC v5 generated (zip `28FE8F6C…`, unsigned locally); v4 marked stale.
- Level remains **2**.

---

## Addendum — Native Certification Session

- Crash injection now covers all hook points (5 points tested);
  concurrency stress 3 rounds PASS.
- Reproducible build: Windows proven (3× identical); a Linux build from this host
  fails at the mingw linker (not ELF evidence) — BLOCKED; macOS BLOCKED.
- `certify.sh`/`certify.ps1` parity statically tested (same stages+fields);
  POSIX execution remains BLOCKED_EXTERNAL_RUNNER.
- RC v3 generated (zip sha256 `56A9BB9F…`, unsigned locally).
- Level remains **2**.

---

## Addendum — Reproducibility, POSIX & Crash Session

- Windows reproducible build **proven** (3 identical builds `CAC22D57…`;
  root cause: PE timestamp+checksum, fixed via `.cargo/config.toml`).
  Linux/macOS: BLOCKED (compile-check only / no target).
- POSIX `certify.sh` written (schema v1 + reproducibility/crash/
  durability/attestation/provenance fields); not yet executed (no local bash).
- Crash injection now tested at all hook points
  (after-staging-verify, after-rename, before-activate); durability:
  file sync + best-effort dir sync (Windows dir no-op, documented).
- RC v2 generated: zip sha256 `FFD3291D…` (unsigned, local).
- Level remains **2**.

---

## Addendum — Native Certification Session

- `verify-attestation.ps1` upgraded to 4-layer classification
  (PASS_DIGEST_ONLY proven; PASS_CRYPTOGRAPHICALLY_VERIFIED impossible
  without cosign — BLOCKED path tested).
- New regression test: reinstalling the same version rejected, active unchanged.
- New documents: gap analysis, ceremony runbook (docs/security/), signing &
  distribution readiness, release execution runbook, readiness report.
- Environment still without Docker/WSL distro/gh/cosign → Level 3+ BLOCKED.

---

## Addendum — External Certification Session (Level 2 remains)

- Threat environment verified: no Docker, no WSL distro, no `gh` — Linux/macOS
  native E2E and GitHub execution remain **BLOCKED** (infrastructure absent),
  not simulated-as-passed.
- New: `cross-platform-certification.yml` (UNEXECUTED), `scripts/package-sdk.sh`
  (POSIX mirror, unexecuted locally — no bash on this host), `scripts/verify-artifact.ps1` (VERIFIED on RC zip).
- Bug found & fixed: packager relative-OutDir checksum corruption; regression
  integration test `packager_relative_outdir_produces_installable_sdk` (Windows).
- RC regenerated: zip sha256 `897F18C4…`, 3,439,875 B (see FINAL_RELEASE_CANDIDATE_REPORT).
- Level remains **2 — Locally Verified**; no level raised without external evidence.
