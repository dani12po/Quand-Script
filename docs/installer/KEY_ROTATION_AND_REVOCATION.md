# Key Rotation & Revocation

Implemented mechanism (tested): a multi-key keyring with key_id;
`revoked` keys are rejected per key; a manifest signed by a new key verifies when the ring contains
the old (revoked) key + the new one (unit `key_rotation_new_key_verifies`).

Operational procedure (owner, once the first production key exists):
1. Generate a new key offline/in a secret manager → add it to the keyring of the next release.
2. Transition period: the new release is signed by the new key; the old key stays in the ring
   to verify archives according to the written policy at that time.
3. Revocation: mark revoked in the next release; the installer rejects
   manifests signed by a revoked key for new installations.
4. Compromise: revoke immediately + rotate + announce the fingerprint (see ROOT_OF_TRUST).
5. Root rotation: a new bootstrap binary with the new embedded root; the old root
   signs the transition if still safe.
