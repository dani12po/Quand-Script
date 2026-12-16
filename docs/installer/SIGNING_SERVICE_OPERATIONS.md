# Signing Service Operations

Status: **BLOCKED** — no KMS/HSM/signing secret is available
for this session, and no production signing was run.

Operating design (once the owner provides):
- Release key in KMS/HSM, access only for the protected signing job (not the build).
- The offline root signs delegation trust metadata.
- Every signing is recorded (service audit log).
Lihat `RELEASE_SIGNING_PIPELINE.md` & `OWNER_KEY_CEREMONY.md`.
