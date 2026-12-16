# Signing Service Readiness

Status: **BLOCKED** — no KMS/HSM/credential is available in this session.

Interface readiness:
- The installer verifier depends only on the keyring (embedded roots + signed delegation) —
  replacing the signer backend does not change the manifest/verification format.
- The test signer is isolated in test code (deterministic test seeds), strictly separate from production.
- The production signer must fail explicitly if configuration/credentials are empty (no dummy fallback).

What the owner needs for activation: choose a KMS/HSM, create a release key there,
delegate it via the root, wire up the protected signing job (GitHub environment).
