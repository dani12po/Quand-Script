# New Repository Intake Runbook

Companion: `NEW_REPOSITORY_SOURCE_MANIFEST.json` +
`NEW_REPOSITORY_SOURCE_SHA256SUMS` (bundle copies), `FINAL_SOURCE_FREEZE_REPORT.md`,
`NEW_REPOSITORY_OWNER_ACTIVATION_CHECKLIST.md`, verifier
`scripts/verify-migration-bundle.ps1`.
Destination status at writing: **WAITING_FOR_OWNER_REPOSITORY_URL**.

Legend: **[OWNER]** must be done by the repo owner · **[AGENT]** coding agent may
do it when instructed · **[CRED]** needs credentials/authorization ·
**[FORBIDDEN NOW]** must not be done in this phase.

## 1. Prerequisites [OWNER]

- GitHub account/org in good standing (billing resolved — workflow jobs must
  actually start; verify with a trivial dispatch before trusting any result).
- Local git + Rust stable toolchain + PowerShell 5.1 or 7 (Windows) for intake
  verification; bash/python3 available on CI runners.
- The frozen bundle at a known path (default `D:\quand-migration-bundle`) and
  its expected manifest SHA-256 (full value recorded in the freeze report;
  recompute — never trust a short hash from chat).

## 2. Copy the bundle [OWNER runs, or AGENT when instructed]

```powershell
.\scripts\verify-migration-bundle.ps1 -BundleDir <bundle> -CopyTo <new-repo-dir> -ReportPath .\intake-report.json
```

The script copies **per manifest entry only** into an empty destination
(refuses non-empty targets), never modifies the source bundle, never deletes.

## 3. Verify manifest + checksums [AGENT-runnable, fail-closed]

Same command as §2 (verify-only mode omits `-CopyTo`). Exit 0 = PASS;
exit 1 = FAIL with every failing path + reason printed (size/SHA mismatch,
missing, extra, forbidden `.git/target/dist`/binary/key/env artifacts);
exit 2 = usage/IO error (including non-empty destination refusal).
The script also cross-checks manifest baseline, checksum-list coverage,
duplicate/case-colliding paths, and unsafe (`..`/absolute) entries.
A JSON intake report with local timestamp is written only if `-ReportPath`
is given. **Do not hand-fix mismatches — a mismatch means the bundle or copy
is not the frozen artifact; stop and escalate.**

## 4. Initialize Git safely [OWNER]

```powershell
cd <new-repo-dir>
git init -b main
git status --short        # expect: every bundle file untracked, nothing else
```

Do NOT use `git add -A` (workspace rule for this project): stage by explicit
path groups (see `CONTROLLED_COMMIT_APPROVAL_MANIFEST.md` groups A/B/C adapted
to the new repo), inspect `git diff --cached` per group, commit per group.
[AGENT] may draft the exact commands; committing happens only on owner go-ahead.

## 5. Check branch and remote [OWNER]

```powershell
git branch --show-current   # main
git remote -v               # exactly one origin = the NEW repo URL
git ls-remote origin        # resolves; repo should be EMPTY before first push
```

If the destination already has commits/files you did not put there: **stop** —
ambiguity about destination identity is a hard stop, not a merge problem.

## 6. Branch protection & workflow permissions [OWNER]

- Protect `main`: PR required, required status checks (CI + certification legs),
  no force-push, include administrators.
- Workflow permissions stay least-privilege as shipped: certification/CI
  `contents: read`; release job additionally `id-token`/`attestations: write`.
- Checkout uses `persist-credentials: false` everywhere (keep it).
- No `continue-on-error` anywhere (keep it — failures must fail).

## 7. First CI run order [OWNER triggers / AGENT analyzes]

1. Push `main` → `ci.yml` (Ubuntu quick gate) and
   `cross-platform-certification.yml` (3-OS matrix) auto-run.
2. Windows leg is the first `pwsh` (PowerShell 7) execution of `certify.ps1`;
   Linux/macOS legs are the first real `certify.sh` executions (macOS exercises
   the mkdir lock fallback).
3. Git-identity prerequisite: integration tests that spawn `certify.ps1`
   require a real git checkout with a HEAD commit (fresh clones qualify;
   detached HEAD is supported and reports `DETACHED`). A source tarball
   without `.git` fails those tests **by design** (fail-closed identity) —
   do not weaken the harness; obtain a proper clone instead.
4. Collect `cert-<os>` artifacts; confirm each report binds
   `source_commit`/`github_run_id` to its own run (workflow asserts this).

## 8. Handling CI failures [AGENT diagnoses, OWNER decides fixes]

- Read the failing step's own log first; reproduce locally only with the same
  shell/OS semantics (note: local Windows here is PS 5.1, CI Windows is PS7).
- Never relax asserts, delete tests, or add `continue-on-error` to go green.
- Version/toolchain drift (rustc, pwsh, bash) is the most likely first-run
  failure class — fix forward with a minimal, reviewed change.

## 9. Secrets & variables actually required [CRED]

| Name | Kind | Needed when | Purpose |
|---|---|---|---|
| `QUAND_SIGNING_CONFIGURED` | repo variable (not secret) | first tag release | Gates release workflow: tag builds abort unless `true` (set only post-ceremony) |
| Signing-service credentials | environment secret (future) | after ceremony | Delegated signing only; never in repo/files |
| GitHub token | automatic `GITHUB_TOKEN` | every run | checkout/API only; not persisted (`persist-credentials: false`) |

No other secrets are required by any workflow as shipped.

## 10. Trust ceremony stages [OWNER only — agent never generates keys]

Per `PRODUCTION_TRUST_OWNER_CEREMONY.md`: offline generation → public-key
validation (`scripts/validate-public-key.ps1`) → reviewed provisioning of the
**public** key → delegated-key rehearsal on loopback → rotation/revocation
drills. Until completion: production root stays empty, doctor stays BLOCKED,
unsigned artifacts stay clearly labeled.

## 11. Official endpoint stages [OWNER]

Publish `trust-metadata.txt` + signed `release-manifest.txt` + artifacts under
the chosen base URL; clients pick it up via `QUAND_RELEASE_BASE` only.
No endpoint is claimed to exist before this step is actually done.

## 12. Gates before the first signed release

All must be green/documented: 3-OS certification artifacts from §7 ·
clean-clone full test suite · SBOM generated **and** validated in-workflow ·
checksums match · provenance attestation present · ceremony complete (§10) ·
endpoint live (§11) · clean-machine install/update/rollback/uninstall per OS.
If any gate is red, the release is not signed and not announced as official.

## 13. Rollback if migration fails [OWNER decides]

- Destination wrong/non-empty: abandon that destination; nothing was pushed
  from it by the agent. Old repository and frozen bundle remain untouched.
- Bundle verification FAIL at intake: stop; re-verify from the original
  bundle path; never regenerate or patch the bundle to make it pass.
- First CI red: keep `main` unreleased; fix forward on a branch; the signing
  gate (§9) prevents accidental unsigned "releases" meanwhile.
- **[FORBIDDEN NOW]** pushing, tagging, releasing, dispatching workflows,
  changing the old repo's remotes, or activating production trust before the
  owner explicitly moves this runbook from preparation to execution.
