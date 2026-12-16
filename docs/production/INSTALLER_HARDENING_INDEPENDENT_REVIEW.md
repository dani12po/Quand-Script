# Installer Hardening — Independent Review

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
Verdict: **HARDENING_APPROVED_WITH_LIMITATIONS** (see §Findings).
Read-only review: no production code, tests, workflows, or dependencies changed;
no staging/commit/push performed. Readiness remains **Level 2**.

## Diff integrity

- HEAD/origin/ls-remote all `8aa0be5…`; branch `main`.
- `git diff` vs HEAD: exactly **1 tracked file** — `crates/quand/src/installer.rs`
  (+332/−29). `Cargo.toml`/`Cargo.lock` unchanged (no new dependencies).
- Public API unchanged: `install_from_zip_bytes`, `install_from_url`,
  `install_from`, `cleanup_stale_staging` signatures preserved; the limited
  variant is private (`install_from_zip_limited`, `pub(crate)` const).
- Untracked evidence preserved: prior audit reports untouched.

## F2 review — bounded streaming extraction

Exact bounds in current code (`installer.rs`, zip section):
entry count ≤ 10,000 (checked on `archive.len()` before staging);
declared aggregate pre-checked with `checked_add`;
per-entry effective cap = `min(declared, remaining_budget)`, read via
`take(cap + 1)` (saturating, no overflow), `io::copy` to the staging file —
no allocation proportional to entry size. Actual bytes written are compared
to declared (mismatch = hard error, which also catches truncated streams),
aggregate accounting uses **actual** bytes (`checked_add`), first byte past
budget errors immediately, write/read errors propagate, and the staging tree
is removed on every failure path. CRC is still validated by the zip reader
on the success path (copy reads to EOF). Zero-byte entries: `take(1)` copies
0 bytes and passes the equality check. Directory entries are skipped before
accounting; parent directories are created only from validated relative
paths. Short reads are handled by `io::copy` semantics.

Black-box evidence (fresh QUAND_HOME per case, release binary):
- Lying header (declared 10, actual 1,000,000): rejected —
  *"File is larger than its declared uncompressed size"* (zip-rs cap) — exit 1,
  0 staging leftovers.
- Aggregate declared 1.2 GB (patched headers, tiny payload): rejected by our
  pre-check *"ZIP uncompressed total exceeds limit"* — exit 1, 0 leftovers.
- Corrupted deflate stream: rejected *"corrupt deflate stream"* — exit 1,
  0 leftovers.
- Valid archives incl. zero-byte entries: covered by unit tests + the full
  suite (89 integration incl. ZIP offline/url installs).

Residual observations (not blockers):
- CLI layer (`main.rs` `--from-zip`) reads the whole local ZIP file into
  memory before the installer is called; a multi-GB local file therefore
  allocates at the CLI layer regardless of F2. Network installs are already
  bounded (512 MiB download cap). Recommended future hardening: pass
  `ZipArchive::new(File)` to stream from disk.
- Enforcement for a *truthfully declared* ≤1 GiB payload still allocates a
  fixed copy buffer only (streaming), so memory is bounded; disk usage is
  bounded by the same aggregate accounting now driven by actual bytes.

**F2 classification: CONFIRMED SAFE** for memory bounds on pinned zip 9.9.0,
with the CLI-layer local-file read noted as a separate Low residual.

## F1 review — exclusive GUID staging

Sites verified in source: zip stage, URL stage, transactional
`.staging-{token}-{version}`. Creation is `create_dir` (exclusive) with
retry on collision (16 attempts, then fail-closed error); no pre-delete
remains at any site (greppable: pid-named staging constructions gone).
Cleanup (`remove_owned_dir`) refuses symlink/reparse tops; stale cleanup
only removes real directories (DirEntry file_type, no follow) under the
installer lock; transactional path keeps lock fencing assertions.

Token analysis (distinguished properties):
- **Collision resistance: strong** — 128-bit truncated SHA-256 output;
  accidental collisions negligible.
- **Cryptographic unpredictability: NOT claimed** — inputs are system-time
  nanoseconds, pid (observable), and a per-process counter starting at 0.
  A same-host observer who knows the launch window faces a large but
  structured search space (time resolution dominates); targeted pre-planting
  of the exact next token is impractical, blanket pre-planting more so.
  Impact of a successful plant is also blunted: exclusive creation refuses
  the occupied path and retries with a fresh token.
- **Filesystem ownership: strong** — exclusive creation + owned-only cleanup
  means one attempt cannot delete another's directory through the new paths;
  verified by the junction unit test and the `remove_dir_all` probe
  (junction target contents survive).
- **TOCTOU resistance: partial** — a same-user attacker racing inside the
  owned staging dir during extraction remains in the trusted-user model;
  the installer lock + checksum re-verification bound the impact.

Black-box concurrency evidence: two parallel installs into one fresh
QUAND_HOME → exactly one succeeds, the other fails cleanly
(already-installed), exactly one version present, **0 staging leftovers**.

**F1 classification: PARTIALLY SAFE** — materially hardened (predictable
pid names and pre-deletion eliminated; ownership/exclusivity correct), with
the token's non-CSPRNG nature and POSIX symlink semantics (library-derived,
not natively executed here) as documented limitations. Safest future upgrade
path without new dependencies: read OS randomness (`/dev/urandom` on Unix;
BCryptGenRandom via FFI on Windows) or promote the already-transitive
`getrandom` crate (present via `ml-kem`) to a direct dependency — either is
a separate authorized change, not done here.

## Regression gates (this review)

fmt 0 · clippy 0 · test **60 unit + 89 integration PASS** ·
`cargo audit` 0 · `cargo deny check` 0 · licenses ok · `git diff --check` 0.
POSIX paths compile-checked in a prior phase (Linux target); no macOS/PS7/
Bash execution claimed. SBOM regenerated in the prior phase is unchanged by
this review (no dependency/metadata changes) and structurally validated then.

## Trust metadata observation (carried)

Metadata has `expires_at` but no not-before field; acceptance of future-dated
metadata still requires a valid root signature and is bounded by expiry +
metadata_version anti-rollback. Recorded in the hardening report; no change
made here (schema decision belongs to a future owner-approved revision).

## Admission recommendation

The hardening is **safe to admit to the main repository** as a working-tree
change set (single file `installer.rs` + its tests), with the limitations
above explicitly accepted: token is collision-resistant but not CSPRNG,
POSIX execution unproven until CI, CLI-layer whole-file ZIP read remains for
local files, and metadata not-before is a future schema question. No
production-readiness claim is made or implied.
