# Production Trust Ceremony (owner runbook)

Status: **BLOCKED — not yet executed**. The agent does not create a production key.
Full procedure in `docs/installer/OWNER_KEY_CEREMONY.md`; execution summary:

1. Prepare an offline machine and two people (operator + witness); record an audit trail.
2. Generate a root key offline in hardware-backed storage where available.
3. Export the public key only; compute the fingerprint; confirm independently via a second channel.
4. Validate locally: `scripts/validate-public-key.ps1 -KeyId <id> -PublicKeyHex <hex>`
   (format + fingerprint + duplicate check; does not change any code).
5. Delegate the release key via root-signed trust metadata (limited sequence window).
6. Provisioning: a separate PR adds the root PUBLIC key to `PRODUCTION_ROOT_KEYS`
   only after explicit owner approval; verify `quand trust status` = CONFIGURED.
7. Negative test: foreign/revoked/expired keys rejected; encrypted root backup stored separately.
8. Emergency: revoke via new metadata (revoked) → next release; leaked root → new bootstrap root.

The private key never enters the repository, ordinary CI, logs, or chat.
