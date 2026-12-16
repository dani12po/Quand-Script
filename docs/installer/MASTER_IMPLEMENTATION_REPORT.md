# QUAND — Master Implementation Report

Date: 2026-12-15 · Initial HEAD `ecc9386` (= final; no commits).

## By phase

| Phase | Status | Core evidence |
|---|---|---|
| 04 Installer hardening | IMPLEMENTED + VERIFIED | TOCTOU: staging revalidated before rename; `assert_held` fencing before rename & activation; orphaned-staging cleanup; symlinks rejected (unit) |
| 05 Release pipeline | PARTIAL | Actions pinned to SHAs verified via the GitHub API (checkout v4.2.2 `11bd719…`, rust-toolchain stable `e3de266…`, upload-artifact v4 `ea165f8…`); read permissions; concurrency group. GitHub execution: BLOCKED (never run) |
| 06 Root of trust / key mgmt | IMPLEMENTED (mechanism) / BLOCKED (provisioning) | Delegation+revocation+rotation tested; production ring empty until the owner ceremony |
| 07 Network installer | PARTIAL | `install --url`/`update --url`/env `QUAND_RELEASE_BASE`: signed trust-metadata+release-manifest discovery, size-limited downloads (manifest size, max 512 MiB), HTTPS-only (HTTP loopback only), full verification before installation; tested vs a local HTTP server. ZIP archives: PLANNED (the artifact is now a single binary) |
| 08 Bootstrap | PARTIAL | The quand binary = offline bootstrap (proven in a clean TEMP install); a separate network bootstrap is PLANNED (needs an official release) |
| 09 Cross-platform | PARTIAL | Windows x86_64 verified locally; Linux/macOS PLANNED (Rust targets not installed on this machine) |
| 10 SDK DX | IMPLEMENTED + VERIFIED | `sdk info/version/doctor/list/path/verify`; templates via `quand new` |
| 11 Production audit | IMPLEMENTED (this document + security audit) | `MASTER_SECURITY_AUDIT.md` |
| 12 Final E2E | VERIFIED (local Windows, simulation) | Package→bootstrap→install(local url + --from)→doctor→run→uninstall; see MASTER_TEST_RESULTS |

## Files changed in this session

New: `docs/installer/MASTER_*.md` (5). Changed: `installer.rs` (lock fencing,
staging reverify/cleanup, download+URL install, trust state), `trust.rs` unchanged
in this session other than being used, `main.rs` (sdk subcommands, --url),
`tests/cli.rs` (+3 tests), `Cargo.toml/Cargo.lock` (ureq + dev dalek),
ci/release workflows (SHA pins), progress. Deleted: none.
