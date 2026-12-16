# Temporary Artifact Isolation Audit

Date: 2026-12-16 · Baseline: `c5b0e8f8e1340c50ba5078faa651e10ba7f6265d`
Decision: **TEMP_ISOLATION_PARTIAL** + **READY_FOR_OWNER_REVIEW**
(PowerShell isolation complete and proven; `certify.sh` mirrored, runtime **NOT TESTED**.)
Readiness unchanged: **Level 2 — Locally Verified**. No commit/push performed.

## Temporary artifact inventory

| Artifact | Producer | Owner | Lifetime | Cleanup policy | Concurrency risk |
|---|---|---|---|---|---|
| Smoke SDK package dir | `certify.ps1` smoke stage | This run's workspace (`$runWorkspace\pkg`) | Stage duration | Exact-path remove inside marker-verified workspace cleanup | ~~Fixed TEMP path collided across runs~~ **Fixed** |
| Smoke `QUAND_HOME` | `certify.ps1` smoke stage | This run's workspace (`$runWorkspace\home`) | Stage duration | Same as above | ~~Fixed TEMP path~~ **Fixed** |
| SDK template stage dir | `package-sdk.ps1` (`quand new` generation) |GUID-unique TEMP dir per invocation | Template copy only | Exact-path remove after copy | ~~Fixed `quand-sdk-template-stage`~~ **Fixed** |
| SDK package `OutDir` | `package-sdk.ps1` (caller-provided) | Caller | Persistent output | Pre-existing semantics: deleted/recreated if present (documented caller-owned output) | Callers must pass unique paths; certify now does (workspace) |
| Certification report temps | `certify.ps1` / `certify.sh` publish | Run-unique `.tmp-<run_id>` in OutDir | Until rename | Renamed; leftovers ignored by consumers | None (prior task) |
| Report lock | `certify.ps1` / `certify.sh` | Per-OutDir OS lock (handle/`flock`) | Run duration | OS release; inert file remains | Fail-fast exclusion (prior task) |
| Stages scratch file | `certify.sh` | `mktemp` file | Run duration | EXIT trap | None (already unique) |
| Smoke pkg/home (sh) | `certify.sh` smoke | Run workspace subdirs via `mktemp -d` | Stage duration | Exact subpath remove + trap workspace cleanup | None by design (**NOT TESTED** runtime) |
| Template stage (sh) | `package-sdk.sh` | `mktemp -d` | Invocation | Existing cleanup | None (already unique) |
| Rust test temp dirs | `tests/cli.rs` (many) | `temp_dir()/quand-<test>-<pid>` | Test duration | `remove_dir_all` at test end (exact bases) | Distinct name per test; pid separates processes. No change made |
| Cargo `target/` + build cache | All cargo stages | Shared repo target dir | Persistent | Cargo's own locking | **Known limitation:** concurrent full-mode runs in one repo serialize on cargo's file lock; reproducible-build also touches `crates/quand/src/main.rs` mtime (shared source mutation, inherent) |
| Smoke stage temp roots in old code | `certify.ps1` (`quand-certify-pkg/home`) | — | — | — | Removed (see workspace design) |

## Root cause of fixed-TEMP collision

`certify.ps1` smoke stage used hard-coded `%TEMP%\quand-certify-pkg` and
`%TEMP%\quand-certify-home`, deleting them recursively at stage start/end. Two
concurrent processes (e.g. two full certifications with different `OutDir`s) would
delete and recreate each other's package/home mid-flight. `package-sdk.ps1` had the
same class of bug with a fixed `quand-sdk-template-stage` directory, so fixing only
the certify smoke paths would still leave a collision inside every smoke run.

## Workspace design

**PowerShell (`certify.ps1`)** — after lock acquisition, before quarantine:

- Root: `$env:TEMP` (absolute via `GetFullPath`; missing → fail-closed exit 1).
- Leaf: `quand-certify-<run_id>` (GUID). `New-Item` **without** `-Force` creates
  atomically and fails if the path pre-exists (collision or planted symlink) →
  fail-closed exit 1. GUID unpredictability makes pre-planting impractical.
- Ownership marker: `workspace-owner.txt` containing the exact `run_id`.
- Smoke stage uses `$runWorkspace\pkg` and `$runWorkspace\home` only.
- Cleanup (after publish, both PASS and FAIL/BLOCKED paths): removes the exact
  `$runWorkspace` path **only if** the marker exists and equals this `run_id`;
  otherwise warns and leaves it untouched. No wildcards, no TEMP-wide scans,
  no deletion of foreign `quand-certify-*` directories.
- Kill/throw paths skip cleanup by design: the leftover workspace is inert
  garbage (never listed, adopted, or treated as active by later runs).

**POSIX sh (`certify.sh`)** — mirror: `WORKSPACE=$(mktemp -d "${TMPDIR:-/tmp}/quand-certify.XXXXXX")`
(atomic, random suffix; fail-closed on error), same marker file, exported
`WORKSPACE` for the smoke subshell, EXIT-trap cleanup guarded by marker equality.
Runtime **NOT TESTED** on this host (see §Bash).

**`package-sdk.ps1`** — template stage became
`quand-sdk-template-stage-<GUID>` with fail-closed `New-Item` (no `-Force`,
no pre-delete), exact-path cleanup after copy (unchanged).

Compatibility: Windows PS 5.1 + PS7 (only APIs already used elsewhere in the
harness); POSIX `mktemp -d` is available on GNU/BSD userlands. Smoke contracts
(install/run/verify/uninstall assertions) unchanged.

## Concurrency results & lock/publication regression

New Rust tests (real separate `powershell` processes), `cargo test --test cli certify`
**13 passed**, including:

- `certify_quick_workspace_cleaned_and_foreign_dir_preserved`: own workspace
  (`quand-certify-<printed run_id>`) absent after success; planted foreign
  `quand-certify-foreign-<pid>` directory with sentinel file intact.
- `certify_interruption_workspace_leftover_is_ignored_not_active`: full-mode
  process killed after quarantine → its workspace persists with marker; retry
  succeeds with a *different* fresh run_id; leftover untouched and unadopted.
- All prior adversarial tests still PASS unchanged: same-OutDir lock fail-fast,
  different-OutDir concurrent, success-vs-failure, failure-vs-failure,
  interruption-after-quarantine (lock OS-release + retry), partial-tmp, detached,
  invalid-Git.

**Manual concurrent-smoke evidence** (two full-mode `certify.ps1` processes in
parallel, different `OutDir`s and distinct `CARGO_TARGET_DIR`s): both reached and
**PASSed** `sdk-package-and-installer-smoke` and `reproducible-build` with no
artifact cross-talk (run_ids `d1c09930-…` / `327f6a33-…`). Job B overall PASS.
Job A's `test` stage failed (exit 101) under the doubled load — failure detail was
beyond the report's 4 000-char log excerpt and could not be isolated; a subsequent
sequential full-suite run also showed one transient failure whose test name was not
captured, then a `--no-fail-fast` rerun passed **55 + 87**. Root cause of those two
transients: **unconfirmed** (host drive C: has only ~1.9 GB free, a plausible
contributor for temp-heavy tests; not proven). No smoke-stage or workspace
collision was observed in any run.

## Bash runtime evidence

Searched this host: no `bash` on PATH, no Git Bash (`C:\Program Files\Git\bin\bash.exe`
absent), `wsl.exe` present but **zero distros installed** (`wsl sh` → "no installed
distributions"; nothing installed, per instructions). Therefore:

- `certify.sh`: **NOT TESTED** — static audit + source parity test only
  (markers incl. `workspace-owner.txt`, lock, quarantine, atomic publish).
- CI readiness step (when billing allows): on the Linux runner execute
  `bash -n scripts/certify.sh`, quick + full certify, same-OutDir concurrency
  (expect one lock winner), different-OutDir concurrency, and interruption/retry,
  then archive reports as evidence. Until then no Bash PASS is claimed anywhere.

## Durability limitations

- Report publish: same-directory rename (atomic on NTFS/POSIX within one fs);
  temp fully written and closed before rename; JSON parse-validated beforehand.
- **No fsync / directory fsync** is performed by either harness; power-loss
  durability is **NOT TESTED** and not claimed. A crash may lose the last rename
  or leave a zero-length temp — both fail closed for consumers (canonical absent
  or parse-rejected), but a torn *canonical* after power loss cannot be excluded.
- Workspace cleanup uses recursive delete of the exact marker-verified path only.

## Local quality gates (Windows host)

| Gate | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | PASS |
| `cargo test --workspace` (rerun `--no-fail-fast`) | 0 | 55 unit + 87 integration PASS (one earlier transient failure, name not captured — see Concurrency) |
| `cargo build --workspace --release` | 0 | PASS |
| `cargo audit` (0.23.0) | 0 | PASS |
| `cargo deny check` (0.22.3) | 0 | PASS |
| `cargo test --test cli certify` | 0 | 13 passed |
| PowerShell parser (`scripts/*.ps1`) | — | all parse OK |
| Bash syntax/runtime | — | **NOT TESTED** (no bash/sh/WSL distro on host) |
| `git diff --check` | 0 | PASS |

RC v6 SHA-256 unchanged:
`EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC`.

## Known issues / unresolved risks

1. `certify.sh` runtime (lock fallback, workspace trap cleanup, smoke env export)
   unproven until a native Linux/macOS run — main residual risk.
2. Concurrent *full-mode* runs in a single repo still share cargo `target/` and the
   `main.rs` mtime touch; smoke isolation proven, full-stage parallelism in one
   repo remains constrained by cargo's own locking (documented, out of scope).
3. Two transient test-stage failures under doubled parallel load (unconfirmed
   cause; sequential reruns pass). Drive C: pressure (~1.9 GB free) is a suspect.
4. Power-loss durability not proven (no fsync anywhere in the publish path).
5. Killed runs leave inert `quand-certify-<guid>` workspaces in TEMP (by design;
   never adopted). Host hygiene may clean them manually after verifying markers.

## External blockers (unchanged)

GitHub billing lock (no Actions evidence), no native Linux/macOS runners locally,
no bash/sh runtime, cosign unavailable, production trust roots intentionally empty.

## Recommendation

Owner review of the 5-file scope (`scripts/certify.ps1`, `scripts/certify.sh`,
`scripts/package-sdk.ps1`, `scripts/verify-evidence.ps1`, `tests/cli.rs`) accumulated
from the stale-report → adversarial → isolation tasks. On approval: commit locally;
first native Linux CI run should execute the sh checklist in §Bash before any
cross-platform parity claim. Readiness stays **Level 2 — Locally Verified**.
