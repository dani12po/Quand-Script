# QUAND — Master Production Readiness

| Dimension | Status |
|---|---|
| Development-ready | READY (compiler+installer running, 100+ tests) |
| Locally verified | READY (local Windows: offline + URL-loopback + test-key trust chain) |
| Release-pipeline verified | NOT READY (workflow has never run on GitHub) |
| Production trust verified | NOT READY (no production root; owner ceremony not yet performed) |
| Production release ready | **NOT READY** |

Specific external blockers:
1. Owner root key ceremony (offline root + delegated release key) by the owner.
2. Provisioning `PRODUCTION_ROOT_KEYS` via a reviewed release.
3. Workflow execution & verification on GitHub (Linux/macOS + Windows runners).
4. Signing service/KMS or Sigstore for a separate signing job.
5. `cargo audit`/`deny` green (tooling not yet installed on this machine).
6. Apple notarization if macOS distribution is claimed.

None of the above statuses is raised without real execution evidence.
