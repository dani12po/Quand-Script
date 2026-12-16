# CI Evidence Acceptance Criteria

CI evidence is only accepted to raise the level when ALL of the following are met, per claimed platform:

1. A real run ID from GitHub (not a local simulation) on the same commit as the artifact.
2. The actual runner OS/architecture is recorded (not inferred from a label).
3. `certification-report.json`: schema_version 1, a fresh run_id, source_commit == tested commit,
   working_tree_clean == true, quick_mode == false for a full-certification claim.
4. All required stages PASS (fmt/clippy/test/build-release/audit/deny/package/smoke);
   BLOCKED on a required stage means NO PASS.
5. Artifacts: SDK package + manifest + checksums + certification JSON/MD uploaded with matching digests.
6. Reproducibility classification per platform from ≥3 independent builds (identical hash) — or declared NON_REPRODUCIBLE with diff evidence.
7. Attestation (when claimed): passing cosign/gh cryptographic verification against the artifact digest;
   a digest alone is never sufficient for a provenance claim.
8. No unresolved critical failure; the evidence verifier PASSes including -RequireCleanTree and -ExpectedCommit.
9. Stage integrity: a full report must contain the 9 required PASS stages
   (quick mode is rejected for a full claim; overall PASS with a non-PASS stage is rejected) —
   see `EVIDENCE_VERIFIER_SECURITY_AUDIT.md`.

A platform without the above native evidence remains BLOCKED_EXTERNAL_RUNNER.
Level 3 requires items 1–3 to be satisfied per claimed platform; Level 4 requires 4–8 on a real workflow.
