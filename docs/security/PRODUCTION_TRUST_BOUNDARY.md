# Production Trust Boundary

Boundary enforced by the code:
- Production roots come only from the embedded `PRODUCTION_ROOT_KEYS` (currently empty, locked by a unit test).
- The developer trust file is a separate path with a clear label; `doctor` never
  reports a developer file as production trust.
- Test keys live only in test code (deterministic seed in `#[cfg(test)]`);
  no CLI path accepts a test key as a production root.
- Fail-safe guard: empty ring → official installation rejected as unknown-key;
  expired/revoked/downgrade metadata rejected; corrupt state → rejected.
- Production signing: BLOCKED (no service/KMS configured);
  no dummy signer pretends to be production.

Activation occurs only through the owner ceremony (`PRODUCTION_TRUST_CEREMONY.md` in docs/security).
