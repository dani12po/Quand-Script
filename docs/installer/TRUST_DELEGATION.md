# Trust Delegation

```text
Embedded root keys (binary) -> verify signed trust metadata
  -> delegated release keys (+ sequence window + min sequence)
  -> verify signed release manifest (key harus root ATAU delegated-in-window)
  -> artifact SHA-256/size -> transactional install -> persist state
```

Implemented & tested rules:
- A delegated key is in the keyring only if the root metadata is valid & unexpired.
- Manifests outside the delegated sequence window (`from..=until`) are rejected.
- Effective sequence floor = max(metadata.min, highest local state, env).
- Metadata can be rotated: a newer metadata_version is accepted; the installer
  rejects a metadata_version lower than stored state (metadata anti-rollback).
- A delegated key must not sign trust metadata (root ring only).
