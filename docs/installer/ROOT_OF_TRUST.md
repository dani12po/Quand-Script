# Root of Trust

## Establishment (owner procedure, not yet run)

1. On a trusted offline machine, generate an Ed25519 root keypair (the private
   key never enters the repo/binary/CI).
2. Insert the **public** key as a `PRODUCTION_ROOT_KEYS` entry
   `(key_id, [u8;32])` in the release build.
3. Release signing keys are delegated: the root signs delegation
   metadata (key_id + pubkey + validity period) — the delegation format is
   first-signing-phase work; the installer now supports multiple keys
   in the keyring + revoked flag, which is its mechanical prerequisite.

## Rotation & revocation

- New keys are added to the next release's keyring (overlapping transition
  unit-tested: a new-key manifest verifies with a ring containing the old
  revoked key + new active key).
- Revocation: set `revoked` on the next release's keyring entry; manifests
  signed with a revoked key are rejected for new releases. Historical
  manifests signed with a later-revoked key: the transition policy
  (still verifiable for archives, rejected for new installations) is set by
  the owner at the first revocation event — do not improvise silently.

## Compromise / recovery

If a signing key leaks: revoke immediately in the next release, rotate to a
new key by the root, announce the new fingerprint via a channel separate from
the artifact. If the root leaks: trust must be rebuilt from a new bootstrap
binary (new root embedded) — which is why the root is never
on a server/in CI.

## Distribution

The public root key may only be inserted via a release commit reviewed by
the owner. `quand trust status` shows the embedded key count so users
can compare it against the official announcement.
