# Security Policy — Quand

## Scope & claims
Quand is designed to be simple and secure-first (default deny, no ambient
authority, resource limits), **but no claim is made** that it is malware-free,
bug-free, or exploit-proof. Language-level boundaries are not an OS sandbox:
Quand programs run with the host process's privileges; capability checks are
a language-level runtime check (the `quand.manifest`), not OS isolation. Do
not run untrusted code as if it were isolated.

## Reporting vulnerabilities
Report privately to the repository owner (no public channel is registered
yet — do not open a public issue containing exploitation details before you
receive a response). Include: version/tag, a minimal program example (`.qd`),
manifest, and the observed impact. Target initial response: acknowledgment
within 7 days.

## Handling
Fixes are preceded by regression tests (the `tests/cli.rs` corpus) and
committed locally with a clear message; releases are cut only from tags that
pass full fmt/clippy/test gates. No secret may enter the repository or logs
(grant/deny decisions are recorded without file contents).

## Cryptographic components
The only cryptography in use is ML-KEM-768 via the RustCrypto `ml-kem`
crate (see `docs/decisions/ADR-0008-pqc-ml-kem.md`, including the upstream
audit warnings there). Package hashing uses SHA-256 from the RustCrypto
`sha2` crate. This repository implements no cryptographic algorithms of its
own.
