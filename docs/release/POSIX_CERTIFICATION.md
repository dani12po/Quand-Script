# POSIX Certification (certify.sh)

`scripts/certify.sh` is a POSIX mirror of `scripts/certify.ps1`
(the same JSON schema v1). Stages: environment, fmt, clippy, test, build-release,
reproducible-build (hash→touch→rebuild→compare), cargo-audit/cargo-deny
(BLOCKED when the tool is absent), sdk-package-and-installer-smoke.
`--quick` covers only environment + quick mode (used by the CI workflow).

Compatibility: POSIX sh, `sha256sum` where available, otherwise `shasum -a 256`,
`mktemp -d`, optional git metadata. **Status in this session: IMPLEMENTED, not yet
executed** (no bash/WSL distribution on this development machine) —
first execution occurs in Linux/macOS CI by the owner.

Update in this session: the report now also carries the fields `reproducibility`,
`crash_recovery`, `filesystem_durability`, `native_platform_evidence`,
`release_candidate`, `attestation`, `provenance` (computed from stage
results; the schema remains v1 and existing fields are unchanged). The
`reproducible-build` stage compares the hash before and after a forced rebuild.
