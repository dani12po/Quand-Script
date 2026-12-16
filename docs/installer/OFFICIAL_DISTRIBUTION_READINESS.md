# Official Distribution Readiness

Status: **BLOCKED** — the official endpoint does not exist yet and is not invented.

Mechanism readiness (tested locally): discovery via base URL
(`QUAND_RELEASE_BASE` / `--url`), root-signed trust-metadata,
delegated-key-signed release manifest, size+SHA-256-verified artifacts,
transactional installation. Bare `quand install` fails honestly until the endpoint
+ production root are available from the owner.

Deployment template (owner): an HTTPS host containing
`trust-metadata.txt`, `release-manifest.txt`, artifacts per platform;
every sequence change increments `release_sequence`.
