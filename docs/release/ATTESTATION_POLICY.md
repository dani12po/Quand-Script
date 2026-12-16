# Attestation Policy

Classification of verification results (script `verify-attestation.ps1`):
PASS_CRYPTOGRAPHICALLY_VERIFIED (only the successful cosign path) ·
PASS_DIGEST_ONLY (digest + binding match; cryptography not yet) ·
FAIL_DIGEST_MISMATCH · FAIL_INVALID_SIGNATURE · FAIL_IDENTITY_MISMATCH ·
BLOCKED_VERIFICATION_TOOL_UNAVAILABLE · BLOCKED_MISSING_ATTESTATION.

Policy: no path produces a cryptographic PASS from a digest alone.
Cosign is not yet installed on this machine (honest BLOCKED). The workflow includes an
attest-build-provenance step (SHA e8998f9…); real verification awaits the first run.
Implementation details: `docs/installer/ATTESTATION_VERIFICATION.md`.
