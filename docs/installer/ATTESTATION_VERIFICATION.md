# Attestation Verification

Step `attest-build-provenance` exists in release.yml (SHA `e8998f9…`, v2,
verified via API) with job-specific id-token/attestations write permissions.
**Not yet verified**: no real attestation has been produced/checked
on this machine (the workflow has not run; `gh` is not available).

Local verification available now: `scripts/verify-artifact.ps1`
(SHA-256 + artifact size vs expectation; exit 0/1/2) — proven PASS on the RC zip.
Integrity ≠ provenance: attestation becomes meaningful only after the first run.

## Local verification script (External Certification session)

`scripts/verify-attestation.ps1` verifies: the artifact exists, SHA-256 ==
expectation, size (optional), the attestation file exists and **binds the expected
digest textually**. Tested locally: PASS on the RC zip + synthetic attestation
containing the digest; REJECT on wrong digest & missing attestation file.
**Explicit limitation**: this is a digest-binding check only, not cryptographic
Sigstore verification (`cosign`/`gh` not available on this machine).

`scripts/validate-public-key.ps1` validates a proposed owner public root key
(64-hex format, non-zero, SHA-256 fingerprint, duplicate check vs
`PRODUCTION_ROOT_KEYS`) without generating a key or changing code.

## Result classification (Native Certification session)

`verify-attestation.ps1` now separates four layers and emits only:

- `PASS_DIGEST_ONLY` — digest+size+binding match; cryptography not yet checked.
- `PASS_CRYPTOGRAPHICALLY_VERIFIED` — only if cosign is available **and** passes.
- `FAIL_DIGEST_MISMATCH` / `FAIL_INVALID_SIGNATURE` / `FAIL_IDENTITY_MISMATCH`.
- `BLOCKED_VERIFICATION_TOOL_UNAVAILABLE` — `-RequireCryptographic` without cosign.

Proven locally: PASS_DIGEST_ONLY on the RC zip; wrong-repo → FAIL_IDENTITY_MISMATCH;
wrong-digest → FAIL_DIGEST_MISMATCH; RequireCryptographic → BLOCKED (exit 1).
