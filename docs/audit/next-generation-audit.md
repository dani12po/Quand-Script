# Next-Generation Audit (Phase 0, 2026-12-15)

Method: inspection of the actual source + execution of `cargo fmt/clippy/test` at HEAD `6cc7b69`. Claims in old documents are not trusted without code/test evidence.

## Verified present (with evidence)
| Area | Evidence |
|---|---|
| Language: fn/let/mut/if/elif/else/while/for/match, List[T], Option/Result, struct/enum, local import, Unicode len/text ops | `crates/quand/src/{lexer,parser,ast,checker,interp}.rs`, 33 integration tests |
| Static typing, immutable default, checked arithmetic, float non-finite = error | checker/interp + tests |
| Capability fs sandbox (manifest, canonicalization, default deny), time/random gated | ADR-0006, fs_sandbox test |
| ML-KEM-768 via RustCrypto `ml-kem` 0.3.8 (not home-grown crypto) | `pq.rs`, ADR-0008, roundtrip tests |
| Local packages + SHA-256 lockfile (sha2), anti-tamper, anti-typosquat naming | `pkg.rs`, package_* tests |
| DX: idempotent `fmt`, `test` runner, `new`, `explain`, coded diagnostics+caret | `fmt.rs`, `main.rs`, tests |
| Hardening: resource limits, panic audit, malformed corpus, fuzz smoke, differential property tests | `docs/security/panic-audit.md`, tests |
| Local reproducible build (two identical hashes), manual SBOM | `docs/release/SBOM.md` |

## Stub / absent (not claimed)
- **Native backend/codegen: absent.** The only backend is a tree-walking interpreter. ADR-0009 chose the Cranelift direction; the prototype had not yet been written. `quand build` did not exist before this session.
- **Build system: absent before this session** (only `cargo` for the Rust toolchain itself). No incremental/cache/daemon.
- Ownership/borrowing/lifetimes: absent (memory is managed by the Rust host; the language does not enforce an ownership model).
- Async/concurrency: absent.
- Generics/traits/closures/iterators as language features: absent (generics exist only on the builtin List/Option/Result types).
- FFI/WASM/plugin: absent. Networking: design only (`docs/architecture/network-design.md`).
- OS sandbox: absent (capability is language-level).
- LSP/editor/debugger/profiler: absent.
- PQC signatures/AEAD (ML-DSA/SLH-DSA): not yet (ML-KEM only).
- Web framework: absent.

## Risks & dependencies
- Only 2 runtime dependencies: `ml-kem 0.3.8`, `sha2 0.10.9` (+ transitive RustCrypto). Both approved by the owner in a previous session.
- `ml-kem` has not been independently audited (the upstream warning is recorded in ADR-0008).
- CI (`ci.yml`) not yet verified (no remote); SHA pinning of actions BLOCKED; `cargo audit/deny` BLOCKED (tool unavailable).
- The interpreter is ~150× slower than native Rust on fib(25) (docs/BENCHMARKS.md).

## Phase 0 conclusion
The language foundation and basic security are real and tested. The biggest bottlenecks for the master-prompt goal: (1) no build system/compiler artifacts at all, (2) no native backend, (3) no memory model/async. Safe order: Phase 1 build system now (vertical slice), then IR + backend, etc. — per the next-generation roadmap.
