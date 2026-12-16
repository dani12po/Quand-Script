# Anti-Rollback Policy

## Layers (implemented)

1. **Signed floor**: `min_release_sequence` in the signed root trust metadata.
2. **Persisted state**: `<root>/trust-state.txt`
   (`highest_sequence`, `metadata_version`) written atomically (tmp+rename)
   only after a successful official installation; loaded before official verification.
3. **Env**: `QUAND_MIN_SEQUENCE` only *raises* the floor (max of all
   sources via `effective_min_sequence`) — never the sole
   source, and cannot lower the floor from metadata/state.

## Safe failure

Corrupt/unreadable state → official installation rejected (safe failure, doctor FAIL
anti-rollback state); missing state (moved folder) → floor reverts to
metadata/env (reduced protection, not permanently locked — recovery:
the latest official install re-seeds the state).

## Honest limitations

An attacker who controls the user's machine can rewrite state/binary —
this anti-rollback protects against replay/downgrade by a third party
(old manifest) on a machine whose binary is intact, not against a malicious
machine owner. Intentional downgrade for users remains possible
via the local `--from` path without a manifest (unsigned label), not a silent bypass.
