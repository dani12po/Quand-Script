# Trusted Release Architecture

## Technology decision

- **Signature**: Ed25519 via `ed25519-dalek 2.x` (RustCrypto crate, established).
  Chosen over Sigstore for this phase: full offline verification without external
  services, a simple local keyring, no OIDC/transparency log
  adding service dependencies; Sigstore will be re-evaluated once CI
  signing is automated (see `RELEASE_SIGNING_PIPELINE.md`).
- **Hash**: SHA-256 via `sha2` (already a dependency).
- **Manifest**: format tekstual kanonik `key=value` v1 (`RELEASE_MANIFEST_SCHEMA.md`),
  not free-form JSON — deterministic, strict parser (duplicates/unknown rejected),
  no new JSON crate needed.

## Verification flow (`trust::verify`)

```text
parse (strict) -> schema==1 -> algorithm==ed25519 -> resolve key_id di keyring
  -> revoked? -> Ed25519 verify(canonical_payload) -> freshness (now vs
  published/expires) -> sequence >= minimum -> artifact size -> artifact SHA-256
  -> TrustReport{integrity, signature, trusted_signer, release_policy}
```

Failure at any step = a distinct error message (signature ≠ checksum).
The installer proceeds only if everything passes; failure does not
change the active version (verification precedes staging).
