# Staging CSPRNG Hardening Report

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
Readiness: **Level 2 — Locally Verified** (unchanged). No staging/commit/push performed.

## RNG source and dependency decision

- `getrandom 0.4.4` was **already in the dependency graph** transitively via
  `ml-kem = { features = ["getrandom"] }` (verified in `Cargo.lock` before the
  change). It is now also declared directly:
  `getrandom = "0.4"` in `[dependencies]` — no new crates enter the graph;
  `Cargo.lock` changes by exactly one dependency edge (`quand → getrandom`),
  resolved to the already-locked 0.4.4. No features added beyond defaults.
- Why this option: it is the standard Rust OS-RNG interface (BCryptGenRandom
  on Windows, `getrandom(2)`/urandom fallback on Linux, SecRandom/getentropy
  on macOS). The std library exposes no CSPRNG API. `rand` would add a larger
  surface for no benefit here; `rand_core` alone provides no OS source.
- MSRV/toolchain: project edition 2021 on current nightly/stable toolchains;
  getrandom 0.4 is compatible. Linux cross-compile check passes
  (`cargo check --target x86_64-unknown-linux-gnu`, compile evidence only).

## Token generation design

- `staging_token()` fills 16 bytes (128 bits) via `getrandom::fill` and
  hex-encodes to 32 lowercase chars — fresh OS randomness per call, incl.
  per retry inside `create_staging_dir`.
- The time/PID/counter SHA-256 derivation (and its static counter) are
  **removed entirely**; no predictable fallback path remains.
- Testable core `staging_token_from(fill)` isolates the entropy source so
  failure injection needs no host-RNG manipulation.

## Failure behavior (fail-closed)

Any RNG error propagates as `OS randomness unavailable; refusing to create
staging directory (fail-closed): …` and **no directory is created** — there
is no degraded mode. Exclusive `create_dir` creation, owned-only cleanup,
lock fencing, and stale-cleanup narrowing from the F1 implementation are
unchanged.

## Tests added (all in `installer.rs` unit tests)

- `staging_token_is_128bit_hex_and_varies` — length/encoding + successive
  tokens differ (statistical sanity only; not a proof of cryptographic quality).
- `staging_token_encoding_from_fixed_bytes` — deterministic encoding check
  via injected fill (ab×16).
- `staging_token_fails_closed_when_rng_fails` — injected failure → Err with
  fail-closed message and underlying cause preserved.
- `staging_tokens_unique_under_concurrency` — 8 threads × 16 tokens, all
  128 distinct.

## Commands and actual results (admission workspace)

- `cargo fmt --all` (one pass) then `cargo fmt --all -- --check` → 0
- `cargo clippy --workspace --all-targets -- -D warnings` → 0
- `cargo test --bin quand installer` → 19 passed (15 prior + 4 new)
- `cargo test --workspace --no-fail-fast` → **64 unit + 89 integration PASS**
- `cargo audit` → 0 · `cargo deny check` → 0 · licenses ok
- `cargo check --target x86_64-unknown-linux-gnu` → 0 (compile-check only)
- SBOM regenerated: component set identical (138); sole diff vs previous
  admission SBOM is the new direct edge `quand → getrandom@0.4.4`;
  structural `--validate` PASS. Official CycloneDX schema validation still
  NOT_TESTED (no validator available; nothing downloaded).

## Regression history during implementation

First full-suite run after the change exposed two pre-existing integration
tests failing (`sdk_install_from_zip_offline`,
`sdk_install_from_url_local_server`): exclusive `create_dir` failed when the
QUAND_HOME root did not exist yet. Fixed by creating the install root first
(`create_dir_all(root)` — the trusted per-user root, not a staging path),
after which targeted and full suites pass. Also fixed in passing: clippy
unused-mut in the new extraction loop and one flaky pid-substring assertion
in the new uniqueness test (removed; uniqueness property retained).

## Platform compatibility

Token generation uses getrandom's platform backends (Windows/Linux/macOS
supported upstream). Locally executed: Windows only. POSIX execution and
macOS remain NOT TESTED pending native CI; no claim is made from the Linux
compile-check.

## Dependency changes

- `Cargo.toml`: +1 line (`getrandom = "0.4"`).
- `Cargo.lock`: +1 line (quand → getrandom edge; version already locked).
- No other dependency, feature, or version changes.

## Remaining limitations

- Token unpredictability now rests on the OS CSPRNG (by design); local
  same-user race windows during extraction remain part of the documented
  trust model.
- Trust-metadata not-before observation from the independent review is
  unchanged and out of scope here (no schema change made).
- GitHub Actions still blocked by billing; native POSIX/PS7 validation pending.

## Trust metadata observation (carried, unchanged)

`TrustMetadata` has `expires_at` but no not-before field; future-dated
metadata still requires a valid root signature and is bounded by expiry and
`metadata_version` anti-rollback. No correction was made in this task.
