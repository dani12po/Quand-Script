# Security Roadmap (continuation of the existing security-model)

## Already present & tested
Cross-pipeline resource limits; filesystem capability default-deny + anti-traversal/symlink; package lockfile SHA-256 anti-tamper; panic audit; malformed corpus + fuzz smoke; integrity-verified build cache contents (Phase 1); secrets are not recorded in the grant audit.

## Follow-up roadmap (priorities)
1. **OS-level sandbox** per platform (Linux seccomp/landlock, Windows restricted token/Job Object, macOS sandbox) — a language capability ≠ OS isolation; display an explicit "unsandboxed" status for untrusted code (Objective G.3).
2. **Continuous fuzzing** (separate targets for the lexer/parser/package configuration) + `cargo audit`/`cargo deny` in CI (currently BLOCKED: the tools are unavailable on this machine).
3. **Pinning GitHub Actions to a full SHA** (BLOCKED: SHA not locally verifiable; do not fabricate one).
4. **Package signature/provenance** — a checksum proves content integrity, not publisher identity (Objective G.5); a separate signing-key design + approval is required.
5. **Secure RNG (OS CSPRNG)** for security needs — `random_int` is currently deterministic and non-cryptographic, and is forbidden for secrets (ADR-0006). Adopting the `rand`/`getrandom` crate (upstream of the ml-kem `getrandom` feature, already used for KEM) is a candidate; a dependency ADR is required.
6. **ML-DSA/AEAD** if a protocol requires them (ADR-0008 residual).
7. **Build cache integrity** — already present: the bundle hash is verified before use (Phase 1). Remote cache: not yet, and must not be added without authentication + isolation.

## Principles
No claim of "100% safe". Every new control must have a negative (abuse) test alongside a positive test.
