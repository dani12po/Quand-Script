# SBOM (software bill of materials) — 2026-12-15

Generated from `cargo tree` (versions locked in `Cargo.lock`). The Quand project itself: `quand 0.1.0` (MIT OR Apache-2.0).

## Direct dependencies
| Crate | Version | Upstream license | Purpose |
|---|---|---|---|
| sha2 | 0.10.9 | MIT OR Apache-2.0 | SHA-256 for the package lockfile & checksums (V07/V08) |
| ml-kem | 0.3.8 | MIT OR Apache-2.0 | ML-KEM-768 FIPS 203 (ADR-0008) |

## Transitive (summarised from cargo tree)
ml-kem → cpufeatures 0.3.2, hybrid-array 0.4.16 (ctutils/cmov/typenum), keccak 0.2.3, kem 0.3.0, crypto-common 0.2.2, module-lattice 0.2.7, rand_core 0.10.1, sha3 0.12.0, shake 0.1.0, getrandom 0.4.4 (feature getrandom), cfg-if, num-traits; build-dep: autocfg.
sha2 → cfg-if 0.1.5, cpufeatures 0.2.17, digest 0.10.7 (block-buffer, crypto-common 0.1.7, generic-array); build-dep: version_check.

All from the RustCrypto ecosystem / generally licensed MIT/Apache-2.0 — final per-crate license verification must be performed before a public release (follow-up step V08; `cargo deny` is not yet available on this machine → recorded BLOCKED, not PASS).

## Reproducibility check (2026-12-15)
Two consecutive release builds (with the exe deleted in between) produced an identical SHA-256:
`3FBCBDF1F62932B4CAB6842AA792F3328CEBDB445C4F374B79C39A6EB013915A`
Note: this is evidence of reproducibility on the same machine/toolchain, not a guarantee across environments.
