# Release Signing Pipeline

Status: **BLOCKED (requires an owner secret/external account)** — no
active signing step was added to this session's workflow.

Design chosen for the owner to run later:
1. Build in CI (permissions `contents: read`, artifact upload only).
2. After a green gate + approval, a separate signing job with minimal
   permissions invokes the signer (protected secret/HSM or Sigstore
   keyless via OIDC — decision at first-key creation) over the canonical
   manifest + artifact.
3. Publish the signed manifest + checksums + artifact; re-verify
   with `quand trust verify` as a post-release smoke test.

Prohibited: signing key in the repo, secrets exposed to untrusted PRs,
automatic publishing from a build branch. The current draft workflow
(`release.yml`) explicitly performs no signing/publishing.
