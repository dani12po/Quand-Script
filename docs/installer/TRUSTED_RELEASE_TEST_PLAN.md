# Trusted Release Test Plan

## Implemented (unit `trust.rs`, deterministic test key)

| Scenario | Test result |
|---|---|
| Valid signature + artifact | PASS |
| Manifest altered after signing | REJECT (invalid signature) |
| Artifact altered (size/hash) | REJECT |
| Unknown key / wrong key | REJECT |
| Algorithm not ed25519 | REJECT |
| Unsupported schema | REJECT |
| Expired / not yet valid | REJECT |
| Revoked key | REJECT |
| Downgrade (sequence < minimum) | REJECT |
| Duplicate/unknown field, truncated signature | REJECT |
| Rotation: new key + old revoked in ring | PASS |
| Production ring empty (no ceremony yet) | PASS (locked by test) |
| BOM in legacy checksums | PASS (Phase 02 installer regression) |

Integration: `trust status` honestly NOT CONFIGURED; the legacy installer flow
stays green (100 tests). Verification failure does not touch the active
version (verification precedes staging).

## Not yet (BLOCKED)

Production signature, network download+verify, malicious zip archives,
manifest fuzzing (smoke via the malformed cases above; fuzz harness = future).
