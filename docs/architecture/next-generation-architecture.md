# Next-Generation Architecture (target vs actual)

## Modules (target, Objective I) vs actual
| Module | Actual | File/notes |
|---|---|---|
| Compiler core (lex/parse/AST/check) | Present | `crates/quand/src/` |
| IR + optimizer | Not yet (Phase 2) | designed after the build system |
| Native backend | Not yet (ADR-0009: Cranelift planned) | interpreter remains for dev/test |
| Runtime | tree-walking interpreter + grants | `interp.rs`; ownership model not yet decided |
| Stdlib | builtin (not file modules) | `docs/language/stdlib.md` |
| Package manager | local folder + lockfile sha256 | `pkg.rs` |
| Build system | **Phase 1 this session**: `build.rs` | dependency graph from `import`, content hash, local cache |
| Web framework | Not yet (Phase 9) | awaiting a stable foundation |
| Networking | design only | `network-design.md` |
| Crypto | ML-KEM-768 via library | `pq.rs`, ADR-0008 |
| Tooling | fmt/test/new/explain | LSP/debugger not yet |
| Plugin/WASM/FFI | Not yet (Phase 5) | designed there |

## Phase 1 — Build System (this session's design)
- Command: `quand build [--profile dev|release] [-o out.qbuild] <entry.quand>`, `quand clean <path>`.
- **Dependency graph**: BFS from `import name` (line scan) starting at the entry; canonicalization + project-folder containment; cycles = error.
- **Content hashing**: SHA-256 per file (crate `sha2`); the combined cache key = hash of the sorted (path_rel, hash) list + profile.
- **Local cache**: `.quand-cache/` contains `manifest.txt` (hash per module + profile) and `bundle-<key>.qbuild`. A cache hit only if all module hashes match **and** the cached bundle hash matches the recorded one (verified integrity; unverified artifacts are not used).
- **Artifact**: a `.qbuild` bundle = a canonically formatted merged program (imports cleaned) with a profile/module header; runnable via `quand run bundle.qbuild` (direct parse+check path).
- **Incremental**: one module change changes the key → a full rebuild next time (module-level parse reuse is not used on the hit path because the bundle cache is intact; per-module incremental building is a later optimization if project size warrants it).
- **Parallel**: module-file parsing is done with `std::thread::scope` (results assembled in deterministic order; the checker stays serial over the merged program to remain deterministic). No races: threads only read files and produce ASTs.
- **Profile**: `dev`/`release` recorded in the cache key + bundle header. Honest note: on the interpreter backend the profile does not yet change any codegen.
- **Daemon**: NOT implemented in this session. Reason: the cache-hit path already avoids inter-process reparsing; a daemon adds lifecycle/failure modes whose need is unproven at the current project scale. Re-evaluated when a large example project is available.
- Limits: file ≤1MiB, modules ≤64 (aligned with the existing import loader).

## Retained principles
The interpreter remains the dev/test backend; ADR-0005 semantics (overflow/non-finite/bounds = error) are unchanged by the build system. The technical name remains Quand (ADR-0004 is still proposed).
