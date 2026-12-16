# Production Trust — Owner Ceremony & Operations

Status: **no production key exists**. `PRODUCTION_ROOT_KEYS` in
`crates/quand/src/trust.rs` is intentionally empty (test-locked). This document
is the complete procedure for the owner to create trust — an agent must never
generate, hold, or transmit a production private key.

## Roles (separation of duties)

- **Owner (root holder):** performs the ceremony, controls root-key custody,
  approves provisioning changes. Only the owner (or named deputy) holds root material.
- **Release operator:** builds artifacts, requests signatures, publishes metadata.
  Never holds the root key; uses a delegated signing key (below).
- **Signing service (optional, future):** holds delegated keys in an HSM/KMS,
  exposes sign/verify APIs; CI authenticates with short-lived credentials.
  No credential exists today and none is faked in this repo.

## Root key generation (offline ceremony)

1. Air-gapped machine, verified OS install, no network. Two-person rule.
2. Generate Ed25519 keypair with the project's audited tooling (same curve the
   verifier uses via `ed25519-dalek`); record key_id (e.g. `owner-root-YYYY`).
3. Export **only the 32-byte public key (64 hex)** and its SHA-256 fingerprint.
   Private key → offline custody (hardware token + sealed backup per owner policy);
   never on a networked disk, never in git/chat/logs/build cache.
4. Validate before any provisioning:
   `scripts/validate-public-key.ps1 -KeyId <id> -PublicKeyHex <64hex>`
   (format, non-zero, not already provisioned; prints fingerprint).
5. Provisioning = reviewed change to `PRODUCTION_ROOT_KEYS` in `trust.rs`
   containing `{key_id, public_key_hex}` — public material only. Merge requires
   owner approval; CI must show doctor trust-root still BLOCKED until merged.

## Verify the installed public key equals the ceremony key

1. From a clean checkout of the merged commit, run `scripts/validate-public-key.ps1`
   with the ceremony-exported key: it must report `duplicate_check` hitting the
   embedded entry (i.e. the key is present) — mismatched hex will not collide.
2. Independently recompute the fingerprint from the ceremony export and compare
   to the script output (out-of-band channel, e.g. read aloud by both witnesses).
3. Rehearse end-to-end with a *test* delegated key first: sign a test manifest,
   publish to a loopback endpoint, `QUAND_RELEASE_BASE=http://127.0.0.1:<port> quand install`
   must verify and install; tampered artifact must be rejected.

## Delegated signing, rotation, revocation

- Root signs trust metadata (`trust-metadata.txt`: delegated keys, windows,
  `metadata_version`, `min_release_sequence`). Delegated release keys sign
  release manifests/artifacts day-to-day.
- **Rotation:** issue new delegated key → publish metadata with higher
  `metadata_version` containing both keys during overlap → sign next release
  with new key → publish metadata removing old key. Anti-rollback state in
  clients (`highest_sequence`) makes stale metadata fail closed.
- **Revocation:** publish metadata without the compromised key and with bumped
  `metadata_version`/`min_release_sequence`; clients reject its signatures.
  A revoked artifact already installed is handled by update/rollback flow,
  not silent mutation.
- **Expiry/freshness:** metadata windows are verified against client time;
  expired metadata fails closed — operators must re-publish timely metadata.

## Publication & recovery

- Publish `trust-metadata.txt` + `release-manifest.txt` + artifacts under
  `$QUAND_RELEASE_BASE`; never edit signed files in place (bump versions).
- Lost root key: recovery requires a new root provisioned by a reviewed change
  (clients bootstrap-trust only embedded roots, so this is a coordinated
  re-release — rehearse the runbook before it is needed).
- Backup: root private-key backup per owner custody policy; losing *both*
  copies means permanent re-root. Test restore of *verification* (public side)
  regularly; never test-restore by exposing the private key.

## What "done" looks like

`quand doctor` trust-root line PASS on a clean machine; a signed package
installs via the official URL path; tampered/expired/revoked variants are
rejected; all four negative cases are recorded as evidence. Until then every
official-distribution claim about signing remains BLOCKED.
