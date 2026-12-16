# Quand Roadmap

Correct dependency order: language working first, then native, then ecosystem. Each phase produces a verified artifact + tests.

| Phase | Milestone | Prerequisite | Measurable pass criteria | Status |
|---|---|---|---|---|
| 0 | Audit + architecture + ADR | — | Phase 0 docs exist, toolchain verified | ✅ this session |
| 1 | MVP language: lexer/parser/checker/interpreter, CLI `version/check/run` | Phase 0 | hello-world, arithmetic, functions, scope, error cases pass `cargo test` | ✅ this session |
| 2 (=U02E) | Native compiler: Cranelift vs LLVM evaluation, `quand build`, baseline benchmark — DEFERRED to U02E (ADR-0003: simple & secure first) | Phase 1 + U02A–D | native executable builds & runs; benchmark with a written methodology | ⏳ Deferred, after U02A–D |
| 3 | Memory/types/concurrency safety (ownership model, `Option`/`Result`, pattern matching) | Phases 1–2 | type checker rejects unsafe programs in tests | ⏳ |
| 4 | Stdlib & SDK | Phase 1 | priority modules actually used in tested examples | ⏳ |
| 5 | Package manager & registry + supply-chain integrity | Phase 4 | installation from a local registry tested + checksum verification | ⏳ |
| 6 | Quand Web full-stack framework | Phases 4–5 | end-to-end example app runs locally | ⏳ |
| 7 | Security engineering (sandbox, capabilities, audit) | Phases 2–6 | threat-model tests pass | ⏳ (runs across phases) |
| 8 | Post-quantum crypto (NIST PQC, crypto agility) | Phases 4,7 | KEM/signature from a tested library, not a home-grown algorithm | ⏳ |
| 9 | AI-native platform (provider-agnostic, permissioned) | Phases 4,7 | local adapter runs without false built-in-model claims | ⏳ |
| 10 | Tooling/docs/release (LSP, formatter, debugger) | Phases 1–9 | docs + verified release | ⏳ |
| 11 | Final audit & release gate | All | honest audit gate; not stable without evidence | ⏳ |

Note U01/V01 (2026-12-15): the execution order is governed by `PROGRESS_V2.md` in the root: V02 language core → V03 capability/sandbox → V04 minimal stdlib → V05 developer experience → V06 hardening → V07 secure packages → V08 release integrity → V09 native backend → V10 final check. The phase 3–11 rows below remain valid as the content of V02–V10/further phases; native (the old row 2) is now V09. The old phase order in the package README is declared superseded by ADR-0003 for execution order.

Main risks: (1) native backend — LLVM is not available on this machine, mitigation is Cranelift/interpreter-first; (2) large ecosystem scope — mitigation is a vertical slice per phase; (3) supply chain — mitigation is zero-dep at the start + pinning later.
