# Production Key Ceremony Runbook

Operational companion to `OWNER_KEY_CEREMONY.md` (full procedure there).

Owner execution checklist:
1. Offline machine, two people if possible (operator + witness), record an audit trail.
2. Generate the root key (hardware-backed if available; otherwise: encrypted offline file + physically separate backup).
3. Export only the public key; compute the fingerprint (SHA-256 over the public key bytes), verify via a second path.
4. Revoke? Not yet — delegate the release key (sequence window) with root-signed trust metadata.
5. Provision: a separate PR adds the root PUBLIC key to `PRODUCTION_ROOT_KEYS`; `quand trust status` must change to CONFIGURED.
6. Negative test: foreign/revoked-key manifests are still rejected.
7. Keep the private root offline; the emergency procedure = `KEY_ROTATION_AND_REVOCATION.md`.

None of the above steps was performed by the agent. Private keys never touch the repo/CI/logs.
