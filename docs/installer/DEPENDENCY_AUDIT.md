# Dependency Audit

Commands attempted in this session:
- `cargo audit` → **BLOCKED**: `error: no such command: audit` (exit 101).
- `cargo deny check` → **BLOCKED**: `no such command: deny`.
- `cargo tree --depth 1`: quand 0.2.0; cranelift* 0.122.0 (7 crates),
  ed25519-dalek 2.2.0, ml-kem 0.3.8, sha2 0.10.9, ureq 3.6.0, zip 9.9.0.

No audit PASS claim. New dependencies in this session: `ureq` (rustls +
webpki roots, verified TLS), `zip` (rust-zip, deflate). Both are
well-maintained crates with trusted roots; the supply-chain risk of the
new dependencies is recorded here until the owner/CI can run `cargo audit`.
