# Installer Security Hardening Report (F2 + F1)

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
Design basis: `INSTALLER_SECURITY_REMEDIATION_DESIGN.md`.
Status: implemented and locally verified in the admission workspace only.
**No commit, push, staging, tag, release, or dispatch performed.**
Readiness remains **Level 2 — Locally Verified**.

## Baseline identity

Admission HEAD/branch/origin verified at `8aa0be5…`/`main` before edits;
only untracked items were the two prior audit reports. Frozen bundle and old
repository untouched (bundle manifest hash unchanged `D4CAC468…`).

## F2 — Bounded ZIP extraction (implemented)

`install_from_zip_bytes` now delegates to `install_from_zip_limited(bytes, root, max_total)`
(public wrapper pins 1 GiB). Changes in `crates/quand/src/installer.rs`:

- Declared-aggregate pre-check retained (cheap early reject, `checked_add`).
- Extraction streams to staging files: each entry is copied through
  `take(min(declared, remaining_budget) + 1)` — memory is a fixed copy buffer,
  never a whole-entry `Vec`. A write past the cap, a declared/actual size
  mismatch, or aggregate actual overflow is a hard error; zero-byte entries
  pass. CRC validation still runs through the reader to EOF.
- Enforcement no longer relies on zip-rs defaults: `zip 9.9.0` default reader
  caps at declared size (proven empirically pre-implementation), and our
  explicit `take` + actual-byte accounting bounds reads independently of
  library semantics across versions.
- Traversal, symlink-entry, duplicate/case-collision, entry-count (10,000),
  and transactional semantics unchanged; staging cleanup runs on all paths.

## F1 — Secure staging directories (implemented)

- New `staging_token()` (SHA-256 over time-nanos, pid, atomic counter —
  existing `sha2` dependency, no new crates) and `create_staging_dir()`
  using exclusive `create_dir` with retry-on-collision; install root is
  created first when missing (fresh QUAND_HOME), which fixed two regressions
  the first implementation draft caused in existing integration tests.
- All three sites migrated: `.zipstage-{token}`, `.urlstage-{token}`,
  `.staging-{token}-{version}` (transactional; `.staging-` prefix retained
  for stale-cleanup compatibility). **No pre-delete anywhere** — existing
  paths fail `create_dir` and are retried/refused, never removed.
- `remove_owned_dir()`: refuses symlinks/reparse points, removes only real
  directories/files it can stat as non-links.
- `cleanup_stale_staging`: only real directories (`DirEntry::file_type`
  is_dir && !is_symlink) pass to owned removal; symlinks/junctions are left
  untouched even under the installer lock. Lock fencing unchanged.

## Trust metadata observation (Phase 3, no change made)

`TrustMetadata` (`trust.rs:404-407`) defines `expires_at` but **no
`published_at`/not-before field** (unlike release manifests, which check both
`published_at` and `expires_at` at `:364-375`). Future-dated metadata is
therefore accepted until expiry — but it must still carry a valid root
signature and is bounded by `metadata_version` anti-rollback in the installer,
so the practical attack requires root-key compromise or client clock
manipulation. Assessment: **no narrowly-scoped correction justified inside
F1/F2**; adding a not-before field is a schema-v2 decision for a separate
owner-approved change. Trust behavior unchanged by this task.

## Regression tests added (observable properties)

Unit (`installer.rs`): valid ZIP incl. zero-byte entry installs + no stage
leftovers; lying-header ZIP (central-directory size patched to 10 over
100,000 actual bytes) rejected + cleaned; small-limit aggregate/per-entry
rejection with cleanup; staging dirs unique/exclusive with own-cleanup only;
junction refusal in owned cleanup + stale cleanup (Windows cfg).
Pre-existing suites retained: traversal, symlink, duplicate/case-collision,
crash/rollback, lock fencing, trust, certify — all passing (below).
One new test assertion (pid-substring) proved flaky by construction and was
removed before final runs; uniqueness/exclusivity assertions remain.

## Commands and actual results (admission)

- `cargo fmt --all -- --check` → 0 (after one fmt pass on new test code)
- `cargo clippy --workspace --all-targets -- -D warnings` → 0
  (initial run exposed 2 errors in new code — unused helper, unneeded `mut` —
  fixed; re-run 0)
- `cargo test --workspace --no-fail-fast` → **60 unit + 89 integration PASS, exit 0**
  (first run: 2 regressions in `sdk_install_from_*` from missing-root staging
  creation — root-caused, fixed via root creation, targeted reruns PASS,
  then full suite PASS; logs `<LOCAL_SCRATCH_PATH>/quand-hardening-test-log*.txt`)
- `cargo audit` → 0 · `cargo deny check` → 0 · `cargo deny check licenses` → ok
- SBOM: regenerated → hash-identical to prior admission SBOM (metadata
  unchanged by this task); structural `--validate` PASS (138 components).
  OFFICIAL_SCHEMA_VALIDATION_NOT_TESTED (unchanged).

## Compatibility considerations

No public API changes (`install_from_zip_bytes` signature/behavior preserved
for valid archives; error strings for oversize now also fire from the
streaming layer). Staging names change shape only (prefixes preserved).
POSIX behavior: same code paths compile (Linux compile-check was run in the
prior audit; POSIX-specific reparse/symlink semantics remain library-derived,
not natively executed). Windows junction refusal proven by unit test.

## Full list of modified/new files (this task)

- Modified: `crates/quand/src/installer.rs` (+332/−29 vs frozen bundle:
  helpers, streaming extraction, three staging sites, cleanup narrowing,
  5 new unit tests).
- New: this report (`docs/production/INSTALLER_SECURITY_HARDENING_REPORT.md`, untracked).
- Nothing else changed; no dependencies added (Cargo.toml/lock untouched).

## Remaining security risks

Predictable-name class eliminated for staging; residual local-attacker
windows are the inherent same-user install-root trust boundary (documented
in the design). ZIP defense now independent of library defaults. Trust
metadata not-before gap noted above (schema decision). Power-loss durability,
Bash/PS7 runtime, and native CI remain unproven (external blockers).

## Readiness assessment

**Level 2 — Locally Verified** (unchanged). F2/F1 acceptance criteria from the
design are met on the local Windows host: bounded streaming extraction with
actual-byte accounting, exclusive unpredictable staging with no pre-deletion,
owned-only cleanup, and all pre-existing transactional/trust regressions
passing. Awaiting separate owner authorization before any staging/commit.
