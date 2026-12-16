# Repository Audit — Quand (Phase 0)

Audit date: 2026-12-15. Method: direct inspection of folder contents + `rustc/cargo/python/node --version`. Reproducible: run the same commands.

## Findings

| Item | Actual result |
|---|---|
| Repository contents | Only `README.md` (58 lines) and `prompts/` (14 prompt files for phases 0–13). No source, tests, CI, or manifest. |
| Git | NOT a git repository (`fatal: not a git repository`). No branch/commit/history. |
| `rustc` / `cargo` | 1.100.0-nightly (2026-08) — available |
| Python | 3.12.7 — available |
| Node | v24.18.0 — available |
| clang / cmake / LLVM | NOT available on PATH (CommandNotFound) |
| OS / shell | Windows, PowerShell 5.1 |

## Feature inventory

| Feature | Status |
|---|---|
| Quand language (`.quand`) | missing → built in Phase 1 of this session (MVP interpreter) |
| Native compiler (LLVM/Cranelift) | missing — backend deferred, see ADR-0002 (no LLVM/clang toolchain on this machine) |
| Runtime | missing → minimal interpreter runtime in Phase 1 |
| SDK/stdlib, package manager, web, PQC, AI, tooling | missing — later phases per the roadmap |
| Test/CI | missing → unit+integration tests created; CI workflow file created (cannot be verified without a remote) |

## Classification: GREENFIELD (empty repo)

Assumptions stated explicitly: the name Quand, the `.quand` extension, Python-like indentation syntax, and a Rust compiler, per the README recommendations. New licence: MIT OR Apache-2.0 (file `LICENSE`).

## Initial threat model (summary, details in security-model.md)

Untrusted compiler input (parser DoS/stack-overflow via recursion → mandatory depth limit), supply chain (dependencies), runtime escape, FFI/unsafe, filesystem/network default-deny, secrets, permissioned AI tools, crypto agility.
