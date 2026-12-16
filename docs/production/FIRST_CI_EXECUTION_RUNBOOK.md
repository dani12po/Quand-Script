# First CI Execution Runbook

For the **first** time the workflows run on the new official repository.
Nothing here has executed yet — this runbook defines how the first real
execution must be performed and judged. YAML-valid is not evidence.

## 1. Prerequisites — new repository [OWNER]

- New repository created (empty), default branch `main`, source transferred
  per `NEW_REPOSITORY_MIGRATION_GUIDE.md` and verified with
  `scripts/verify-migration-bundle.ps1` (exit 0, report archived).
- Post-freeze delta applied only as owner-approved (see
  `REPOSITORY_ACTIVATION_GATE.md` Gate B: `ci.yml` persist-credentials delta,
  intake verifier script, docs).
- Git identity present in checkout (normal `actions/checkout` of a committed
  `main` qualifies; detached HEAD at the pushed commit is expected and the
  harness reports `DETACHED`). A bare tarball without `.git` will fail
  Git-identity tests **by design** — do not weaken the checks.

## 2. Billing and runner prerequisites [OWNER]

- GitHub billing/account restriction resolved; a trivial dispatch must
  actually start jobs (queued-forever = still blocked, not a PASS).
- Runners: `windows-latest`, `ubuntu-latest`, `macos-latest` must all be
  available in the owner's plan. No self-hosted substitutes for run #1.

## 3. Branch and protection configuration [OWNER]

- Protect `main`: PR review, required checks (CI + certification legs),
  no force-push, include administrators.
- Workflow permissions as shipped: certify/CI `contents: read`;
  release job additionally `id-token: write`, `attestations: write`.
- `persist-credentials: false` on every checkout (do not revert).
- No `continue-on-error` anywhere (do not add to force green).

## 4. First workflow order

1. `CI` (push/PR, Ubuntu): fmt → clippy → test → example smokes.
2. `Cross-Platform Certification` (push to `main`): full matrix below.
3. `Release (draft)` — **last, and only on tag after Gate D**; until then it
   must refuse tag runs via the signing gate (`QUAND_SIGNING_CONFIGURED`).

## 5. Platform matrix (native execution required per OS)

| OS | Shell for harness | First-run unknowns it must resolve |
|---|---|---|
| Windows | `pwsh` (PowerShell 7) | PS7 behavior of `certify.ps1` (only PS 5.1 proven locally) |
| Linux (Ubuntu) | `bash` | `certify.sh` lock/quarantine/publish, `flock` path, exec bits from zip |
| macOS | `bash` (sh) | `certify.sh` mkdir-lock fallback (no `flock`), `shasum` path, Gatekeeper notes |

Cross-compilation or YAML checks never substitute for these native runs.

## 6. Versions to record

Rust (`rustc --version`, toolchain action = latest stable at run time),
PowerShell (`$PSVersionTable.PSVersion` on Windows leg),
bash (`bash --version` on Unix legs), runner image/`RUNNER_OS`/`RUNNER_ARCH`.
Record them in the evidence file (§13), not from memory.

## 7. Dependency installation and cache

- No dependency cache configured (cold builds expected; slower is fine).
- `cargo install cargo-audit 0.23.0` / `cargo-deny 0.22.3` run before certify
  in the certification workflow; offline runners would fail there — flag, don't skip.

## 8. Format, Clippy, tests

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` on every OS.
- Integration tests requiring Git identity run on the real checkout (§1);
  expected environment-specific notes: detached HEAD on Windows leg is normal.

## 9. Certify and packaging

- Full certify per OS (9 stages incl. reproducible-build and SDK smoke).
- Package SDK per OS (`package-sdk.ps1` / `.sh`) + installer E2E smoke steps
  (doctor expectations are explicit in-workflow: trust root BLOCKED-only).

## 10. SBOM generation and validation

- `scripts/generate-sbom.py` per OS → `SBOM.cdx.json` (138 components expected
  at freeze; count may legitimately change only with lockfile changes).
- `--validate` structural step must pass; archive `SBOM.cdx.json` with the
  run artifacts. Official CycloneDX schema validation remains a separate
  future step (no validator in runners by default) — do not claim it.

## 11. Provenance and attestation

- Release workflow requests `actions/attest-build-provenance` over the packaged
  zip + `SHA256SUMS.txt` + `SBOM.cdx.json`.
- An attestation that was *requested* is not evidence; only a successfully
  attached, downloadable attestation counts. Artifact-built ≠ provenance-verified.

## 12. Collecting logs and artifacts

- Download `cert-<os>` artifacts from the certification run and
  `quand-<os>` from any release rehearsal; keep job logs (they contain the
  `run_id:` lines and identity-binding asserts).
- Evidence files must contain **no secrets**: runner tokens are masked by
  GitHub; never paste `GITHUB_TOKEN` values or env dumps into evidence docs.

## 13. Evidence record

Fill `FIRST_CI_EVIDENCE_TEMPLATE.json` **from the actual run** (run IDs,
SHAs, counts, artifact hashes from the downloaded files — recompute, don't copy
from logs alone). Statuses only from: PASS / FAIL / NOT_TESTED / BLOCKED /
NOT_APPLICABLE. An empty template is the honest starting state.

## 14. Per-platform PASS/FAIL criteria

- **PASS:** all steps green, certify overall PASS, identity binding asserted,
  artifacts present with matching checksums, SBOM validation green.
- **FAIL:** any step red, missing/mismatched artifact, validation failure.
- **BLOCKED:** runner/billing unavailable (job never starts) — not a product fail.
- **NOT_TESTED:** platform not executed for any reason.

## 15. STOP and escalation criteria

Stop and escalate to owner (do not improvise fixes in the release path) if:
jobs never start (billing), a leg fails in harness code paths
(lock/quarantine/publish/SBOM), identity binding mismatches, or artifacts are
missing. Fix-forward happens on a branch with the same gates re-run.

## 16. Safe reruns

- Re-run failed jobs from the GitHub UI (same commit) or push a fix commit;
  never edit evidence files to match a desired outcome.
- A rerun produces a new `github_run_id`; evidence must reference the run
  that actually produced the archived artifacts.
