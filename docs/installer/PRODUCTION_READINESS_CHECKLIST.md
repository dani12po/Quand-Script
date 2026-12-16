# Production Readiness Checklist

| Gate | Status |
|---|---|
| Transactional installer + rollback | DONE (tested) |
| Lock fencing + crash recovery | DONE (tested locally) |
| Safe ZIP + network signed install | DONE (local/loopback) |
| SDK packaging + templates + clean simulate | DONE |
| Actions SHA-pinned (API-verified) | DONE |
| Owner key ceremony | **BLOCKED — awaiting the owner** |
| Production root in `PRODUCTION_ROOT_KEYS` | **BLOCKED** (intentionally empty) |
| Signing service/KMS | **BLOCKED** |
| Workflow executed on GitHub | **BLOCKED** (never) |
| Linux/macOS native E2E | **BLOCKED** (no runner/fully installed target) |
| `cargo audit/deny` green | **BLOCKED** (tooling absent) |
| Apple notarization | **BLOCKED** (not claimed) |

Highest proven level: **Level 2 — Locally Verified**.
