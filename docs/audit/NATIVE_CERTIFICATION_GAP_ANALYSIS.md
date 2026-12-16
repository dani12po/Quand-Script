# Native Certification Gap Analysis

Date: 2026-12-15 · HEAD `ecc9386`, 61 working-tree entries.

| Area | IMPLEMENTED/VERIFIED locally | Not yet / external BLOCKED |
|---|---|---|
| Installer+lock+fencing+ZIP+URL | VERIFIED locally (114 tests) | Native Linux/macOS E2E |
| Trust mechanism (dalek v3) | VERIFIED locally | Production root (owner) |
| cargo audit/deny | PASS (138 crates) | CI enforcement (workflow not running) |
| Release workflow | PARTIAL (pinned+attest step) | GitHub execution (needs push+owner approval) |
| Attestation verify script | PASS_DIGEST_ONLY proven | PASS_CRYPTOGRAPHICALLY_VERIFIED (needs cosign + a real run) |
| Public-key validation script | VERIFIED locally | The provisioning itself (owner) |
| Linux x86_64 | COMPILED (check) | Native E2E on a Linux runner |
| macOS | — | BLOCKED (no runner/target toolchain) |

Remaining local priority: none known — everything that can be proven
without external access has been implemented & tested. The blockers are
purely external/owner matters (see PRODUCTION_READINESS_REPORT).
