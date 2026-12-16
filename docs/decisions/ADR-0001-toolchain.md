# ADR-0001 — Toolchain & Project Structure

- Context: empty repo; README recommends Rust, `.quand`, Python-like. Audit machine: rustc/cargo nightly available; clang/cmake/LLVM not.
- Options: (A) Rust zero-dependency + interpreter-first; (B) Python for a quick bootstrap; (C) LLVM directly.
- Decision: **A**. Native Rust suits the long term (compiler); zero-dep eliminates initial supply-chain risk and LLVM distribution problems.
- Consequences: language iteration is slower than Python, but the same pipeline is reused for the native backend (Phase 2). The nightly compiler is used on this machine; CI uses stable when available (tested in GitHub Actions once a remote exists).
- Rejected alternative: C — LLVM/clang not present on the audit machine, risking inability to build; B — throwaway, repeated migration is expensive.
