# Protected Release Pipeline

Status: **BLOCKED for production signing** (requires an owner secret/KMS).
The current workflow `.github/workflows/release.yml`: draft, tag-triggered,
`contents: read`, has never been run on GitHub, and actions are not yet
pinned by SHA (gap noted — SHA values are not invented).

Target structure once the owner enables signing:
1. Build job (read-only): test + build + package per runner.
2. A **separate** signing job, with a protected `environment:`, runs only from
   an approved tag/release; signing-secret access in this job is minimal.
3. Job verify: run `quand trust verify` on the signing output artifact.
4. Manual publish after verification is green.

This separation ensures that the regular build workflow (including from forks/PRs)
never has access to the private key.
