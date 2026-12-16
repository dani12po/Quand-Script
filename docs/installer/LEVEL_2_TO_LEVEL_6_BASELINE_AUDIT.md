# Level 2 → Level 6 Baseline Audit

Date: 2026-12-15 · HEAD `ecc9386`, 60 working-tree entries (retained).

| Area | Actual status | Evidence |
|---|---|---|
| Transactional installer + fencing + TOCTOU reverify | VERIFIED locally | unit+integration+Windows E2E |
| Trust chain (Ed25519, delegation, anti-rollback) | VERIFIED locally (test key) | trust unit + delegated-install integration |
| Network install signed URL | VERIFIED locally (loopback) | local HTTP server integration |
| ZIP offline install | VERIFIED locally | traversal+valid integration |
| cargo audit / deny | **PASS** (this session, tooling installed) | audit 0 vulns after dalek v3; deny all ok |
| Linux native E2E | **BLOCKED** | No Docker/WSL distro/runner on this machine; compile-check only |
| macOS native E2E | **BLOCKED** | No runner/target |
| GitHub workflow execution | **BLOCKED** | No `gh`/access; workflow draft with pinned SHAs |
| Production root provisioning | **BLOCKED** | Awaiting owner ceremony; ring intentionally empty |
| Official release channel | **BLOCKED** | No endpoint/key; bare `quand install` fails honestly |

Bug found in this session: the PS1 packager's relative `OutDir` corrupted checksums
(the installer rejected it — fail-safe worked); the packager was fixed + the RC regenerated.
