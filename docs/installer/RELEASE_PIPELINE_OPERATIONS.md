# Release Pipeline Operations

Workflow: `.github/workflows/release.yml` (DRAFT, has never run on GitHub).

- Trigger: tag `v*` saja. Permissions job build: `contents: read`,
  `id-token: write`, `attestations: write` (for provenance only).
- Actions ter-pin full SHA, diverifikasi via GitHub API (PGP-verified commits):
  checkout v4.2.2 `11bd719…`, rust-toolchain stable `e3de266…`,
  upload-artifact v4 `ea165f8…`, attest-build-provenance v2 `e8998f9…`.
- Steps: test → build → smoke `sdk info` → attest provenance → upload artifact.
- Production signing: **no signing step** until the owner ceremony;
  the workflow publishes no public release.
- Concurrency group per-ref, cancel-in-progress false.
