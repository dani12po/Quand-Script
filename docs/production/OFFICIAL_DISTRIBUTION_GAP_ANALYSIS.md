# Official Distribution Gap Analysis

Date: 2026-12-16 · Baseline `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d` (verified live).
Method: full-repo inventory + CLI surface execution + clean-dir E2E + gate runs.
No prior report was overwritten. Readiness today: **Level 2 — Locally Verified**.

## Inventory & status

| # | Component | Status | Evidence / gap |
|---|---|---|---|
| 1 | Lexer/parser (`crates/quand/src/lexer.rs`, `parser.rs`) | Implemented, tested | Unit + integration tests pass locally (Win) |
| 2 | Type checker (`checker.rs`) | Implemented, tested | Diagnostic codes + `quand explain`; no Rust-equivalent ownership claim made |
| 3 | IR + interpreter + differential (`ir.rs`, `irinterp.rs`, `interp.rs`) | Implemented, tested | Differential tests in suite |
| 4 | Native backend (`cranelift_backend.rs`) | **Partial** | Int/Bool/Unit subset only (stated in `quand sdk info`); full-language native compile not claimed |
| 5 | Runtime / memory safety | **Partial, honestly bounded** | Hybrid model; capabilities default-deny; no Rust-grade lifetime claim anywhere in docs |
| 6 | Standard library | Implemented (embedded builtins) | No separate std modules yet — package README states this explicitly |
| 7 | SDK packaging (`scripts/package-sdk.*`, `sdk` commands) | Implemented, E2E-proven (Win) | Fresh-dir install/verify/run this session |
| 8 | Framework | **Not present as such** | No framework component ships; not advertised |
| 9 | Package manager (`pkg.rs`, `quand.manifest`, `.quand/packages`) | Implemented, tested | Legacy + canonical ext resolution tested |
| 10 | Installer (`installer.rs`) | Implemented, extensively tested | Transactional, lock+fencing, crash hooks, rollback paths in suite; unsigned-local clearly labeled |
| 11 | Update/rollback | Implemented (offline + signed URL path) | Signed path code-complete; **never executed** (no endpoint/root) |
| 12 | Trust metadata (`trust.rs`) | Implemented, test-key proven | Prod ring intentionally empty; fail-closed doctor BLOCKED |
| 13 | Release scripts | PS/SH packagers work (Win proven; sh NOT TESTED) | Release *workflow* was draft-binary-only → strengthened this program (§Phase G) |
| 14 | CI/CD workflows | Configured, **never executed** (billing lock) | certify + release workflows YAML-validated only |
| 15 | Documentation | Partial pre-existing + new getting-started/installation/troubleshooting this program | Language/SDK docs exist; gaps listed in readiness report |
| 16 | Examples | 7 runnable `.qd` samples | hello/loop/fib executed in E2E |
| 17 | Tests | 55 unit + 88 integration PASS (Win) | Incl. 13 certify-harness + 9 installer-area; serial+parallel full runs PASS (prior task) |
| 18 | Cross-platform | **Windows x86_64 only proven** | Linux/macOS/ARM64/PS7/Bash: NOT TESTED (no runners/runtime locally) |
| 19 | Reproducibility | Windows-local proven (3× identical historically + certify stage) | Cross-OS reproducibility unproven; toolchains unpinned beyond lockfile |
| 20 | Distribution artifacts | RCs v1–v8 retained; **v9 built this program (unsigned)** | No signed/official artifact exists |

## Placeholder / prototype / untested register

- `release.yml` was a draft uploading a bare binary → rewritten to package SDK +
  checksums + dependency inventory + provenance (still draft, unexecuted).
- Bare `quand update` ignored `QUAND_RELEASE_BASE` (install honored it) → fixed.
- `usage()` help omitted `sdk doctor/list/path/verify`, `--from-zip/--url`,
  `update --check` → completed.
- macOS Gatekeeper/quarantine, Linux exec permissions from zip, ARM64 targets:
  **not built, not tested, not advertised**.
- SBOM: CycloneDX not generated (tool absent); dependency inventory substitutes
  honestly and is named as such.
- Cosign/GitHub attestation: workflow requests provenance for packaged artifacts;
  **never executed**, so no attestation exists today.

## Blockers to official distribution (owner/external)

Billing-locked GitHub Actions (no native evidence), no production trust root or
signing service (owner ceremony), no official endpoint/repository (owner creates
new repo), no PS7/Bash runtime on this host, power-loss durability unproven,
historical transient test failure unresolved (name never recorded).

## What this program changed for distribution readiness

`main.rs` (usage + env endpoint parity + 1 regression test), `tests/cli.rs`
(+1 test), `release.yml` (packaging pipeline), 3 new developer docs, RC v9
(unsigned, internal validation), and the three closing reports. Everything else
was verified as already implemented and left untouched.
