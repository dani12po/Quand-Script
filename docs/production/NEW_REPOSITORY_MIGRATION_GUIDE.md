# New Repository Migration Guide

Purpose: move the audited Quand source tree to a fresh official repository
without carrying local build state, secrets, or stale endpoints. Owner creates
the repository; no agent has pushed anything anywhere.

## 1. Move (tracked source, 227 files at baseline `c5b0e8f` + approved changes)

- `crates/` (19 files: compiler, installer, trust), `tests/cli.rs`,
  `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.cargo/` — build definition.
- `scripts/` (8): `certify.ps1/.sh`, `package-sdk.ps1/.sh`, `verify-evidence.ps1`,
  `validate-public-key.ps1`, `verify-artifact.ps1`, `verify-attestation.ps1`,
  plus `generate-sbom.py` (new in working tree).
- `.github/workflows/` (3): `ci.yml`, `cross-platform-certification.yml`, `release.yml`.
- `examples/` (7 `.qd` samples), `bench/` (4), `docs/` (177 tracked + the
  approved new audit/getting-started/installation/troubleshooting docs),
  `README.md`, `LICENSE`, `SECURITY.md`, `.gitignore`.
- The accumulated hardening working-tree changes listed in
  `CONTROLLED_COMMIT_APPROVAL_MANIFEST.md` (6 files) — migrate only after the
  owner-approved commit(s) exist in the old repo history or are applied fresh.

## 2. Do NOT move

- `target/`, `dist/` (all RC zips, handoffs, bundles), `*.zip`, `*.exe/pdb/dll/so/dylib`,
  `.quand-cache/`, `.quand/`, `*.qbuild`, `coverage/`, logs (`*.log`), `archive/`,
  `prompts/`, `QUAND_UPGRADE_PACK_V2/`, progress files — all covered by `.gitignore`;
  verify with `git status --ignored` in the new repo after first clone.
- Untracked owner docs (`docs/production/*` pre-existing, `docs/release/OWNER_*`)
  unless the owner explicitly lists them for transfer.
- Any private key material (none exists in this tree; keep it that way).

## 3. Configuration to preserve / set in the new repo

- Branch protection on `main`: require PR review + status checks
  (`ci`, certification legs), no direct pushes, no force-push.
- Workflow permissions: certification `contents: read`; release job adds
  `id-token: write` + `attestations: write` (already declared in YAML).
- Repository **variables** (not secrets): `QUAND_SIGNING_CONFIGURED=true`
  only after the ceremony (Phase 8 of blocker-closure report); tag releases
  fail closed until then.
- Repository **secrets**: none required today. Signing-service credentials,
  if adopted later, go to a protected environment with required reviewers —
  never to workflow YAML or files.
- Endpoint configuration is runtime-only: `QUAND_RELEASE_BASE` (base URL for
  `trust-metadata.txt` + `release-manifest.txt` + artifacts). No old-repo URL
  is hardcoded in code/scripts/workflows (verified by grep; the only URL in
  Rust sources is a test fixture `example.invalid`). Historical mentions in
  audit reports/docs/audit are records, not configuration.

## 4. Endpoint separation (set these in the new home)

| Concern | Mechanism | Current value |
|---|---|---|
| Source repository | git remote (owner's new repo) | old: `github.com/dani12po/Quand-Script` (retire per owner) |
| Documentation | repo `docs/` (static hosting optional, later) | in-tree |
| Release downloads | `QUAND_RELEASE_BASE` base URL | unset → fail-closed |
| Trust metadata | `$QUAND_RELEASE_BASE/trust-metadata.txt` (root-signed) | not published |
| Update metadata | `$QUAND_RELEASE_BASE/release-manifest.txt` (signed) | not published |

## 5. First CI execution (owner)

1. Push approved commits to new `main` (certification workflow triggers on push).
2. Confirm all three OS legs start (not queued/blocked); expect the Windows leg
   to also be the first PowerShell 7 (`pwsh`) execution of `certify.ps1`.
3. Linux/macOS legs are the first real `certify.sh` executions (lock fallback on
   macOS included). Collect `cert-<os>` artifacts; verify each report binds
   `source_commit`/`github_run_id` to that run (workflow asserts this itself).
4. Archive the three reports + verification output as cross-platform evidence.

## 6. First release candidate verification

1. Tag `v0.2.0` only after §5 passes and signing is configured (§3 variable).
2. `release.yml` dispatches on tag: version-vs-Cargo.toml check, tests, per-OS
   SDK packaging, zip + SHA256SUMS, CycloneDX SBOM, provenance attestation.
3. Download each artifact fresh; `quand sdk verify`, checksum compare,
   install/run E2E on each OS before announcing.
4. Publish GitHub Release from the new repo only with signed artifacts once the
   trust chain (§Phase 8 ceremony) is live; until then mark artifacts unsigned.
