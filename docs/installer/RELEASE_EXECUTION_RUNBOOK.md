# Release Execution Runbook (for the owner)

Prerequisites: ceremony complete, public root provisioned, signing configured.

1. Commit the entire verified working tree (required so the workflow
   runs on exactly the same source that was tested locally).
2. Push `main`; Actions → "Cross-Platform Certification" → Run workflow
   (workflow_dispatch). Record the run ID + per-platform results.
3. Create the protected tag `v0.2.0` (matching the then-current version) → release.yml.
4. Ensure the attestation step is green; download the artifact; verify locally:
   `scripts/verify-artifact.ps1` + `quand trust verify <manifest> <artifact> --trust-metadata <meta>`
   (requires cosign for a full cryptographic provenance claim).
5. Publish the release manually as owner; test production installation from a clean machine.
6. Announce the public-root fingerprint via a channel separate from the artifact.

Do not publish until steps 2–4 are green.
