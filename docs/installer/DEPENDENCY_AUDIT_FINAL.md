# Dependency Audit Final

Run in this session with locally installed tooling:
- `cargo install cargo-audit` (0.23.0) → `cargo audit`: **PASS** after
  real remediation — 1 vulnerability found (curve25519-dalek 4.1.3,
  RUSTSEC-2026-0620 AVX-512) and fixed by upgrading
  `ed25519-dalek 2.2.0 → 3.0.0` (curve25519-dalek 5.1.0). 138 crates scanned.
- `cargo install cargo-deny` (0.22.3) → `cargo deny check`: **PASS**
  (advisories ok, bans ok, licenses ok, sources ok) with the new `deny.toml`.
  Licenses in use: MIT/Apache-2.0(+LLVM exception)/BSD/CC0/CDLA-Permissive-2.0/
  Unicode-3.0/Unlicense/Zlib; LGPL-2.1-or-later only in the scoped r-efi exception.
- Transitive: cranelift*, ureq+rustls+webpki-roots, zip, ml-kem, sha2.
