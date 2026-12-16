# QUAND — Production Closure Report

Date: 2026-12-15 · Initial=final HEAD `ecc9386`, branch `main`, no commits/pushes.

## A. Executive Summary
Installer security closure, secure ZIP/network installation, SDK completion,
and release-pipeline hardening implemented and locally verified. Production
trust activation remains BLOCKED on the owner key ceremony — no production
key was created, no release published, production root ring stays empty.

## B. Phase Status
| Phase | Status |
|---|---|
| A Installer hardening | VERIFIED (locally) |
| B Release pipeline | PARTIAL (SHA-pinned + attestation step; GitHub execution BLOCKED) |
| C Trust/signing readiness | IMPLEMENTED mechanism / BLOCKED provisioning |
| D Network installer | PARTIAL (binary+ZIP signed URL flow tested over loopback) |
| E Bootstrap | PARTIAL (offline binary bootstrap tested in a clean env) |
| F Cross-platform | PARTIAL (local Windows; Linux-gnu compile-check only) |
| G SDK completion | VERIFIED (commands+templates tested) |
| H Release ops/versioning | IMPLEMENTED (Cargo version unified at 0.2.0) |
| I Security audit | IMPLEMENTED (this document + MASTER_SECURITY_AUDIT) |
| J E2E validation | VERIFIED (local/loopback simulation) |
| K Owner ceremony readiness | BLOCKED (awaiting the owner) |
| L Readiness review | Level 2 — Locally Verified |

## C. Architecture Changes
- TOCTOU: source→staging→dest checksum re-verification chain; symlink entry rejection.
- ZIP: rust-zip extraction to private staging with strict limits/duplicates/traversal/symlink rejection; URL flow branches on artifact type (binary vs .zip).
- Network: ureq+rustls, HTTPS-only (loopback HTTP test exception), size caps, signed metadata→manifest→artifact chain.
- Templates: `quand new --template library`.
- Versions: Cargo = CLI = 0.2.0 (sdk-manifest records all three honestly).
- CI: attest-build-provenance step (SHA e8998f9…) + job permissions pinning.

## D. File Changes
New: 16 documents in `docs/installer/` from the closing session (including this report).
Changed: `installer.rs` (ZIP, reverify, download), `main.rs` (--from-zip, templates),
`Cargo.toml/lock` (zip dep + version 0.2.0), ci/release workflows (pins+attestation),
`tests/cli.rs` (+3 tests), progress. Deleted: none.

## E. Security Results
Fencing detects reclaim & aborts activation (unit); stale/corrupt lock reclaim
(unit); symlink package rejected; ZIP traversal rejected; tampered URL artifact
rejected (integration); unsigned local installs explicitly labeled.
Residual: verify→copy window narrowed (detect-on-staging), not eliminated
against a continuously-writing local attacker (documented).

## F. Test Evidence
- `cargo fmt --all -- --check` → 0
- `cargo clippy --workspace --all-targets -- -D warnings` → 0
- `cargo test --workspace` ×2 → **113 PASS (55 unit + 58 integration), exit 0 on both**
- `cargo build --workspace` → 0 · `--release` → 0
- `cargo check --target x86_64-unknown-linux-gnu` → PASS (compile-only)
- `cargo audit` → BLOCKED exit 101 (`no such command: audit`); `cargo deny check` → BLOCKED (`no such command: deny`)
- Examples `.qd` PASS. Environment: local Windows x86_64.

## G. Release Workflow
SHA pins verified via GitHub API (PGP-valid commits): checkout v4.2.2,
rust-toolchain stable, upload-artifact v4, attest-build-provenance v2.
Workflow **has never been executed on GitHub** — execution status BLOCKED.

## H. Distribution
Offline dir/ZIP + signed URL (binary artifact fully verified;
ZIP artifact verified then safely extracted). The official channel has not yet been configured
by the owner (bare `quand install` fails honestly without --url/QUAND_RELEASE_BASE).

## I. Platform Matrix
Windows x86_64: VERIFIED locally. Linux x86_64: compiled-check only.
Others: PLANNED. Details: `CROSS_PLATFORM_SUPPORT_MATRIX.md`.

## J. Production Trust
Root public key: **does not exist yet** (ring intentionally empty). Signing service: BLOCKED.
Delegation/revocation/anti-rollback: IMPLEMENTED+VERIFIED with a test key.

## K. Git Safety
HEAD `ecc9386` initial=final; 59 working-tree entries (all prior work intact);
`SECURITY.md` untouched; **no commits, no push**.

## L. Remaining Blockers
Owner key ceremony; production root provisioning; GitHub workflow execution;
signing service/KMS; Linux/macOS native E2E; cargo audit/deny tooling;
Apple notarization if macOS is claimed.

## M. Final Production Readiness
**Level 2 — Locally Verified.** Development-ready; NOT production-ready.
