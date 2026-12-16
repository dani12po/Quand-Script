# QUAND V2 — Repository Audit (Phase 01)

Date: 2026-12-15 · Method: fetch the latest from GitHub + inspect the actual source + run the baseline this session.
Predecessor documents: `CURRENT_AUDIT.md`, `REPOSITORY_INVENTORY.md`, `INITIAL_RISK_REGISTER.md` (pre-V2 audit, still relevant).

## 1. Repository verification

| Item | Result |
|---|---|
| Working directory | `D:\QUAD SCRIPT` (Quand Script repo, confirmed) |
| Remote | `origin` = https://github.com/dani12po/Quand-Script.git |
| Local branch | `master`, upstream `origin/main` |
| Local HEAD = remote `main` | `ecc9386a1a335514092c57aa44250844eb7486ed` (0 ahead / 0 behind) |
| History | 6 local commits + the initial GitHub commit (LICENSE), already merged |
| Tags | `baseline-v01` (local) |
| Uncommitted change | ` D SECURITY.md` — a pre-session local deletion, **not touched by the auditor**, overwriting nothing; the remote file is intact |
| Cargo | **Not a multi-crate workspace**: the root `Cargo.toml` = package `quand` v0.1.0 + `[[bin]]`; `Cargo.lock` exists and is tracked |

## 2. Tracked-files inventory (70 files)

| Area | Count | Contents |
|---|---:|---|
| `docs/` | 35 | architecture (9), audit (5), decisions ADR-0001..0009 (9), language (4), performance (2), release/SBOM, roadmap, security (2) |
| `crates/` | 16 | 15 `src/*.rs` files + manifest |
| `examples/` | 7 | `.quand`: core, fib, hello, list, loop, util, withmod |
| `bench/` | 4 | fib25/loop in `.quand` and `.rs` |
| `tests/` | 1 | `cli.rs` integration test |
| Other | 7 | `Cargo.toml`, `Cargo.lock`, `LICENSE`, `README.md`, `SECURITY.md`, `.gitignore`, `.github/workflows/ci.yml` |

Rust: 16 files, ±7,413 lines. Per file (lines, unit tests):

| File | Lines | Unit tests | File | Lines | Unit tests |
|---|---:|---:|---|---:|---:|
| checker.rs | 976 | 0 | lower.rs | 459 | 0 |
| interp.rs | 949 | 0 | lexer.rs | 439 | 0 |
| parser.rs | 652 | 0 | build.rs | 332 | 0 |
| cranelift_backend.rs | 596 | 0 | ast.rs / fmt.rs | 221/220 | 0 |
| main.rs | 565 | 0 | irinterp.rs / pkg.rs / pq.rs / diag.rs | 201/193/96/90 | 0/0/1/0 |
| ir.rs | 558 | 2 | tests/cli.rs | 783 | 38 integration |

TODO/FIXME/XXX/HACK in the Rust source: **none**. `unsafe`: only
`cranelift_backend.rs:612-613` (JIT fn-ptr transmute). `panic!/unwrap/expect`: 118 points.

## 3. This session's baseline (Windows, recorded exit codes)

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | PASS |
| `cargo test --workspace` | 0 | PASS — 3 unit + 38 integration, 0 failed |
| `cargo build --workspace` | 0 | PASS |
| `cargo build --workspace --release` | 0 | PASS |
| `cargo tree --depth 1` | — | PASS output (the `-1` in the capture is merely a PowerShell `Select-Object -First` pipeline artifact closing the pipe; the tree output was partly observed intact) |
| `quand run examples/{hello,fib,loop,list,core,withmod}.quand` | 0 all | PASS (`Hello, Developer` / `610` / `55,negative,zero,positive` / `42,20,3,5,0` / `7,12,25,42,-1,42,HÉLLO` / `42`); `util.quand` is an import module, not a standalone program |
| `cargo audit` / `cargo deny check` | — | **BLOCKED** — not run (components not verified in this session's toolchain) |

Direct dependencies: `cranelift* 0.122.0` (7 crates), `ml-kem 0.3.8`, `sha2 0.10.9`.

## 4. Main Phase 01 findings

1. **The `.qd` migration has not started**: 0 `.qd` files, 9 `.quand` files; 47 hardcoded
   `.quand` string points in the Rust source (resolver `build.rs:66`, `main.rs:103`,
   `quand new` `main.rs:283`, help `main.rs:28-37`, fixtures `tests/cli.rs`, CI).
   Previous session's probe: an explicit-path `.qd` file worked incidentally because the CLI entry
   does not check the extension — not official support.
2. **Three version sources**: Cargo `0.1.0`, CLI `VERSION="0.2.0"` (`main.rs:20`),
   `COMPILER_VERSION="quandc-phase2-1"` (`build.rs:117`).
3. **Int/Bool native subset** with explicit rejection in `lower.rs`
   (12 unsupported messages); the README documentation is honest about this.
4. **Testing rests on integration tests**: only 3 unit tests for 15 src files;
   lexer/parser/checker/interp have no separate unit tests.
5. **Minimal CI**: ubuntu-latest only, fmt/clippy/test + 3 `.quand` examples;
   no release build, native test, OS matrix, dependency audit, or SHA-pinning.
6. **Historical documentation is mixed in**: several old documents still state
   features do not exist when they are in fact implemented (details in the pre-V2 audit §5).

## 5. Phase 01 gate

Baseline + inventory + component audit completed (companion documents:
`V2_ARCHITECTURE_AUDIT.md`, `V2_SECURITY_AUDIT.md`, `V2_FEATURE_MATRIX.md`,
`V2_TECHNICAL_DEBT.md`). **Gate PASS for Phase 02** (`.qd` migration).
No code changes in this phase; no commit/push.
