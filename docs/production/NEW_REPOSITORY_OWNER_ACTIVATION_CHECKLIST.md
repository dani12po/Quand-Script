# New Repository — Owner Activation Checklist

Tick each item in order. Nothing here has been done by the agent; items marked
[agent-ready] have scripts/docs prepared and waiting.

## 1. Account & repository

- [ ] Resolve GitHub billing restriction (if still active). Verify: a test
      workflow dispatch actually starts jobs on all three OS runners.
- [ ] Create the new official repository (empty; no README/LICENSE auto-files
      to avoid merge noise, or delete them before first push).
- [ ] Decide the old repository's fate (archive privately/publicly) — do not
      announce the new one until §6 passes.

## 2. Transfer source

- [ ] Transfer exactly the file sets in `NEW_REPOSITORY_MIGRATION_GUIDE.md` §1
      (tracked tree + approved hardening commits). Exclude §2 list
      (`target/`, `dist/`, caches, zips, logs, owner-only untracked docs
      unless you explicitly include them).
- [ ] Verify in the new repo: `git status --ignored` shows only expected
      ignored artifacts; `cargo test --workspace` passes from a clean clone.

## 3. Repository settings

- [ ] Branch protection on `main`: PR required, required status checks
      (CI + certification legs), no force-push, administrator included.
- [ ] Workflow permissions: default `contents: read`; release job already
      declares `id-token`/`attestations` write in YAML.
- [ ] Variables: leave `QUAND_SIGNING_CONFIGURED` unset until §5 is done
      (tag releases fail closed by design). No secrets needed today.
- [ ] Environments (optional): create `release` environment with required
      reviewers for the signing step when a signing service is adopted.

## 4. First CI execution

- [ ] Push approved commits to new `main`; certification workflow auto-runs.
- [ ] Confirm Windows leg is green on `pwsh` (first PS7 execution) and Linux/macOS
      legs execute `certify.sh` for the first time (macOS exercises the
      lockdir fallback). Archive `cert-*` artifacts + verify each report's
      `source_commit`/`github_run_id` binding lines in the job logs.
- [ ] If any leg fails, treat the workflow's own error output as the bug
      report — do not relax asserts to force green.

## 5. Production trust (owner ceremony — see PRODUCTION_TRUST_OWNER_CEREMONY.md)

- [ ] Offline ceremony with witness; generate root key; export public key only.
- [ ] Validate: `scripts/validate-public-key.ps1 -KeyId <id> -PublicKeyHex <64hex>`;
      compare fingerprint out-of-band with the ceremony record.
- [ ] Provision public key into `PRODUCTION_ROOT_KEYS` via reviewed PR;
      rehearse signed install against a loopback endpoint with a *delegated
      test* key first (tamper cases must be rejected).
- [ ] Issue delegated release key; drill rotation + revocation on staging.
- [ ] Set repo variable `QUAND_SIGNING_CONFIGURED=true`.

## 6. Official endpoint & first release

- [ ] Publish `trust-metadata.txt`, signed `release-manifest.txt`, and RC
      artifacts under the chosen `QUAND_RELEASE_BASE` endpoint.
- [ ] Tag `v0.2.0`; confirm `release.yml` produces zip + SHA256SUMS + SBOM +
      provenance per OS, and refuses to proceed if signing is unconfigured.
- [ ] Clean-machine verification per OS: install (signed path), doctor PASS,
      new/run/test/build, update to a newer test version, rollback, uninstall.
- [ ] Publish the GitHub Release from the new repo; link docs
      (getting-started/installation) from the repo README.

## 7. Hard rules throughout activation

- Private keys never enter git, chat, issues, logs, or CI artifacts.
- Unsigned artifacts are never announced as signed; checksums ≠ signatures.
- Level claims follow evidence: L3 after §4, L4 after §6 pipeline success,
  L5 after §5 verification, L6 only after §6 clean-machine proof + release live.
