# Release Pipeline Certification

Status: **PARTIAL — static only**. The workflow has never been executed on GitHub.

Pins verified via the GitHub API (PGP-valid commits):
- actions/checkout v4.2.2 → `11bd71901bbe5b1630ceea73d27597364c9af683`
- dtolnay/rust-toolchain stable → `e3de266d830a87de7ef0d2a8fd0427848d6e58f1`
- actions/upload-artifact v4 → `ea165f8d65b6e75b540449e92b4886f43607fa02`
- actions/attest-build-provenance v2 → `e8998f949152b193b063cb0ec769d69d929409be`

Permissions: top `contents: read`; job build menambah `id-token: write` +
`attestations: write` for the provenance step only. There is no publish/signing step.
YAML validated manually; `actionlint` is not available on this machine.
