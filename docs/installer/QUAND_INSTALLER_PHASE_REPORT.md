# QUAND Universal Installer — Phase Report

Date: 2026-12-15 · Status: **PARTIALLY COMPLETE** (offline core IMPLEMENTED; network/signature/platform-matrix PLANNED/BLOCKED)

## 1. Repository baseline
HEAD `ecc9386`, branch `main`, 53 working-tree entries (Phase 02–04 + SDK-01
not yet committed) — all preserved. The local `SECURITY.md` was not touched.

## 2. Previous SDK audit
SDK-01: `quand sdk info` + `scripts/package-sdk.ps1` (layout, manifest,
checksums) already existed and is reused by this installer without duplication.

## 3. Architecture decisions
- Installer = the `installer.rs` module in the same binary (bootstrap = the copied
  quand binary; a separate small bootstrap will follow once a release channel exists).
- Root: `$QUAND_HOME`, otherwise the platform user-level default (Win `%LOCALAPPDATA%\Quand`,
  Linux XDG, macOS Application Support). Activation via `active.txt`
  (symlink-free fallback, safe on Windows).
- `quand install` conflict resolution: SDK if `--from`/`sdk-manifest.json` is present;
  package if the folder contains `quand.pkg` (previous behavior preserved).

## 4. Threat model
See `QUAND_INSTALLER_THREAT_MODEL.md`. Main residuals: substitution without
signature (BLOCKED), activation concurrency race (PARTIAL).

## 5. Implemented components
`default_root`, `install_from` (manifest+checksums+staging+rename+activate),
`verify_checksums` (+toleransi BOM), `list_versions`, `use_version`,
`uninstall` (guard traversal), `doctor` (6 checks), CLI
`install/list/use/update/uninstall/doctor`.

## 6. CLI
install [--from] · list · use · update [--from|--check] · uninstall · doctor ·
sdk info (existing). Bare `install`/`update` without a channel: explicit failure,
not fake success.

## 7. Bootstrap build results
The quand binary from the SDK package works as an offline bootstrap in TEMP:
install/list/doctor/run/uninstall PASS (Windows x86_64). Network bootstrap
separate bootstrap: PLANNED (blocked: no official release/key; URLs are not invented).

## 8. Platform matrix
Windows x86_64 PARTIAL (verified locally); all others PLANNED. See
`QUAND_CROSS_PLATFORM_SUPPORT.md`.

## 9. Security test results
Tamper checksum → rollback PASS; traversal uninstall ditolak PASS;
BOM checksums accepted PASS (real E2E bug, fixed + regression test).
Signature: BLOCKED (no infrastructure exists).

## 10. Installation / update / rollback / uninstall
Clean-install E2E fully PASS (installation, doctor exit 0, run from the installed
version, isolated uninstall, neighboring files intact).

## 11. Dependency changes
**No new production dependencies.** Dev-dependency `sha2 = "0.10"`
(already present in the lockfile as a main dependency) for integration tests only.

## 12. Changed files
New: `crates/quand/src/installer.rs`, `docs/installer/` (12 files),
`.github/workflows/release.yml` (draft).
Changed: `main.rs` (mod+wiring+usage), `tests/cli.rs` (helpers+1 test),
`Cargo.toml` (dev-dep), progress.
Deleted: none.

## 13. Tests
Installer unit tests 5 + offline integration flow 1 (new). Full suite:
see this session's gate — rerun before this report is closed.
`cargo audit/deny`: BLOCKED.

## 14. Remaining risks
Authenticity without signature; activation concurrency without lock;
draft release workflow has never run on GitHub; POSIX packaging does not exist yet.

## 15. Git status
No commit/push. HEAD remains `ecc9386`.

## 16. Recommended next phase
First release: unify versions (TD-04), signing key + signed manifest,
POSIX packaging + CI matrix, then a network bootstrap.
