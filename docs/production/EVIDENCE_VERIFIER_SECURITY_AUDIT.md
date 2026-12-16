# Evidence Verifier Security Audit

Date: 2026-12-15 · Subject: `scripts/verify-evidence.ps1` (+ certify ps1/sh as the report producers)

## Threat model (summary)
An attacker can modify a bundle/report outside the repo (mirror, download, storage).
The verifier must reject: a report from another commit, a fake report (stage FAIL hidden),
quick mode claimed as full, sums pointing outside the bundle, symlinks, duplicate JSON keys,
and an overall PASS inconsistent with the stages.

## Trust boundary
The RC_SHA256SUMS checksum protects integrity against modification without
updating the checksum; it is **not** authenticity — an attacker who controls
the bundle can recompute the sums consistently. Authenticity comes only
from the signature chain (trust.rs) on the official installation path, not from
the evidence verifier. ExpectedCommit must be supplied by a trusted caller
(the verifier must not take it from the bundle).

## Attack matrix (test results from this session)

| # | Attack | Result |
|---|---|---|
| A | Fresh valid bundle (new report + synchronized identity + sums) | PASS (exit 0) |
| B | Stage FAIL hidden (overall stays PASS, sums regenerated) | **FAIL** — stage/overall consistency |
| C | Duplicate top-level key `run_id` (sums regenerated) | **FAIL** — duplicate text detection |
| D | Sums entry traversal `../outside` with a correct hash | **FAIL** — path guard |
| E | Quick mode submitted as full (`-RequireFull`) | **FAIL** |
| F | Source commit mismatch vs `-ExpectedCommit` | FAIL (previous session) |
| G | Source identity report ≠ RC_IDENTITY | FAIL (previous session) |
| H | Tampering with one file without updating the sums | FAIL (previous session) |
| I | Missing evidence file | FAIL |
| J | Symlink/reparse entry | FAIL if it can be created (check Attributes ReparsePoint); creating a symlink on this Windows host is untested (privilege) — local NOT TESTED, code inspected |
| K | Old bundle vs new commit | FAIL (binding) |

## Stage policy (new)
- Report with no stages / duplicate stage → FAIL.
- `overall_status=PASS` with a non-PASS stage → FAIL.
- `-RequireFull`: exactly 9 stages with these exact names are required
  (environment, fmt-check, clippy, test, build-release, cargo-audit, cargo-deny,
  reproducible-build, sdk-package-and-installer-smoke), all PASS, quick_mode=false.
- `source_commit` must be in 40-hex format; platform/architecture must be populated;
  overall_status ∈ {PASS,FAIL,BLOCKED}.

## Advanced adversarial-session hardening

| Attack | Result after hardening |
|---|---|
| Duplicate key nested inside a stage object (duplicate `"status"`, last-wins PASS) | **FAIL** — raw `"name":`/`"status":` counts vs. the number of parsed stages |
| Escaped key (`"run\u005fid"`) in the header | **FAIL** — backslash-u escape in the header rejected as ambiguous |
| Top-level key with different capitalisation (`"RUN_ID"`) | **FAIL** — case-insensitive duplicate detection |
| Junction traversal (`linkdir/evil.txt`, correct hash) | **FAIL** — per-component path reparse check |
| Uppercase commit vs. expected lowercase | PASS — explicit lowercase normalisation (format still 40-hex) |
| BLOCKED/FAIL stage hidden behind an overall PASS | FAIL (consistency) |
| Unknown stage under `-RequireFull` | FAIL |
| Empty sums entry | FAIL |
| Duplicate after FormC+lowercase normalisation | FAIL (duplicate) |

Note: the initial B/C fixtures failed to build because of test-construction errors
(PS format spacing, `-replace` syntax); after fixing them, both proved to be
**rejected by the verifier** — not falsely passed.

## Advanced adversarial-session findings

1. **BLOCKED exit-code bug (FIXED):** certify.ps1/sh returned exit 0
   for overall BLOCKED. Now only PASS yields 0
   (FAIL and BLOCKED both exit 1) — proven: briefly hiding cargo-audit
   → BLOCKED stage, BLOCKED overall, exit 1; normal → PASS exit 0.
2. **`-RequireCleanTree` parameter undeclared (FIXED):**
   a reference to an undefined variable meant the clean-tree check
   never actually ran (exit 1 from a parameter error that happened
   to fail the same way). Now declared + binding of
   `-ExpectedCommit`/`-ExpectedRunId`/`-ExpectedRepository` + case-insensitive SHA
   format normalisation, and the branch must be populated.
3. **Stage-order divergence (FIXED):** certify.sh ran
   reproducible-build BEFORE cargo-audit/deny; certify.ps1 after it.
   The parity test now checks the ORDER and caught it; the sh order has been aligned.
4. **Nested duplicate keys & escaped keys (FIXED):** see the hardening table.

## GitHub identity binding (advanced hardening session)

The report now contains `github_run_id/attempt/workflow/repository/ref/sha`,
`runner_os/arch`, `identity_source` (from the real GitHub Actions environment;
local = `LOCAL` with the GitHub fields null). The verifier accepts
`-ExpectedRunId/-ExpectedRepository/-ExpectedWorkflow/-ExpectedRef/
-ExpectedRunAttempt/-ExpectedBranch` (all from a trusted caller, not the bundle):
any mismatch → FAIL. `github_sha`, when present, must equal
`source_commit` (lowercase-normalised). Fixture-proven: a valid binding
PASSes; a wrong workflow/attempt FAILs; an unknown stage and a missing required stage
FAIL under `-RequireFull`. This metadata binds consistency, not
authenticity — cryptographic verification remains the job of cosign/the signature chain.

## Known limitations
1. Self-consistent sums can be forged by an attacker who controls the bundle —
   the real mitigation is the signature chain (trust.rs), not this verifier.
2. The symlink check depends on Windows reparse attributes / POSIX file-type in CI.
3. Duplicate-key detection: top-level (case-insensitive) + counts of
   `"name":`/`"status":` per stage (nested stage objects). Duplicate keys
   in other, unregistered objects are not checked.
   Backslash-u escapes in the header are rejected; escapes in string values (e.g. log_excerpt)
   are accepted (fixture-proven) — an explicit policy, not a general JSON parser.
4. The verifier does not judge the truth of a stage itself (a stage could falsely PASS
   from an attacker-created report) — only internal consistency + binding.

## Final pre-commit session (2026-12-15)

New fixtures: nested duplicate `"status"` → FAIL; escaped header key → FAIL;
case-variant duplicate → FAIL; unicode escape in a value → PASS (no false
positive); junction traversal → FAIL; uppercase commit normalised → PASS.
Historical flaky test: 3 consecutive full runs, 76/76 PASS in this session (not
reproduced); ROOT_CAUSE_UNCONFIRMED — candidate: process-time contention
(concurrency stress / lock timeout / local server) under parallel load,
no speculative fix applied.
