# QUAND — Repository Inventory (Phase 01)

Date: 2026-12-15 · Method: directory listing + source grep this session.
Working tree at audit time: branch `master`; unstaged deletions in
`QUAND_UPGRADE_PACK_V2/` (16 files `D`) and the untracked files `m.md`,
`quand script.zip` — **not touched by the auditor**, owner decision needed.

## 1. Root structure

```text
Cargo.toml            package "quand" v0.1.0, edition 2021 (NOT a multi-crate workspace;
                       the root manifest is both package and [[bin]] quand)
Cargo.lock            lockfile present
LICENSE               present (MIT OR Apache-2.0 per Cargo.toml)
README.md             contents = AI Agent Prompt Pack (not a product README) — stale
IMPLEMENTATION_STATUS.md  layered historical status, partly contradictory (see CURRENT_AUDIT §5)
PROGRESS.md / PROGRESS_V2.md  checklists from earlier sessions
SECURITY.md           present
.gitignore            only "/target" + "*.pdb" — local cache/zip not yet excluded
.github/workflows/ci.yml      1 workflow (ubuntu, fmt/clippy/test + 3 examples)
crates/quand/src/     15 Rust files, 6,547 lines (the only crate)
tests/cli.rs          783 lines, 38 integration tests (black-box via the binary)
examples/             7 .quand files
bench/                fib25.quand/.rs, loop.quand/.rs (Rust references)
docs/                 32 files (architecture, audit, decisions ADR-0001..0009,
                       language, performance, release, roadmap, security)
prompts/              39 historical agent prompt files
archive/              11 files of the old pack archive
target/               build output (gitignored)
```

## 2. Rust source (per file, lines)

| File | Lines | Role | Unit tests |
|---|---:|---|---|
| `crates/quand/src/checker.rs` | 976 | Name resolution + static type checker | 0 |
| `crates/quand/src/interp.rs` | 949 | Tree-walking interpreter, `Grants` capability, builtins | 0 |
| `crates/quand/src/parser.rs` | 652 | Recursive-descent parser (43 panic!/unwrap/expect — main error path is `Diag`) | 0 |
| `crates/quand/src/cranelift_backend.rs` | 596 | Cranelift JIT (`run_jit:598`) + AOT object (`compile_to_object:579`); `unsafe` transmute `:612` | 0 |
| `crates/quand/src/main.rs` | 565 | CLI dispatch for all subcommands; `VERSION="0.2.0"` `:20` | 0 |
| `crates/quand/src/ir.rs` | 558 | IR types/instructions/blocks, `verify:134`, `optimize:372` | 2 |
| `crates/quand/src/lower.rs` | 459 | AST→IR; explicit rejection of non-Int/Bool features | 0 |
| `crates/quand/src/lexer.rs` | 439 | Indentation-based lexer; token/line limits | 0 |
| `crates/quand/src/build.rs` | 332 | Dependency graph, SHA-256 cache, `.qbuild` bundles, native exe via C compiler | 0 |
| `crates/quand/src/ast.rs` | 221 | AST + `Span` | 0 |
| `crates/quand/src/fmt.rs` | 220 | Formatter, AST→source | 0 |
| `crates/quand/src/irinterp.rs` | 201 | IR interpreter | 0 |
| `crates/quand/src/pkg.rs` | 193 | Local packages: parse `quand.pkg`, install, verify lockfile | 0 |
| `crates/quand/src/pq.rs` | 96 | ML-KEM-768 wrapper (hex only, no home-grown algorithm) | 1 |
| `crates/quand/src/diag.rs` | 90 | `Span`, `Diag`, `code_for()` substring→E00x | 0 |

Total Rust: 18 files (15 src + `tests/cli.rs` + 2 bench `.rs`), ±7,413 lines.
Recorded tests: 41 (38 integration + 3 unit). Per-module unit-test coverage is
thin — behaviour is tested mostly black-box through `tests/cli.rs`.

## 3. Cargo manifests & dependencies

The root `Cargo.toml` is both the package and the binary (`[[bin]] name="quand"`).
There is no `crates/*/Cargo.toml` (no conventional workspace is used).

Direct dependencies (`cargo tree --depth 1` this session):

- `cranelift*` 0.122.0 (codegen, frontend, jit, native, object, module) — 7 crates
- `ml-kem` 0.3.8 (feature `getrandom`) — RustCrypto ML-KEM-768/FIPS 203 wrapper
- `sha2` 0.10.9 — cache & package integrity

`[profile.release] opt-level = 2`. Edition 2021.

## 4. Quand source files

| Extension | Count | Location |
|---|---:|---|
| `.qd` | 0 | — (Phase 03 migration has not started yet) |
| `.quand` | 9 | `examples/` (core, fib, hello, list, loop, util, withmod) + `bench/` (fib25, loop) |

## 5. Documentation (docs/, 32 files)

- `architecture/`: compiler, cranelift-backend, ir-design, native-runtime,
  network-design, next-generation-architecture, overview, runtime, security-model
- `audit/`: next-generation-audit, repository-audit (old, partly stale)
- `decisions/`: ADR-0001 toolchain, 0002 backend, 0003 reprioritize,
  0004 naming (PROPOSED per the status doc), 0005 syntax, 0006 capability,
  0007 stdlib naming, 0008 PQC ML-KEM, 0009 native backend
- `language/`: cheatsheet, grammar.ebnf, specification, stdlib
- `performance/`: baseline, phase-2-benchmarks
- `release/SBOM.md`, `roadmap.md`, `roadmap/next-generation-roadmap.md`
- `security/panic-audit.md`, `security/security-roadmap.md`
- Root: `IMPLEMENTATION_STATUS.md`, `PROGRESS.md`, `PROGRESS_V2.md`, `SECURITY.md`

## 6. CI/CD

`.github/workflows/ci.yml` (the only workflow): checkout v4 + stable rust-toolchain
(rustfmt, clippy), `permissions: contents: read`, steps fmt --check →
clippy -D warnings → cargo test → 3× `cargo run --release -- run examples/*.quand`.
Not yet present: SHA-pinned actions, an explicit release build, a Windows/macOS matrix,
native-backend tests, a cache-invalidation test in CI, `.qd` examples.

## 7. Hygiene

- `.gitignore` covers only `/target`, `*.pdb` → `.quand-cache/`, `*.zip`, `m.md`
  could be committed accidentally (currently untracked, no visible secrets).
- No `TODO|FIXME|XXX|HACK|todo!|unimplemented!` found in the Rust source.
- `unsafe`: only 2 locations in `cranelift_backend.rs:612-613` (JIT fn-pointer transmute).
- `panic!/unwrap/expect`: 118 points (parser 43, tests 46, lower 11, pq 10, the rest small) —
  distinguish test vs production paths in Phase 05.
