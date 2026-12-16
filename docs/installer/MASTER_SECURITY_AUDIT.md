# QUAND — Master Security Audit

| # | Area | Status | Notes / evidence |
|---|---|---|---|
| 1 | TOCTOU verify→use | PARTIAL (mitigated) | Staging contents revalidated before rename + lock fencing; the window between reverify & atomic rename is small; an attacker with continuous write access to the source during copy can still race outside that window — documented residual |
| 2 | Lock fencing | IMPLEMENTED+VERIFIED | `assert_held` before rename & before write_active; a token is never deleted belonging to someone else (unit) |
| 3 | Crash consistency | IMPLEMENTED | Orphaned staging cleaned by the next lock holder; failure = active unchanged (unit rollback) |
| 4 | Symlink/hardlink | PARTIAL | copy_tree rejects entries other than regular files/dirs (symlinks rejected, tested where creatable); hardlinks treated as regular files (same contents) |
| 5 | Signature/trust chain | IMPLEMENTED+VERIFIED (locally) | Ed25519 dalek; delegation window; revoked; freshness; layered sequence floor |
| 6 | Production authenticity | **BLOCKED** | No production root; checksums alone are not authenticity |
| 7 | Network download | PARTIAL | HTTPS-only (loopback HTTP test-only), manifest size limit + 512 MiB, global 120s ureq timeout; ureq default redirect policy |
| 8 | Archive extraction | PLANNED | The network artifact is now a single binary; ZIP extraction does not yet exist |
| 9 | CI supply chain | PARTIAL | Actions pinned to SHAs verified via the GitHub API; workflow never executed; no provenance attestation |
| 10 | Dependency audit | BLOCKED | `cargo audit`/`deny` not installed (exit 101) |
| 11 | Historical flaky test | PARTIAL | 1 integration failure on 1 full Phase 03 run; full rerun + 3× concurrent isolation green this session — root cause not yet isolated, documented in MASTER_TEST_RESULTS |
