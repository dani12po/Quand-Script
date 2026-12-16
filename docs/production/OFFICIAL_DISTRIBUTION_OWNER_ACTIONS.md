# Official Distribution — Owner Actions

Date: 2026-12-16 · Companion to `OFFICIAL_DISTRIBUTION_GAP_ANALYSIS.md` and
`OFFICIAL_DISTRIBUTION_READINESS_REPORT.md`. Readiness today: **Level 2**.

## A. Completable by coding agent without owner (done or queued)

- ✅ Release pipeline packaging (SDK zip + checksums + inventory + provenance step)
- ✅ Bare `update` honoring `QUAND_RELEASE_BASE`; completed `--help` surface
- ✅ Developer docs: getting-started, installation, troubleshooting
- ✅ Clean-room E2E executed (install → doctor → new → run/test/build → update-reject
  same-version → uninstall/reinstall recovery); benchmarks recorded
- ✅ RC v9 built unsigned for internal validation
- ⏭️ On request: CycloneDX SBOM step once a pinned tool version is approved;
  fsync/durability design (separate task, not speculative code)

## B. Needs owner account / environment

| Action | Why | Prerequisites | Steps | Risk if wrong | Verification |
|---|---|---|---|---|---|
| Resolve GitHub billing restriction | No CI evidence can exist while locked | Billing admin access | Fix payment/account status; confirm a trivial workflow can queue | Ships blind on Linux/macOS | A dispatch of `Cross-Platform Certification` actually starts jobs on all 3 OSes |
| Create the new official repository | Distribution must not depend on the old repo | Owner GitHub account/org | Create empty repo; point owner-side remotes; (agent then transfers source only on instruction) | Public confusion between repos | New repo clones; old repo untouched until owner decides its fate |
| Provide PS7 + Bash test environment (or rely on CI) | `pwsh`/`certify.sh` runtime unproven locally | Any Windows/Linux/macOS machine | Install PS7 and/or Git Bash; run checklists in readiness report §16 | False parity confidence | `pwsh --version`, `bash scripts/certify.sh --quick <dir>` exit 0 with fresh report |

## C. Needs owner approval (decisions)

| Action | Why | Steps | Verification |
|---|---|---|---|
| Approve accumulated commit scope (6 hardening files + docs, then this program's `main.rs`/`release.yml`/tests/docs) | Nothing may be published without explicit scope approval | Review `CONTROLLED_COMMIT_APPROVAL_MANIFEST.md`, amend groups as desired, authorize staging per-group | `git diff --cached` inspection per group before commit |
| Approve official platform list | Advertising unbuilt platforms misleads users | Confirm which of Win/Linux/macOS × x86_64/ARM64 are launch targets | List matches artifacts actually built+tested in CI |
| Approve release channel URL + versioning policy | `QUAND_RELEASE_BASE`/endpoint must be canonical before advertising one-command install | Choose endpoint (new repo releases or static host); decide tag/version policy | Bare `quand install` with env set completes a *signed* install (after §D) |

## D. Needs production credential / key ceremony (owner only, never via chat/repo)

| Action | Why | Prerequisites | Steps (summary — full procedure in `PRODUCTION_KEY_CEREMONY.md`) | Risk | Verification |
|---|---|---|---|---|---|
| Production root key ceremony | Root of trust for signed metadata | Offline/secure machine, witnesses per ceremony doc | Generate root key offline; publish only the public key into `PRODUCTION_ROOT_KEYS` via a reviewed change; store private key offline (HSM/printed backup per doc) | Compromise = trust collapse; loss = re-root event | `quand doctor` trust-root line transitions BLOCKED→PASS only with provisioned public key; test-key end-to-end signed install rehearsal passes first |
| Delegated release signing key + rotation/revocation drills | Day-to-day signing without root exposure | Root provisioned | Issue delegated key; sign a rehearsal manifest; drill expiry + revocation | Expired/revoked signing outage | Signed test package installs via `--url` path against a local/loopback endpoint; expired metadata rejected in staging |

**Never** send a private key through chat, issues, or commits. The agent can
prepare scripts, validation (`scripts/validate-public-key.ps1`,
`scripts/verify-attestation.ps1`), docs, and rehearsals with test keys only.

## E. Needs new official repository & endpoints

| Action | Why | Steps | Verification |
|---|---|---|---|
| Publish source to new repo (owner-controlled) | Clean official origin; old repo frozen by instruction | Owner creates repo → grants transfer go-ahead → agent copies audited tree (no `dist/`, no owner-only docs unless owner lists them) | Clone fresh; full gates pass from clean clone |
| Configure release/download + trust-metadata endpoints | One-command install needs a stable base URL | Host `trust-metadata.txt`, `release-manifest.txt`, artifacts per signed-manifest format (already implemented in `trust.rs`/`installer.rs`) | `QUAND_RELEASE_BASE=<endpoint> quand install` on a clean machine after §D |
| Docs site / README entry points | Developers need discoverable docs | Point new repo README at `docs/getting-started/` etc.; optional static site later | Links resolve in new repo; commands in docs still match binary |

## Explicitly NOT requested from owner

Private keys via chat · repository credentials · payment details beyond fixing
the billing lock · approval for anything already completed in §A.
