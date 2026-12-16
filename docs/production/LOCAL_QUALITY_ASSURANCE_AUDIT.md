# Local Quality Assurance Audit

Date: 2026-12-16 · Baseline `8aa0be574c1596a17d627a18275ea486a035cbfbd0cb6245b7b001119f2d9a0e`
(previously committed initial source commit on the new repository).
Readiness: **Level 2 — Locally Verified**. External CI: `CI_STILL_BILLING_BLOCKED`.
This audit changed no source files; this report is its only new file (untracked).

## Baseline identity

- Admission HEAD `8aa0be5…` == `origin/main` == GitHub `main` (ls-remote verified).
- Working tree: clean except this untracked report (and gitignored `target/`).
- Frozen migration bundle untouched (manifest hash `D4CAC468…` re-verified);
  old repository untouched (`c5b0e8f…`, 10 modified/44 untracked as before).

## Toolchain inventory (actual host)

| Tool | Version / availability |
|---|---|
| rustc | `1.100.0-nightly (0dfb098f3 2026-08-31)` |
| cargo | `1.100.0-nightly (e8cb624d5 2026-08-22)` |
| Host target | `x86_64-pc-windows-gnu` |
| Installed targets | `x86_64-pc-windows-gnu`, `x86_64-unknown-linux-gnu`, `wasm32-unknown-unknown`, `wasm32v1-none` |
| Python | 3.12.7 |
| PowerShell | Desktop 5.1.26100.10248 (PS7 **absent**) |
| Bash / WSL / Docker / Podman | absent / 0 distros / absent / absent |

## Test coverage map (measured by test enumeration, no invented percentages)

Unit tests (55, in-crate): lexer 7, parser 5, checker 8, IR verifier 7,
diagnostics 4, extension policy 4, installer 10, trust 9, pq (ML-KEM) 1.
Integration tests (89, `tests/cli.rs`) include, by area:

1. Lexer — unit (spans, invalid escapes/tabs, overlong lines, unicode).
2. Parser — unit (precedence, params/returns, nesting); integration
   (`invalid_syntax_is_rejected_with_location`, malformed-corpus fuzz-lite).
3. Type checking — unit (E002/E003/E008, shadowing, unreachable) +
   integration (mismatch/unknown/missing-return rejection).
4. Lowering — IR verifier unit tests; differential interpreter-vs-IR tests.
5. Interpreter/runtime — integration (arithmetic, recursion/scope, while,
   lists, Option/Result/match, conversions, differential property test).
6. Native backend — differential runs across `""|irinterp|native`,
   `native_rejects_unsupported_features_explicitly`,
   `build_native_executable_and_cache_separation` (subset only, by design).
7. SDK — `sdk_install_from_url_local_server` (loopback HTTP fixture),
   sdk verify/list/use flows.
8. Package & installer — install/list/use/uninstall, reinstall, doctor
   classifications, stale-staging cleanup, crash-injection recovery suite.
9. Trust/signature — tamper/malformed/unknown-key/expired/revoked/downgrade
   rejections, rotation, delegation windows, empty production ring lock.
10. Transactional update/rollback — crash-point injections (after-rename etc.),
    lock fencing (`lock_fencing_detects_reclaim`), recovery to previous active.
11. ZIP security — duplicate/case-colliding entries, traversal versions,
    symlink rejection, size/entry limits (see findings).
12. Network enforcement — URL policy (HTTPS, loopback HTTP only), bounded
    downloads, signed-metadata-before-artifact ordering; local-server E2E exists.
13. CLI/errors — help surface, bare install/update fail-closed, env endpoint
    honor test, certify harness (13 tests: quarantine, locks, interruption,
    workspaces, parity), packager relative-OutDir regression.

12. Nothing in this map is a measured coverage % — no coverage tool was run.

## Security review (findings by severity)

- **F1 (Low) Predictable installer staging directories.**
  `installer.rs` uses `.zipstage-{pid}` / `.urlstage-{pid}` inside the install
  root and pre-deletes via `remove_dir_all`. A pre-planted symlink at the
  predicted path could redirect extraction writes. *Exploitability:* requires
  local write access to the victim's QUAND_HOME and pid prediction; impact is
  confined to that user's dirs. *Fix direction (future, authorized task):*
  exclusive `create_dir` without pre-delete (fail if exists), GUID suffix —
  mirroring the certify workspace pattern.
- **F2 (Low–Medium) ZIP per-entry decompression bound trusts header sizes.**
  Total/entry limits are checked from central-directory `entry.size()` before
  `read_to_end` into an unbounded `Vec`; a crafted archive whose headers
  understate real decompressed size could expand beyond the 1 GiB accounting
  in memory (process-local DoS on the installing user's machine; no escape
  from staging has been identified). *Fix direction:* capped reader
  (`take(limit+1)`) per entry verified against declared size.
- **No findings (verified sound):** path traversal (`validate_rel_path`
  Normal-components-only + `validate_version` charset), symlink entries
  rejected, case-insensitive duplicate detection on Windows/macOS, trust
  pipeline ordering (signature before freshness fields are trusted; expiry,
  not-yet-valid, sequence floor, size, revocation, delegation windows all
  enforced), URL policy (HTTPS or loopback only, TLS never disabled, size
  caps), lock fencing + stale-lock reclamation tests, secret scan of the
  staged tree (clean), production root empty and fail-closed.

## Cross-platform evidence matrix

| Capability | Windows (PS5.1) | Linux | macOS | PS7 | Bash |
|---|---|---|---|---|---|
| Build + full tests | **Native tested** | compile-check only (`cargo check --target x86_64-unknown-linux-gnu` exit 0) | not tested | — | — |
| Installer install/rollback/uninstall | Native tested | not tested | not tested | — | — |
| Certify harness | Native tested (13 tests) | static only | static only | NOT TESTED | NOT TESTED |
| Atomic rename / locking | Native tested (process-kill) | static only | static only | — | — |
| Power-loss durability | **NOT TESTED** (any OS) | NOT TESTED | NOT TESTED | — | — |

Cross-compilation success is recorded as compile evidence only, never as
native E2E pass.

## Gates executed this audit (admission)

`cargo fmt --all -- --check` 0 · `cargo clippy --all-targets -D warnings` 0 ·
`cargo test --workspace` **55+89 PASS** exit 0 · `cargo audit` 0 ·
`cargo deny check` 0 · `cargo deny check licenses` ok ·
`cargo check --target x86_64-unknown-linux-gnu` 0 (compile-only).

## Findings summary & recommended next actions

1. F1/F2 above — small, well-scoped hardening fixes for a future authorized
   implementation task (exclusive staging creation; capped ZIP reads).
2. Native CI remains the single largest evidence gap (billing) — procedure
   ready in `CI_BILLING_RECOVERY_READINESS.md`.
3. PS7/Bash runtime validation when a host provides them.
4. Historical transient failure remains unresolved (name never recorded);
   serial+parallel full runs pass repeatedly — keep `--no-fail-fast` logs.
5. Power-loss durability: design decision (fsync scope) before any claim.

## Explicit blocker & readiness

GitHub billing lock: **CI_STILL_BILLING_BLOCKED** — no native Linux/macOS/PS7/
Bash evidence exists or is claimed. **Level 2 — Locally Verified** stands.
