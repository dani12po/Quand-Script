# Official Release Channel Runbook

Status: **BLOCKED** — the official endpoint does not exist yet; bare `quand install` still
fails honestly (without a fictional URL).

When the owner is ready:
1. Publish artifacts via the protected release workflow (protected tags).
2. Host the artifacts + `trust-metadata.txt` + `release-manifest.txt` at the official base URL (HTTPS).
3. Set `QUAND_RELEASE_BASE=<url>` in the bootstrap distribution (or embed the base at provisioning time).
4. Test: `quand install` (bare) → signed chain → doctor PASS trust → update/rollback.
Channel: stable by default; beta/nightly only as an explicitly different base.
