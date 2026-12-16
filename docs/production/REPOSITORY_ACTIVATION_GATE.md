# Repository Activation Gate

A gate is met only by **executed evidence**, never by documentation or
configuration alone. Current readiness: **Level 2 — Locally Verified**.
All gates below are currently **NOT MET** except where marked PARTIAL.

## GATE A — Owner repository

- [ ] New repository URL provided by owner (**WAITING_FOR_OWNER_REPOSITORY_URL**)
- [ ] Identity + visibility verified read-only (empty or owner-approved content)
- [ ] Billing/runner availability proven by a job actually starting

Status: **NOT MET** — no destination URL exists yet.

## GATE B — Source intake

- [x] Bundle frozen + manifest/SHA-256 verified (246 entries, 0 mismatches) — local
- [x] Intake verifier script proven (PASS/copy/tamper/junction/refusals)
- [ ] Post-freeze delta approved by owner (`ci.yml` persist-credentials +
      `scripts/verify-migration-bundle.ps1` + intake/runbook docs)
- [ ] No secret/private-key material in transferred tree (path scan clean)
- [ ] `git init` + first commit performed by owner instruction in new repo

Status: **PARTIAL** — bundle integrity proven locally; destination-side intake
and delta approval outstanding.

## GATE C — CI executed

- [ ] Windows native PASS (incl. PowerShell 7 runtime of `certify.ps1`)
- [ ] Linux native PASS (incl. Bash runtime of `certify.sh`, `flock` path)
- [ ] macOS native PASS (incl. mkdir-lock fallback, `shasum` path)
- [ ] All tests + packaging green on each OS; SBOM generated + validated;
      provenance attached **and** verified per release policy

Status: **NOT MET** — workflows configured and YAML-valid; never executed.

## GATE D — Production trust

- [ ] Owner ceremony completed (offline root generation, custody recorded)
- [ ] Public root provisioned via reviewed change; fingerprint verified
      out-of-band against ceremony record
- [ ] Delegated signing rehearsed incl. rotation/revocation drills
- [ ] Anti-rollback/freshness behavior proven against staging endpoint

Status: **NOT MET** — root intentionally empty; doctor BLOCKED by design.

## GATE E — Official distribution

- [ ] Official endpoint published (trust metadata + signed manifest + artifacts)
- [ ] First signed release produced by the gated release workflow
- [ ] Clean-machine install/update/rollback/uninstall verified per claimed OS
- [ ] `QUAND_SIGNING_CONFIGURED=true` set only after Gate D evidence exists

Status: **NOT MET** — no endpoint, no signed artifact, RC v9 unsigned/internal.

## Level mapping

| Level | Requires | Current |
|---|---|---|
| 2 Locally Verified | local gates + E2E (Windows) | **met** |
| 3 Cross-Platform Verified | Gate C (all OS native PASS) | not met |
| 4 Release Pipeline Verified | executed release workflow + SBOM/provenance evidence | not met |
| 5 Production Trust Verified | Gate D complete | not met |
| 6 Production Distribution Ready | Gate E complete + owner approval | not met |

Rule: documentation, YAML validity, or a green *local* run never satisfies a
gate. Each checkbox needs a linkable run ID, artifact hash, or log reference
in `FIRST_CI_EVIDENCE_TEMPLATE.json` (filled from real runs only).
