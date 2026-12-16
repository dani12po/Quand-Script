# Trusted Release Status

| Component | Status |
|---|---|
| Signed manifest schema + canonicalization | IMPLEMENTED + VERIFIED (unit) |
| Ed25519 verification (ed25519-dalek) | IMPLEMENTED + VERIFIED (unit) |
| Keyring, unknown/revoked rejection | IMPLEMENTED + VERIFIED (unit) |
| Freshness (expiry) + anti-downgrade sequence | IMPLEMENTED + VERIFIED (unit) |
| CLI `trust status/verify`, `install --manifest`, doctor trust-check | IMPLEMENTED + VERIFIED (integration) |
| Production root key provisioned | **BLOCKED** — `PRODUCTION_ROOT_KEYS` empty; owner ceremony not yet performed |
| Signing pipeline CI | PLANNED (draft workflow without signing) |
| Network download + verified bootstrap | PLANNED |
| cargo audit/deny | BLOCKED (not installed) |

Production readiness: **NOT READY** — the mechanical trust chain is complete & tested
locally with a test key, but no production root is distributed
authentically and the release workflow has never run.
