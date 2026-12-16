# Signing Service Architecture

Status: **BLOCKED** — no KMS/HSM/secret is available for this session;
no private key was created.

Target design (chosen once the owner provides):
- Option A: release key in the owner's KMS/HSM; a separate signing job
  with a protected environment signs the canonical manifest;
  the offline root delegates that key via trust metadata.
- Option B: Sigstore keyless (OIDC workflow identity) — re-evaluated once
  the CI pipeline is truly active; the installer currently verifies Ed25519,
  so Option A is the directly compatible path.

The installer verification interface does not change with the choice above:
keyring + delegated metadata is the sole integration point.
