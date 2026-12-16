# Production Trust Operations

See also `OWNER_KEY_CEREMONY.md`, `ROOT_OF_TRUST.md`, `KEY_MANAGEMENT.md`,
`KEY_ROTATION_AND_REVOCATION.md`, `TRUST_DELEGATION.md` (documents from previous phases,
still in effect).

Current operations:
- `quand trust status`: honestly reports NOT CONFIGURED.
- `quand doctor`: trust-root FAIL until the owner provisions the public root.
- The local `--from/--from-zip` path is always labeled unsigned.
- The official `--manifest/--url` path fails closed without a trusted key.

Production activation = owner decision & ceremony (Phase K checklist).
