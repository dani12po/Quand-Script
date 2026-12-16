# Final Installer Security Audit

| Area | Status | Evidence |
|---|---|---|
| TOCTOU verify→use | PARTIAL (mitigated) | Checksums verified on the source, **revalidated on staging**, and **revalidated again on the activated dest** before `active.txt`; residual window: an attacker with continuous write access to the source during copy can win before staging revalidation (detected there), atomic rename closes the post-revalidation window |
| Lock fencing | IMPLEMENTED+VERIFIED | `assert_held` before rename & before write_active; token mismatch = abort; never deletes another's lock (unit) |
| Crash consistency | IMPLEMENTED | Orphaned staging cleaned by the next lock holder; failure = previous active intact (unit rollback) |
| Symlink/hardlink | PARTIAL | Package symlinks rejected (unit, where the OS permits creation); hardlinks copied as regular files by `fs::copy` |
| ZIP extraction | IMPLEMENTED+VERIFIED | Entry/size/total limits, path traversal & duplicates & symlinks rejected (integration) |
| Signature chain | IMPLEMENTED (mechanism) | Ed25519 root→delegation→manifest→artifact; production root empty (BLOCKED provisioning) |
| Network | PARTIAL | HTTPS-only (loopback HTTP test-only), size limits, timeouts; ureq default redirect |
| Main residual | — | Authenticity without a production root; concurrency across >1 machine/NFS not guaranteed by a local file lock |
