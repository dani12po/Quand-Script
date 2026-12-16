# QUAND — Initial Risk Register (Phase 01)

Date: 2026-12-15 · Severity: P0 Critical · P1 High · P2 Medium · P3 Low.
Every item must have a phase owner before a new feature touches it (§0.3 master prompt).

| ID | Sev | Risk | Evidence (file:line / observation) | Mitigation phase |
|---|---|---|---|---|
| R-01 | P2 | Inconsistent dual versioning: CLI `0.2.0` vs Cargo `0.1.0` + `COMPILER_VERSION="quandc-phase2-1"` — three sources | `main.rs:20`, `Cargo.toml version`, `build.rs:117` | Phase 06 (§6.4) |
| R-02 | P1 | `.qd` migration does not exist yet: import resolver & `quand new` hardcode `.quand`; no ambiguity error/deprecation warning; a naive rename risks breaking existing projects | `build.rs:66`, `main.rs:103,283`, dozens of points in `tests/cli.rs`, `.qd`=0 files | Phase 03 |
| R-03 | P1 | Misleading documentation: root README = prompt-pack; IMPLEMENTATION_STATUS claims "tidak ada native build / zero deps" (there is no native build / zero deps) when both exist; stated test counts ≠ actual (13/33/34 vs 41) | `README.md:1,47`, old sections of `IMPLEMENTATION_STATUS.md` | Phase 01 follow-up + 07 |
| R-04 | P1 | Native backend subset Int/Bool, but risk of overclaiming + `unsafe` JIT fn-ptr transmute without a feature guard outside lowering | `lower.rs:25,36,42,271,275,440`, `cranelift_backend.rs:612` | Phase 04/05 |
| R-05 | P1 | Native build invokes an external C compiler: path quoting, shell injection, and temporary-file overwrite need auditing | `build.rs:286 build_native_executable` (obj `.o`, `native_rt.c` in cache dir) | Phase 05 (§5.5) |
| R-06 | P2 | E00x diagnostic codes are derived from error-message substrings (fragile to wording changes; the `explain` mapping can shift silently) | `diag.rs code_for()` | Phase 02 (§2.5) |
| R-07 | P2 | 118 `panic!/unwrap()/expect()`; 43 points in the parser — evidence is needed that invalid-input paths never panic in production (the existing test corpus helps, but there has been no per-point audit) | grep from this session; `docs/security/panic-audit.md` (needs re-verification) | Phase 02/05 |
| R-08 | P2 | Upstream `ml-kem 0.3.8` has not been independently audited; deterministic? keygen uses `MlKem768::generate_keypair()` (OS RNG via the getrandom feature) — do not claim production/quantum-proof | Honest header comment in `pq.rs`; `Cargo.toml ml-kem` | Phase 05 (§5.6) |
| R-09 | P2 | The `random_int` builtin is not a CSPRNG (honestly noted in the status doc) — risk of misuse by users of the examples | `IMPLEMENTATION_STATUS.md` Known limitations | Phase 05/06 |
| R-10 | P2 | CI has not been verified remotely, actions are not SHA-pinned, Ubuntu only, with no release/native/matrix test — Windows regressions (the auditor's platform) are not caught | `.github/workflows/ci.yml` | Phase 07 |
| R-11 | P2 | Minimal `.gitignore` (`/target`, `*.pdb`): `.quand-cache/`, `*.zip`, `m.md` appear untracked in the root — risk that local artifacts are distributed/committed | `.gitignore`, `git status` from this session | Phase 07 (§7.5) |
| R-12 | P3 | Working tree dirty from a previous session: 16 files under `QUAND_UPGRADE_PACK_V2/` deleted (unstaged) — owner decision required; the auditor did not touch them | `git status --short` from this session | Owner decision |
| R-13 | P2 | fs Capability = language-level checking, not an OS sandbox; symlink/path traversal in the import resolver & fs grants have not been re-audited this session | `interp.rs Grants`, `IMPLEMENTATION_STATUS.md` | Phase 03/05 |
| R-14 | P3 | Thin per-module unit tests (3 unit tests across 15 src files); behaviour relies on 38 black-box integration tests — lexer/parser/checker regressions are hard to localize | `REPOSITORY_INVENTORY.md` §2 | Phase 02/07 |
| R-15 | P2 | `cargo audit`/`cargo deny` were not run this session (BLOCKED) — dependency vulnerabilities (cranelift 0.122, ml-kem 0.3.8, sha2) have not been mapped | `CURRENT_AUDIT.md` §4 | Phase 05 (§5.7) |

## Positive notes (verified, retain)

- Baseline fmt/clippy/test/build/release fully green this session.
- No TODO/FIXME in the Rust source.
- Native lowering **explicitly rejects** unsupported features (no silent fallback) — per §8.2 of the master prompt.
- Build cache is SHA-256-verified before use; cache- and package-tamper tests exist in `tests/cli.rs`.
- Default-deny capability (`permissions: none` observed on this session's `.qd` probe).
- The `pq.rs` comments are honest about upstream audit status — the correct pattern for risk communication.
