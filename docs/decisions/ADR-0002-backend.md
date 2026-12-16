# ADR-0002 — Backend: Interpreter First, Native Evaluated in Phase 2

- Context: the Phase 1 prompt allowed "interpreter sederhana atau backend awal" ("a simple interpreter or an initial backend"); the Phase 2 prompt requires an LLVM vs Cranelift comparison based on evidence, not names.
- Options: interpreter / Cranelift / LLVM.
- Decision: **Interpreter for Phase 1.** Cranelift vs LLVM will be decided in Phase 2 after benchmarking with a backend prototype (compile time, distribution size, debugging, optimization). The language is not claimed to be "native compiled" until codegen actually exists and passes tests.
- Consequences: `quand run` = interpreter (slow, portable). `quand build` does not exist yet — it was not created as a stub claimed to be complete.
- Rejected: choosing LLVM now without a toolchain (cannot be built/tested on this machine); Cranelift now (premature before the language semantics stabilize).
