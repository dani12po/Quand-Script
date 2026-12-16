# Production Activation Checklist

- [ ] Owner key ceremony performed (offline root + backup)
- [ ] Root PUBLIC key provisioned into `PRODUCTION_ROOT_KEYS` (reviewed PR)
- [ ] Release signing key delegated via signed trust metadata
- [ ] Signing service/KMS configured + separate protected signing job
- [ ] GitHub workflow green on all matrix runners (Windows/Linux/macOS)
- [ ] Attestation verified on real artifacts
- [ ] Linux native E2E passes · macOS native E2E passes (if claimed)
- [ ] `cargo audit` + `cargo deny` green in CI
- [ ] Release artifacts verified (`trust verify` + production install)
- [ ] Explicit owner approval for publication

None of these is fulfilled as of this report's date → activation is **BLOCKED**.
