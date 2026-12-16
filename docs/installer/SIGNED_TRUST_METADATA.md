# Signed Trust Metadata (implemented)

Textual `key=value` v1 format, signed with the **root key** (not a release key):

```text
schema_version=1
metadata_version=<monotonik naik>
expires_at=<unix>
min_release_sequence=<lantai anti-downgrade dari metadata>
key_id=<root key id>
signature_algorithm=ed25519
key=<delegated_id>:<hex64>:<from_sequence>:<until_sequence|inf>   # boleh banyak, unik
signature=<128 hex>
```

Canonical payload: single-value fields in fixed order + `key=` lines sorted by key_id.
Strict parser (duplicate single-value fields & delegated ids, unknown
fields rejected). Verification (`verify_trust_metadata`): schema, known root key &
not revoked, Ed25519 signature, expiry. Expired metadata → rejected.
