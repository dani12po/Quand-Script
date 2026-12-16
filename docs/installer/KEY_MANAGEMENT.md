# Key Management (procedure, no production key yet)

Status: **BLOCKED on the owner ceremony** — no production key was
generated in this session (forbidden by the phase instructions).

1. **Root key**: offline, owner only. The private key is stored on encrypted offline media
   with a physically separate backup copy. Never in CI/the repo.
2. **Release keys**: delegated by the root; short-lived; stored in a secret
   manager/HSM once the signing pipeline is enabled.
3. **Distribution**: the public key is embedded in the binary (`PRODUCTION_ROOT_KEYS`)
   via a reviewed release; the fingerprint is announced through a separate channel.
4. **Test keys**: only in test code (`SigningKey::from_bytes` fixed seed
   in `trust.rs` tests). Test keys never enter the production keyring —
   guarded by the unit test `embedded_production_ring_is_empty_until_ceremony`.
