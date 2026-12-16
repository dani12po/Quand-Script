# Quand Installer Security Model

## Implemented

- **Integritas**: `checksums.sha256` diverifikasi SHA-256 per file +
  binary hash in `sdk-manifest.json`; mismatch/tamper is rejected and installation
  is rolled back (staging discarded, active version unchanged). Tested via unit+integration+E2E.
- **Path safety**: komponen path paket divalidasi (tanpa absolut/`..`);
  version names are validated against a strict charset; uninstall only within the root.
- **Safe name-conflict handling**: `quand install <dir>` selects the SDK only if
  `sdk-manifest.json` exists; the legacy package folder (`quand.pkg`) remains the package path.
- **Defaults**: no admin rights; no network; no execution of project code
  during install; no telemetry.

## Explicitly not yet available (BLOCKED/PLANNED)

- **Signature verification**: no signing key/infrastructure — checksums are
  **not** proof of authenticity (a malicious server can replace both).
- Secure download (HTTPS pinning/host allowlist/timeout): no network path
  exists at all in this phase.
- Downgrade protection, manifest-substitution protection: requires signed
  metadata (design: Ed25519/Sigstore to be evaluated when the first release is made).

Do not claim the installer is production-secure before signatures are verified.
