# Controlled Admission Execution Report

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
Status: **CONTROLLED_ADMISSION_EXECUTION_READY** (execution prepared & verified;
NO staging/commit/push performed — awaiting separate Git authorization).
Readiness: **Level 2 — Locally Verified**.

## 1. Repository identity and baseline

`D:\quand-admission-work`, branch `main`, HEAD = `origin/main` =
`8aa0be5…` = ls-remote `main`. Remote URL unchanged
(`https://github.com/dani12po/Quand-Script.git`).

## 2. Inventory before and after

Before: modified tracked 3 (`installer.rs`, `Cargo.toml`, `Cargo.lock`),
staged 0, untracked 7 (admission reports), deleted 0.
After: modified tracked **4** (+ `SHA256SUMS` regenerated), staged **0**,
untracked **8** (+ this report), deleted **0**.
Snapshot hashes of all 10 admission files were recorded before editing
(`D:\quand-admission-pre-sanitize.json`, outside the repo).

## 3. Sanitizations performed (exactly two)

1. `docs/production/FINAL_SECURITY_HARDENING_ADMISSION_AUDIT.md:9` —
   `D:\quand-admission-work` → `<LOCAL_SCRATCH_PATH>`
   (before `58a2bce8…`, after `58756b50…`).
2. `docs/production/INSTALLER_SECURITY_HARDENING_REPORT.md:83` —
   `D:\quand-hardening-test-log*.txt` → `<LOCAL_SCRATCH_PATH>/quand-hardening-test-log*.txt`
   (before `ec68e162…`, after `e9428dca…`).

Both were genuine local scratch-path references; no other content, hash,
verdict, or claim in either file was altered. The other 8 admission files
are byte-identical to their pre-execution snapshot hashes.

## 4. Admission set (10 files)

Modified tracked: `crates/quand/src/installer.rs`, `Cargo.toml`, `Cargo.lock`.
Reports: `INSTALLER_SECURITY_REMEDIATION_DESIGN.md`,
`INSTALLER_SECURITY_HARDENING_REPORT.md`,
`INSTALLER_HARDENING_INDEPENDENT_REVIEW.md`,
`STAGING_CSPRNG_HARDENING_REPORT.md`,
`FINAL_SECURITY_HARDENING_ADMISSION_AUDIT.md` (sanitized),
`CI_BILLING_RECOVERY_READINESS.md`, `LOCAL_QUALITY_ASSURANCE_AUDIT.md`.

## 5. SHA256SUMS regeneration

- Regenerated with the established canonical generator (LF-normalized text
  hashing, alphabetical, self-excluded) **after** sanitization.
- Final file SHA-256: `E1FA04103A48F05833A13CF680DB618D75A6B5C7B10E311AB6D2819EAEE2088A`
- Entries: **260** = previous 253 + 7 admission reports; changed vs preview
  expectation: the 2 sanitized reports carry new hashes (expected), all
  other entries as previewed (added 7 / changed 3 source files +
  2 sanitized reports / removed 0 / unchanged 250 of the original set).
- Verification: Python hashlib **OK (260)** · PowerShell independent
  **0 mismatches** · clean-copy verify **OK** · CI checksum step from
  `ci.yml` on the clean copy **exit 0**.
- This execution report was created **after** regeneration and is therefore
  **not covered** by the regenerated manifest (canonical timing rule: sums
  cover the stabilized admission set at generation time). Including it
  requires one more regeneration cycle at staging time — flagged here
  explicitly rather than silently absorbed.

## 6. Secret/path scan

Admission set scanned: no private keys, tokens, passwords, credentials,
username-bearing local paths, or binary/RC artifacts. The two sanitized
scratch-path references are the only local-path disclosures that existed;
both are now `<LOCAL_SCRATCH_PATH>`.

## 7. Test evidence (actual, this execution)

- `git diff --check` → 0
- `cargo fmt --all -- --check` → 0
- `cargo metadata --locked` → 0
- `cargo test --bin quand installer` → **19 passed** (incl. 4 CSPRNG tests)
- Prior full-suite evidence stands for unchanged code (64+89 PASS in the
  hardening phases); not rerun in full here because this execution changed
  only documentation text inside two reports plus the manifest. No test was
  altered, skipped, or weakened.

## 8. Diff summary

vs HEAD: `Cargo.lock` +1, `Cargo.toml` +1, `installer.rs` (F1/F2/CSPRNG
hardening from prior approved phases), `SHA256SUMS` regenerated; 7 admission
reports untracked; this report untracked. LICENSE, migration manifest/sums,
and all other files unchanged.

## 9. Residual risks

GitHub billing still blocks CI execution (no native evidence); POSIX/PS7
runtime unproven; power-loss durability unproven; historical transient
failure unresolved; this execution report itself is outside the current
checksum coverage (see §5) until a staging-round regeneration.

## 10. Readiness

**Level 2 — Locally Verified.** No level elevation claimed.

## 11. Explicit statement

**No staging, commit, push, tag, release, or workflow dispatch was performed
in this execution.** Admission workspace HEAD, remote, LICENSE, frozen
migration bundle, and old repository are unchanged. Awaiting separate owner
authorization for staging and commit.
