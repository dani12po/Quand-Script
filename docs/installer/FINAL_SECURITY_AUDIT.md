# Final Security Audit

| Risk | Implemented mitigation | Residual |
|---|---|---|
| TOCTOU verify→use | Staging + dest revalidation; atomic rename | A continuous local attacker can race before staging revalidation (detected at staging) |
| Lock takeover on activation | Fencing `assert_held` before rename & write_active | A backwards clock delays stale reclaim |
| ZIP traversal/symlink/dup | Strictly rejected (limits) | — |
| Tampered artifact/manifest | Ed25519 + SHA-256 chain | Without a production root = authenticity BLOCKED |
| Downgrade/replay | Signed floor + persisted state + metadata version | Local state can be deleted by the machine owner (accepted, documented) |
| Malicious mirror/CDN | Signature chain (if root provisioned) | Now: manual URLs still need a trusted key in the ring |
| Dependency vuln | cargo audit PASS (dalek v3), cargo deny PASS | New tooling installed locally; CI has not run it |
| Compromised CI | Least-privilege + SHA pins + attestation step | Workflow has never been executed |
