# New Repository Handoff Guide

This package is the complete, hash-manifested source to transfer into the
owner's new official repository. It was built from the working tree at baseline
`c5b0e8f8e1340c50ba5078faa651e10ba7f6265d` plus the approved hardening changes.
The old repository history (`.git`) is intentionally **not** included.

## Contents of the bundle

- All tracked source/configuration/docs as of the freeze (227 baseline files,
  worktree versions including hardening edits).
- Approved untracked additions: `scripts/generate-sbom.py`, developer docs
  (`docs/getting-started/`, `docs/installation/`, `docs/troubleshooting/`), and
  the `docs/production/` audit/handoff series listed in the manifest.
- `docs/production/NEW_REPOSITORY_SOURCE_MANIFEST.json` — every bundled file
  with relative path, size, SHA-256, and classification (A required source /
  B required configuration / C required documentation / D release-supporting
  documentation). Verify with `NEW_REPOSITORY_SOURCE_SHA256SUMS`.
- This guide.

## Explicitly excluded (do not transfer)

- `.git/`, `target/`, `dist/` (all RC artifacts incl. unsigned v9 and v6),
  caches, `*.zip/*.exe/*.pdb/*.log/*.tmp`, `.quand/` caches.
- Owner-only untracked docs (14 pre-existing `docs/production/*` files beyond
  the audit series, and the 3 `docs/release/OWNER_*` files) — owner decides
  separately whether any join the new repo.
- `docs/production/FINAL_SOURCE_FREEZE_REPORT.md` lives in the old repository
  as the freeze record; it is not duplicated here to keep the manifest exact.
- Any private key material (none exists in this tree).

## Verify before transferring

```text
cd <bundle-root>
python3 -c "import hashlib,json,pathlib; m=json.load(open('docs/production/NEW_REPOSITORY_SOURCE_MANIFEST.json')); bad=[e['path'] for e in m['files'] if hashlib.sha256(pathlib.Path(e['path']).read_bytes()).hexdigest()!=e['sha256']]; print('mismatches:', bad)"
```

Expected output: `mismatches: []`.

## Bootstrap in the new repository

1. `git init` (owner), copy bundle contents (without `.git`), first commit
   only after owner approval of scope.
2. `cargo metadata --locked --format-version 1` — must succeed with no `.git`.
3. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `cargo build --workspace --release`,
   `cargo audit`, `cargo deny check`.
4. `python3 scripts/generate-sbom.py SBOM.cdx.json` then
   `python3 scripts/generate-sbom.py --validate SBOM.cdx.json`.
5. `quand doctor` will report `[BLOCKED] trust root` — expected until the
   production ceremony (see `PRODUCTION_TRUST_OWNER_CEREMONY.md`).
6. SDK packaging: `scripts/package-sdk.ps1` (Windows) /
   `scripts/package-sdk.sh` (POSIX, unproven until native run).

## Configuration (set in new repo, never in code)

- `QUAND_RELEASE_BASE` — official endpoint base URL (unset = fail-closed).
- Repo variable `QUAND_SIGNING_CONFIGURED=true` only after ceremony.
- Branch protection + workflow permissions per
  `NEW_REPOSITORY_MIGRATION_GUIDE.md` and `NEW_REPOSITORY_OWNER_ACTIVATION_CHECKLIST.md`.
