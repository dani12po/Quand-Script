# CI Supply Chain Security

Actual state:
- `ci.yml`: checkout + stable toolchain (not SHA-pinned — debt),
  `permissions: contents: read`, fmt/clippy/test/examples.
- `release.yml`: DRAFT, has never run on GitHub; `v*` tag trigger;
  read permissions; upload-artifact only; no signing/publish.

Gaps (recorded, not silently fixed in this session):
- Actions not yet pinned to immutable SHAs.
- Matrix is ubuntu only (CI) — Windows/macOS runners not yet verified.
- No provenance attestation.

Gate before the first release workflow is really run: pin SHAs,
test all runners, separate a least-privilege signing job.
