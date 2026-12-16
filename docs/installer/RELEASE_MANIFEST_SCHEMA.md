# Signed Release Manifest Schema v1

Textual `key=value` format, one per line. Strict parser
(`trust::parse_manifest`): unknown/duplicate/empty fields are rejected,
maximum size 1 MiB, leading UTF-8 BOM tolerated.

Required fields: `schema_version, product, release_version, release_channel,
release_sequence, published_at, expires_at, minimum_bootstrap_version,
platform, architecture, artifact_name, artifact_size, artifact_sha256,
artifact_url, key_id, signature_algorithm, signature`.

## Canonical payload (what is signed)

Fixed order above **without** `signature`; serialization is `name=value\n`,
one per line. Source-file order/format does not matter (tested:
shuffled fields still verify — the payload is built from the struct).

## Example (TEST ONLY — not an official release)

```text
schema_version=1
product=quand-sdk
release_version=1.0.0
release_channel=stable
release_sequence=10
published_at=1700000000
expires_at=1893456000
minimum_bootstrap_version=0.2.0
platform=windows
architecture=x86_64
artifact_name=quand.exe
artifact_size=12345678
artifact_sha256=<64 hex>
artifact_url=https://example.invalid/quand.exe
key_id=test-key-7
signature_algorithm=ed25519
signature=<128 hex>
```

The legacy SDK manifest (Phase 01 `sdk-manifest.json` + `checksums.sha256`)
continues to be used by the local path; its official classification is **UNTRUSTED_LOCAL** —
it is never promoted to TRUSTED without the signed manifest above.
