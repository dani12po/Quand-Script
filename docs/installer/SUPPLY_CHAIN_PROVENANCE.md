# Supply Chain Provenance

Status: **PARTIAL**. The release workflow includes the step
`actions/attest-build-provenance` (SHA `e8998f949152b193b063cb0ec769d69d929409be`,
v2, verified via the GitHub API) with permissions `id-token: write` +
`attestations: write` for the build job only.

Not yet proven: the workflow has never been executed on GitHub, so there is no
real attestation verifiable in this session. Any provenance claim
before the first run = BLOCKED. Reproducible build: not yet tested (two identical
builds were not compared) — not claimed.
