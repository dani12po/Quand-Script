# Phase 03 Initial Audit

Date: 2026-12-15 · HEAD `ecc9386`, branch `main`, 59 working-tree entries (retained).

| Component | Status | Finding |
|---|---|---|
| Ed25519 signature verification | IMPLEMENTED+VERIFIED | `trust.rs verify`: schema→algo→key→revoked→sig→freshness→sequence→artifact |
| Canonical manifest | IMPLEMENTED | Fixed-order payload struct (not file order) |
| Production root ring | IMPLEMENTED (empty by design) | `PRODUCTION_ROOT_KEYS = &[]`; a test locks in the emptiness |
| Developer trust file | IMPLEMENTED (dev-only) | `QUAND_TRUST_ROOT_FILE`; doctor reports it as developer, not production |
| Delegated release keys | **MISSING → built in this phase** | The keyring is currently only a list of direct keys; no root-signed metadata |
| Anti-rollback | PARTIAL | `QUAND_MIN_SEQUENCE` env only — not a trust source; no persistent state |
| Installer transaction | IMPLEMENTED | staging→rename→active; rollback on failure |
| Concurrency | **SECURITY RISK → fixed in this phase** | No cross-process lock; two processes can interleave active.txt |
| TOCTOU verify→copy | PARTIAL | A local source can change between verify & copy (documented residual) |
| Release workflow | PARTIAL | Draft never run on GitHub; actions not yet SHA-pinned; no signing |
| cargo audit/deny | BLOCKED | Commands absent from the toolchain (exit 101) |
