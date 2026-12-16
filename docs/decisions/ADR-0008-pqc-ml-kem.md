# ADR-0008 — Post-Quantum: ML-KEM-768 via RustCrypto `ml-kem` (V09/P04, partial)

Status: implemented as a Quand builtin; scope is stated exactly below. **Not** a claim of "quantum-proof" for the language/applications.

## Context
Pack P04 requires: verified standards, maintained libraries, no home-grown algorithms, no silent downgrades. The owner approved adding a PQC dependency.

## Decision
- Algorithm: **ML-KEM-768 (FIPS 203)** from the **`ml-kem` 0.3.8 (RustCrypto)** crate, feature `getrandom` (OS CSPRNG for keygen/encapsulate — part of the crate's design, not an RNG of this repo's own making). Crate license: MIT OR Apache-2.0.
- Quand API (all returning `Result[String, String]` containing hex, so callers can handle failures explicitly):
  - `pq_kem_keygen() -> Result[String,String]` → `"pk_hex:sk_hex"` (sk = 64-byte seed).
  - `pq_kem_encap(pk_hex) -> Result[String,String]` → `"ct_hex:shared_secret_hex"`.
  - `pq_kem_decap(sk_hex, ct_hex) -> Result[String,String]` → shared-secret hex. A wrong key/ciphertext yields an unrelated shared secret (implicit rejection per the algorithm), **not** an error — callers must authenticate the shared secret at the protocol layer (AEAD, etc.) not yet present in Quand.
- **No** algorithm negotiation, hybrid mode, downgrade, key storage, rotation, or handshake at this layer — all out of scope and requiring a dedicated protocol design. There is no silent downgrade because there is no negotiation at all.

## Evidence
- Unit test `pq::tests::kem_roundtrip_and_wrong_key` passes (roundtrip matches; wrong key → different shared secret).
- Integration test `pqc_kem_roundtrip_via_quand` passes through the Quand CLI.

## Residual risk (honest)
- Upstream crate warning: the implementation **has never been independently audited** ("never been independently audited", docs.rs ml-kem). Do not use for production data without further audit/risk assessment.
- Hex strings are a transport encoding, not secure key storage; a seed in memory/a string can leak through logs if a program prints it (programmer responsibility).
- Side channels: depend on the crate implementation (constant-time is attempted upstream; not verified here).
- ML-DSA/SLH-DSA signatures, AEAD, hash, KDF: **not yet** integrated (follow-up steps; require a better bytes API design than hex).

## Rejected alternatives
- Writing ML-KEM oneself: explicitly prohibited.
- Delaying all PQC until an independent audit is available: would mean no progress; the owner's decision is to accept this documented risk for a prototype.
