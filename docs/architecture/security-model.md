# Security Model (initial — Phase 0)

Principle: secure-by-default, least privilege, explicit capability, auditability. Not a 100%-safe guarantee.

| Asset/threat | MVP mitigation (Phase 1) | Later phases |
|---|---|---|
| Untrusted source input to the parser | parser+interpreter depth limits, deterministic errors, no `unsafe` | lexer/parser fuzzing (Phase 2) |
| Supply chain | zero-dependency crate (std only) — minimal attack surface | pinning, lockfile, audit (Phase 5/7) |
| Runtime escape / system access | interpreter without FFI, without file/network/env/process | capability-based permissions (Phase 3/7) |
| Secrets | no secrets in the repo; no secret API in the MVP | SDK secret handling (Phase 4) |
| Crypto | no crypto in the MVP; home-grown algorithms prohibited | NIST PQC + tested libraries, crypto agility (Phase 8) |
| AI tools | no AI in the MVP | permissioned + audit trail (Phase 9) |
| Unsafe | MVP crate without `unsafe` blocks | explicit & localized unsafe (Phase 3) |

Residual MVP risk: a slow interpreter (not a security issue), no OS sandbox yet, diagnostics can leak local paths (normal for a local CLI).
