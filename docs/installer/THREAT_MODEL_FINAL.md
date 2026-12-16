# Threat Model Final

| Actor | Main threat | Current mitigation | Residual |
|---|---|---|---|
| Malicious mirror/CDN | Artifact+checksum replaced | Signature chain (if a root exists) | Without a production root: authenticity BLOCKED |
| Malicious archive | Traversal/symlink/bomb | Hard ZIP limits + private staging | — |
| Concurrent process | Inconsistent activation | Lock+fencing | Local lock only (not cross-host) |
| Stale bootstrap | Old root | Revocation list in the next release keyring | Requires a release that distributes it |
| Local attacker (write access) | TOCTOU/file replacement | Staging+dest revalidation, lock | Attacker = machine owner, outside the model |
| CI compromise | Artifact replaced | SHA pins, read-only perms, attestation step | Workflow has never been executed |
| Signing key compromise | Fake signed release | Revocation + rotation (procedure) | Procedure has never been really exercised |
