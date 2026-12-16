# Final Security Hardening Admission Audit

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
Verdict: **ADMISSION_APPROVED_WITH_LIMITATIONS** (limitations in §Residual).
Readiness remains **Level 2 — Locally Verified** (approval ≠ production readiness).

## Repository identity

Root `<LOCAL_SCRATCH_PATH>`, branch `main`, HEAD = `origin/main` =
ls-remote `8aa0be5…`; remote `https://github.com/dani12po/Quand-Script.git`
unchanged. No tags. Worktree inventory: modified tracked **3**
(`installer.rs`, `Cargo.toml`, `Cargo.lock`), staged **0**, deleted **0**,
untracked **7** reports (5 prior + hardening report + this audit).
Frozen bundle untouched (manifest `D4CAC468…`); old repo untouched.

## File diff summary (vs HEAD 8aa0be5)

`git diff --stat`: 3 files, +384/−29.
- `crates/quand/src/installer.rs` — F2 bounded streaming (new
  `install_from_zip_limited`, `MAX_ZIP_TOTAL`), F1 GUID exclusive staging
  (3 sites), CSPRNG token (`staging_token_from` + `getrandom::fill`), owned
  cleanup + narrowed stale cleanup, 5 new unit tests, 2 small fixes found
  during implementation (root creation, unused-mut/flaky assert).
- `Cargo.toml` — +1 line (`getrandom = "0.4"` direct dependency).
- `Cargo.lock` — +1 line (quand→getrandom edge only).
- No public API changes; no other files changed. Diff inspected in full;
  no secrets, tokens, local paths, debug leftovers, or unrelated churn.
  `git diff --check` exit 0.

## F1 verdict — staging security: CONFIRMED SAFE (with stated limits)

All three sites (`.zipstage-`, `.urlstage-`, `.staging-{version}`) now use
`create_staging_dir`: fresh token per attempt **and per retry**, exclusive
`create_dir`, fail-closed after 16 collisions, **zero pre-delete** anywhere
(greppable). Cleanup is `remove_owned_dir` (refuses symlink/reparse tops)
for attempt-owned paths; `cleanup_stale_staging` only removes real
directories (DirEntry file_type, no follow) under the installer lock.
Junction target survival proven (unit test + earlier probe). Lock fencing
unchanged and still asserted at activation (`assert_held`).

## F2 verdict — bounded ZIP streaming: CONFIRMED SAFE

Per-entry cap `min(declared, remaining)`, read capped at `cap+1`
(`saturating_add`, no overflow), `io::copy` streaming to staging (no
whole-entry allocation), declared-vs-actual equality enforced, aggregate
accounted in **actual** bytes with `checked_add`/`checked_sub`, entry cap
10,000, CRC validated via reader EOF on success path, zero-byte entries
valid, directory entries skipped without accounting, partial files removed
with the staging tree on every error. Black-box probes this phase and last:
lying header → size-limit rejection; declared aggregate >1 GiB → pre-check
rejection; corrupt deflate → rejection; all exit 1 with **0 leftovers**.
Residual (separate, Low): CLI `--from-zip` reads the local file fully into
memory before calling the installer — bounded by the user's own file, not
by F2; recommend a future file-streaming call-site change.

## CSPRNG verdict: CONFIRMED SAFE (design), with platform limits

`staging_token` draws 16 bytes (128-bit) from `getrandom::fill` (OS CSPRNG:
BCryptGenRandom / getrandom(2) / SecRandom). No time/PID/counter/PRNG/custom
entropy remains (counter/static removed; grep-clean). RNG failure propagates
as Err and **no directory is created** — no fallback exists; the test
abstraction (`staging_token_from`) is private and only the production path
wires `getrandom::fill`. Tokens are never logged (only as path components in
operator-visible error paths). Token buffer is fresh per call; no reuse.

Distinguished properties: collision resistance (128-bit space) ✓;
unpredictability (OS CSPRNG, 128-bit) ✓ now cryptographic; filesystem
ownership (exclusive create + owned cleanup) ✓; TOCTOU resistance partial
(same-user race inside an owned staging dir remains within the documented
per-user trust model).

## Dependency / SBOM verdict

- `getrandom 0.4.4` was already locked transitively (via `ml-kem`); direct
  declaration adds **zero new crates** (graph: 138 packages, no duplicate
  name+version, single getrandom version). Claim verified against
  `cargo metadata`, not assumed.
- SBOM regenerated twice: byte-identical hash (`B210B885…137B9`), components
  identical to prior admission SBOM except the single new direct edge
  `quand → getrandom@0.4.4`; 138 components; structural `--validate` PASS.
  **OFFICIAL_SCHEMA_VALIDATION_NOT_TESTED** (no official validator available;
  nothing downloaded).
- `cargo audit` 0 · `cargo deny check` 0 · licenses ok.

## Test evidence (reproduced this audit)

`cargo fmt --all -- --check` 0 · clippy `-D warnings` 0 ·
**64 unit + 89 integration PASS** (targeted installer 19 unit incl. 4 new
CSPRNG tests + junction; SDK-from-zip/URL integration PASS after root-create
fix) · Linux target compile-check 0 (**compile evidence only**).
Counts reconcile with prior reports (60→64 unit from +4 CSPRNG tests).

## Security regression verdict

No regressions found: rollback/crash-recovery suite, lock fencing,
concurrent install serialization, URL-install local-server E2E, trust
verification (tamper/expiry/revocation/downgrade), ZIP traversal/symlink/
duplicate protections, and SDK packaging all pass. Trust metadata still has
no not-before field (`expires_at` only, root signature + metadata_version
anti-rollback bound the risk) — recorded, unchanged by design scope.

## SHA256SUMS policy finding (§9)

The committed `SHA256SUMS` (in HEAD tree) **no longer matches the worktree**
for the 3 hardening-modified files plus new untracked reports — expected and
correct at this stage: sums are regenerated at admission, after approval, over
the exact final inventory. Not regenerated here (read-only audit; owner
approval + restaging is a separate step per the established procedure).

## Residual risks & limitations

Local same-user races inside owned staging (documented trust model); CLI
whole-file read for local ZIPs (above); POSIX/macOS/PS7/Bash execution
unproven (compile/static only); power-loss durability unproven; metadata
not-before absent (schema-v2 candidate); historical transient failure
unresolved. None blocks admission of this hardening diff.

## Production readiness

**Level 2 — Locally Verified.** No level elevation is claimed or implied by
this approval. External blockers unchanged: GitHub billing (CI never
executed), production trust ceremony, official endpoint.

## Admission recommendation

Approve the 3-file hardening diff (`installer.rs`, `Cargo.toml`,
`Cargo.lock`) for admission, with the limitations above accepted explicitly.
Suggested sequence: owner approval of this audit → regenerate `SHA256SUMS`
over the final admission inventory → explicit staging of the 3 files +
sums + this report → commit gate. No commit/push is authorized by this audit.
