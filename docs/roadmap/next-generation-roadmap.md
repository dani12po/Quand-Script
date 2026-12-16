# Next-Generation Roadmap (Objective 15)

| Phase | Content | Actual status |
|---|---|---|
| 0 Audit | audit + baseline | DONE this session (`docs/audit/next-generation-audit.md`) |
| 1 Build system | incremental, graph, cache, parallel, profiles, CLI | DONE this session (vertical slice; daemon deferred for stated reasons — architecture) |
| 2 Compiler/native | IR, optimizer, Cranelift prototype, linker | PARTIAL (Phase 2 session): shared IR + verifier + folding/DCE + IR interpreter + Cranelift JIT/AOT for the verified Int/Bool subset with parity; linker via gcc/MinGW; Float/String/List/enum not yet native |
| 3 Runtime/memory | memory model, ownership decision | NOT STARTED (host-managed interpreter at present) |
| 4 Advanced type system | generics, traits, closures, async | NOT STARTED (V02 type foundation already exists) |
| 5 Interop | C ABI/FFI, WASM, plugin | NOT STARTED |
| 6 Advanced stdlib/packages | resolver, registry, signatures | PARTIAL (local sha256 packages already existed in the previous session) |
| 7 Advanced security hardening | OS sandbox, full fuzzing, audit tooling | PARTIAL (panic audit/corpus exist; OS sandbox + cargo audit BLOCKED) |
| 8 Tooling | LSP, debugger, profiler, lint | PARTIAL (fmt/test/explain exist; LSP NOT YET) |
| 9 Web framework | routing/SSR/API routes/dev server | NOT STARTED (prerequisite not yet stable) |
| 10 Advanced ecosystem | DB adapters, AI, mobile/desktop | NOT STARTED |
| 11 Final audit/release | full regression + reproducibility + compat | NOT STARTED |

Phase rule: do not skip ahead just because documentation has been produced; each phase produces a tested artifact. The technical name remains Quand until ADR-0004 is decided by the owner.
