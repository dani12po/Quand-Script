# External Certification Baseline

Date: 2026-12-15 · HEAD `ecc9386`, 60 working-tree entries.

| Area | Present | Missing |
|---|---|---|
| Workflows | ci.yml, release.yml (draft), cross-platform-certification.yml (new, UNEXECUTED) | Any GitHub execution |
| Runner matrix | Designed windows/ubuntu/macos-latest | No run evidence |
| Scripts | package-sdk.ps1 (verified), package-sdk.sh (new, not yet executed — no local bash), verify-artifact.ps1 (verified) | POSIX packaging proof |
| Local tooling | cargo-audit + cargo-deny installed (PASS) | actionlint not present |
| External secrets | None available in this session | Signing/KMS/GitHub access |
| Credentials needed | Owner: root ceremony + protected GitHub environment | — |
