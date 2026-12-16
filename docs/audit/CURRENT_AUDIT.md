# QUAND — Current Audit (Phase 01)

Audit date: 2026-12-15 · Auditor: Phase 01 master-prompt session
Method: inspection of the actual source + baseline tests run this session (not claims from old documents).
Inventory details: `REPOSITORY_INVENTORY.md`. Risks: `INITIAL_RISK_REGISTER.md`.

## 1. Executive summary

Quand is a Rust toolchain in a **single package** (`quand`, not a multi-crate workspace):
indentation-based lexer → recursive-descent parser → AST → type checker →
three execution paths (tree-walking interpreter, IR interpreter, Cranelift native
subset) + content-cache build system + local package manager + ML-KEM-768.

This session's baseline is **fully green**: fmt, clippy `-D warnings`, all tests,
debug and release builds exit 0. However, there are material documentation
inconsistencies and the `.qd` migration **has not been done yet** (Phase 03): the only
`.qd` behaviour that works is an explicit file path on the CLI (no
extension check at the entry point), while the import resolver, `quand new`,
help text, CI, examples, and tests still hardcode `.quand`.

## 2. Compiler pipeline (actual)

```text
Quand Source (.quand today; .qd not yet official)
  -> Lexer            crates/quand/src/lexer.rs   (INDENT/DEDENT, MAX_TOKENS 200k, MAX_LINE_BYTES 64KiB)
  -> Parser           crates/quand/src/parser.rs  (recursive descent, MAX_EXPR_DEPTH)
  -> AST              crates/quand/src/ast.rs     (Type/Expr/Stmt/Pattern, Span)
  -> Type Checker     crates/quand/src/checker.rs (static, strict, no implicit conversion)
  -> Diagnostics      crates/quand/src/diag.rs    (Span+Diag; E00x codes via message substring-match)
  +-------------------+-------------------+--------------------+
  v                   v                   v                    v
Interpreter       IR + IRInterp      Lowering           Formatter (fmt.rs, from AST)
(interp.rs)       (ir.rs, irinterp.rs) (lower.rs)       Package manager (pkg.rs)
Grants/capability IR verify+optimize Cranelift backend  Build/cache (build.rs)
(fs/time/random)                      (cranelift_backend.rs: JIT + AOT object)
                                       Native subset: Int, Bool only
```

Selected via `quand run [--backend interpreter|irinterp|native]` (`main.rs:353,360`)
and `quand build [--profile dev|release] [-o out.qbuild]`.

## 3. Component status (source + test evidence, not document claims)

| Component | Status | Evidence |
|---|---|---|
| Lexer | Implemented | `lexer.rs:67 lex()`; token/line limits; tests via `tests/cli.rs` (38 integration) |
| Parser | Implemented | `parser.rs:14 parse()`; no separate parser unit tests — covered by integration + malformed corpus |
| AST | Implemented | `ast.rs` Type (Int/Float/Bool/String/List/Option/Result/Unit/Named), Expr/Stmt/Pattern |
| Type checker | Implemented | `checker.rs:51 check()`; mismatch/unknown/mutability/match-exhaustive tests in `cli.rs` |
| Diagnostics | Implemented (fragile) | `diag.rs code_for()` matches message substrings → E001.. codes; `quand explain` exists (`main.rs:304`). Not a structured error enum |
| Interpreter | Implemented | `interp.rs:172 run_program`, `MAX_CALL_DEPTH=512`, `MAX_STEPS=10_000_000`, checked arithmetic; grants default-deny |
| IR + IR interpreter | Implemented | `ir.rs:134 verify`, `ir.rs:372 optimize`, `irinterp.rs:20 run_ir_program`; 2 unit tests in `ir.rs` |
| Lowering | Partial | `lower.rs:33`; **explicitly rejects** String/List/struct/enum/for/match/non-Int ops (`lower.rs:25,36,42,271,275,375,440`) |
| Cranelift JIT | Implemented (subset) | `cranelift_backend.rs:598 run_jit`; the repo's only `unsafe`: fn-ptr transmute `:612-613` |
| Cranelift AOT | Implemented (subset) | `compile_to_object` `:579` + C runtime in `build.rs:286 build_native_executable` (invokes an external C compiler) |
| Build system | Implemented | `build.rs:119 build()`; dependency graph from imports, hash-verified SHA-256 cache `.quand-cache/` (`build.rs:186-188`), `.qbuild`/`.exe` bundles, `clean` |
| Formatter | Implemented | `fmt.rs:6 format_program` (AST→source); idempotence test in `cli.rs` |
| Package manager | Implemented (local) | `pkg.rs:131 install`, `:169 verify`; local folder → `.quand/packages/<name>-<version>` + lockfile hash; tamper test exists |
| Capability system | Implemented (language level) | `interp.rs Grants`; `quand.manifest` manifest (read:/write:/time/random). **Not an OS sandbox** — acknowledged in existing docs |
| Stdlib builtins | Implemented | Builtins in the interpreter (`len`, conversions, `random_int` — **not a CSPRNG**, acknowledged in `IMPLEMENTATION_STATUS.md`) |
| Crypto ML-KEM-768 | Implemented (experimental) | `pq.rs` via crate `ml-kem 0.3.8`, FIPS 203; the source's own comment: upstream "has never been independently audited". KEM, not a signature. 1 roundtrip unit test |
| LSP / debugger | Unsupported | No source; do not claim |
| Ownership/borrowing | Unsupported | Absent from checker/AST; memory model = GC-less interpreter + runtime limits |
| Async, web, network | Unsupported (design only) | `docs/architecture/network-design.md` is a design; no implementation |

## 4. This session's testing baseline (2026-12-15, Windows, local toolchain)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo test --workspace` | PASS — 38 integration (`tests/cli.rs`) + 3 unit (`ir.rs` 2, `pq.rs` 1) = 41 tests, 0 failed |
| `cargo build --workspace` | PASS (exit 0) |
| `cargo build --workspace --release` | PASS (exit 0) |
| `quand version` | PASS output `quand 0.2.0` — **different** from Cargo `0.1.0` (see R-01) |
| `quand --help` | PASS runs; all usage still `<file.quand>` |
| `quand run examples/hello.quand` | PASS (`Hello, Developer`) |
| `quand run <tmp>/hello.qd` (probe) | PASS incidentally — the CLI does not check the entry extension; **not** official support (the import resolver still uses `.quand`) |
| `quand check <tmp>/hello.qd` | PASS incidentally, for the same reason |
| `cargo audit` / `cargo deny check` | BLOCKED — not run this session (toolchain components not verified as available; the old status also recorded BLOCKED) |
| GitHub Actions CI | BLOCKED — a workflow exists (`.github/workflows/ci.yml`), not yet verified remotely; ubuntu-latest only |

Note: PowerShell output shows a spurious `NativeCommandError` for cargo's
stderr; the recorded exit code is the source of truth for the results above.

## 5. Documentation inconsistencies (verified)

1. **The root README is a prompt-pack, not a product README.** `README.md:1` =
   "QUAND — AI Agent Prompt Pack"; it presents the `.quand` extension (`README.md:47`)
   as a final decision. It needs rewriting as a product README (Phase 07).
2. **IMPLEMENTATION_STATUS.md is stale & internally contradictory.** Its old sections still state
   "TIDAK ada codegen native / tidak ada quand build" (There is no native codegen / there is no quand build) and "zero external
   dependencies", when `build.rs`, `cranelift_backend.rs`,
   and 7 Cranelift/ML-KEM/SHA2 dependencies already exist. The stated test counts
   (13/33/34 in various sections) do not match the actual 41. The old sections
   carry no superseded/historical label.
3. **Old audit/architecture documents** (`docs/audit/repository-audit.md`,
   `docs/architecture/*`) predate the native backend & build system; several
   "belum ada" (not yet existing) claims no longer hold. They need a historical label or correction (Phase 02/07).
4. **CI** runs `.quand` examples only and does not run
   `cargo build --release`, native backend tests, or an OS matrix.

## 6. `.qd` migration — initial state (Phase 03 not yet started)

- `.qd` files in the repo: **0**. `.quand` files: 9 (7 examples + 2 bench).
- Hardcoded `.quand` in the source (grep evidence from this session):
  - Import resolver: `build.rs:66` (`{dep}.quand`), `main.rs:103` (loads module `{name}.quand`).
  - `quand new` generates `main.quand`: `main.rs:283,290`.
  - `.quand` help text: `main.rs:28-37`.
  - Test fixtures in `tests/cli.rs`: dozens of points use `main.quand`/`util.quand`.
  - CI: `ci.yml:16-18` `.quand` examples.
- Absent: a centralized extension policy, a legacy deprecation warning,
  an ambiguity error when both `x.qd` and `x.quand` exist.
- Metadata that must NOT change (per the master prompt): `.quand-cache`,
  `.quand/packages`, `quand.pkg`, `quand.manifest`, `.qbuild` — all stay.

## 7. Security — initial highlights (details in INITIAL_RISK_REGISTER.md)

- The only `unsafe`: JIT function-pointer transmute (`cranelift_backend.rs:612`).
- 118 `panic!/unwrap()/expect()` calls in Rust source+tests; 43 in the parser — most
  error paths use `Diag`, but the per-function panic audit belongs to Phase 05
  (`docs/security/panic-audit.md`, existing, is a starting point and needs re-verification).
- No TODO/FIXME/XXX/HACK anywhere in the Rust source (clean grep) — a positive finding.
- The native build invokes an external C compiler (`build.rs:286+`): path quoting/
  shell injection is a Phase 05 audit item.
- ML-KEM: crate `ml-kem 0.3.8` has not been independently audited (upstream warning,
  honestly recorded in `pq.rs`). Not a cipher/signature; do not claim quantum-proof.

## 8. Phase 01 gate

- [x] Structure & component inventory completed → `REPOSITORY_INVENTORY.md`
- [x] Compiler pipeline mapped from the actual source
- [x] Testing baseline run (not invented); failures/non-runs marked BLOCKED
- [x] Initial risks registered → `INITIAL_RISK_REGISTER.md`
- [x] Progress saved → `QUAND_DEVELOPMENT_PROGRESS.md`
- Gate: **PASS to proceed to Phase 02** (detailed language/compiler audit), with
  the P0/P1 notes in the risk register to be prioritized before new features
  per §0.3 of the master prompt. Phase 03 (`.qd`) has not started yet.
