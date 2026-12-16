# Owner Key Ceremony (owner procedure)

Status: **BLOCKED — not yet performed**. This document is a procedure for the owner
to perform personally; the agent does not create a production key on the owner's behalf.
Private keys never enter the repo/chat/ordinary CI.

## Model

- **Root key** (offline, same person/air-gapped): authorizes release keys
  via signed trust metadata. Used as rarely as possible.
- **Release key(s)** (delegated, limited sequence window, revocable):
  sign the release manifest.
- Storage: the root on encrypted offline media + a physically separate backup;
  release keys in the owner's secret manager/HSM/KMS.

## Procedure (EXAMPLE commands — verify the tooling on the owner's machine)

```bash
# 1. Generate root + release keypair (contoh dengan openssl; pemilik verifikasi alat)
openssl genpkey -algorithm ED25519 -out root.key        # JANGAN bagikan file ini
openssl genpkey -algorithm ED25519 -out release.key
# 2. Export public key mentah 32-byte (hex) — hanya bagian publik yang dibagikan
openssl pkey -in root.key -pubout -outform DER | tail -c 32 | xxd -p -c 32
# 3. Tambahkan root PUBLIC key ke PRODUCTION_ROOT_KEYS di trust.rs (revie­w PR terpisah)
# 4. Root menandatangani trust metadata yang mendelegasikan release key
#    (format: docs/installer/SIGNED_TRUST_METADATA.md) — pembuatan file
#    memakai tool signing pemilik; verifikasi: quand trust verify ...
# 5. Uji: sign manifest uji dengan release key (test terisolasi) ->
#    quand trust verify <manifest> <artifact> --trust-metadata <meta> == PASS
# 6. Uji pencabutan: set revoked -> verify == REJECT
# 7. Backup root (enkripsi, lokasi terpisah) + catat fingerprint publik
```

Steps using a tool other than openssl (HSM/KMS/Sigstore) replace steps
1/4 — the metadata format & installer verification do not change.

## If compromised

Revoke the compromised key in the next release (revoked keys stay in the keyring),
rotate the release key by the root, announce the new fingerprint via a channel separate
from the artifacts. Compromised root: a new bootstrap with the new embedded root.
