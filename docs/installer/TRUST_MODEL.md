# Quand Trust Model

```text
Owner (offline root key, TIDAK di repo/binary)
  └─ mendistribusikan public root key di dalam binary rilis (PRODUCTION_ROOT_KEYS)
       └─ Release signing keys (didelegasikan, dapat dirotasi/dicabut)
            └─ Signed release manifest -> artifact hash -> SDK artifact
```

- The installer **never** takes a public key from the manifest being
  verified. The keyring comes from the binary (embedded) ± the developer
  trust file (`QUAND_TRUST_ROOT_FILE`, for local testing only).
- Currently `PRODUCTION_ROOT_KEYS` is **empty** (a unit test locks this):
  `quand trust status` reports NOT CONFIGURED and official-channel installation
  (`install --manifest`) will fail unknown-key until the owner key ceremony.
  This is intentional — the local `--from` path still works but is explicitly
  labeled "unsigned local package ... authenticity NOT verified".
- Tiered statuses are never conflated: INTEGRITY_VERIFIED (hash matches)
  is not SIGNATURE_VERIFIED nor TRUSTED_SIGNER_VERIFIED.
