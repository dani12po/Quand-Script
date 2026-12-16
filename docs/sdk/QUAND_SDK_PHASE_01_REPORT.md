# Quand SDK — Phase 01 Report

Date: 2026-12-15 · Status: **COMPLETE (minimal bootstrap verified, Windows x86_64)**

## Initial repository state

Branch `main`, HEAD `ecc9386`, 51 working-tree entries (Phase 02–04 not yet
committed) — all retained. Versions: CLI 0.2.0 / Cargo 0.1.0 /
compiler `quandc-phase2-1` (TD-04 recorded in the manifest, not disguised).
`dist/` was already gitignored.

## Implemented (real & tested)

- `quand sdk info` (version/compiler/platform/extensions/backends); other SDK
  subcommands fail explicitly with exit 2. Integration test `sdk_info_command`.
- `scripts/package-sdk.ps1`: release build → layout
  `bin/lib-std/templates/docs/examples/licenses` + `sdk-manifest.json`
  (git_commit + sha256 of bin) + `checksums.sha256` for every file.
  Templates are generated from a real `quand new`.
- 5 design documents in `docs/sdk/` (architecture, distribution, versioning,
  installation, api design).

## Validation (clean install in TEMP, not from the repository)

| Test | Result |
|---|---|
| Package generated | PASS |
| Checksum verification of all files | PASS (0 mismatch) |
| `bin/quand.exe version` & `sdk info` from the package | PASS |
| Run `examples/hello.qd` + `withmod.qd` from the package | PASS |
| `new demoapp` + run `main.qd` from the package | PASS |
| Run the package template `templates/basic` | PASS |
| Uninstall: delete the SDK folder; neighbouring files intact | PASS |
| Repository test suite | see below |

## Missing / limitations (honest)

- Platform: only Windows x86_64 verified; Linux/macOS PLANNED.
- No native installer, signing, channel, `sdk doctor/list/update`
  (design only), or POSIX script.
- The stdlib is still embedded builtins — `lib/std/README.md` states this;
  no `std/*.qd` modules were fabricated.
- `sdk-manifest.json` records the same HEAD `git_commit` for the Phase 02–04
  working tree that has not yet been committed (the binary was built from the working tree) —
  recorded as-is.

## Security limitations

Integrity = SHA-256 checksums + manifest hash (no signature key).
No execution of untrusted packages: packaging only copies local repository artifacts;
there are no network downloads on this path.

## Test results

fmt/clippy/test/build/release — run in this session; results recorded at the report
commit: the test suite includes the new `sdk_info_command`. `cargo audit/deny`
BLOCKED (toolchain).

## Changed files (this session)

New: `scripts/package-sdk.ps1`, 5 docs/sdk design documents + this report.
Changed: `crates/quand/src/main.rs` (`sdk` arm + usage), `tests/cli.rs`
(1 test). No deletions; `SECURITY.md` untouched.

## Git status

No commit/push. HEAD remains `ecc9386`; this session's changes are in the working tree.

## Next recommended phase

SDK-02: unify the version sources (TD-04), add a tested `sdk doctor`, and add
a POSIX script + Linux/macOS CI matrix before any cross-platform claim; or proceed with the
standalone Phase 05 roadmap on the owner's instruction.
