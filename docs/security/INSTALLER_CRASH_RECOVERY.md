# Installer Crash Recovery

Actual state machine (`install_from`):
acquire lock → clean up orphaned staging → verify source → copy to staging →
reverify staging → fencing → rename to versions/<v> → reverify dest →
fencing → write_active → complete (lock drop).

Crash injection (test-only, dual env `QUAND_ALLOW_CRASH_INJECTION=1` +
`QUAND_INSTALLER_CRASH_POINT`): the `after-staging-verify`, `after-rename`,
and `before-activate` points call `process::exit(97)`.

Proven invariant (integration `crash_during_install_recovers_to_previous_active`):
a crash after the rename and before activation → active does NOT change; a leftover
lock becomes stale-reclaimable (threshold lowered in this session 300s→60s; fencing
protects against the previous owner); uninstalling a partial dest + a clean reinstall
succeeds; no staging is left behind.

## Canonical hook inventory (reconciliation)

8 hooks, 4 transaction boundaries (the former "5/6 points" wording is now replaced by this table):
- Lock: `after-lock-acquire`
- Copy/staging: `during-copy`, `after-staging-verify`
- Artifact commit: `after-rename`
- Activation: `before-activate`, `active-tmp-written`, `after-active-rename`, `after-active-write`

All hooks are integration-tested except `after-active-write`, which is tested as
part of the sequence (exit 97 after commit). Hooks are active only in
`debug_assertions` builds (release = no-op; a separate regression test proves this).

Honest limitation: this simulates process death, not power loss;
current durability: files are synced after copying and before the rename, directories
are synced on a best-effort basis (POSIX; Windows no-op documented) — details in
`INSTALLER_DURABILITY.md`. Cross-filesystem rename fails explicitly.

Active-pointer boundary (this session): write_active = write tmp → sync tmp →
rename (commit point) → sync dir. The `active-tmp-written` hook (before the rename:
the old pointer remains intact) and `after-active-rename` (after the rename: the new
pointer is already valid and active) prove that recovery recognises the commit at the rename —
it is not rolled back blindly. The trust-state sequence is the same (tmp→sync→rename→dir-sync);
a crash in between leaves the previous valid state (read fail-closed if corrupt).

Freeze session: a real process kill (`child.kill()` after the lock is observed,
large package of 300 files) — the previous active version remains intact, a clean reinstall succeeds
(`process_kill_during_install_recovers`). This is evidence of process termination,
not power loss.

Fault-injection session: the `during-copy` point (between files while copying to staging)
is proven — crash → previous active version intact, no partial dest, orphaned staging
cleaned up by the next installation, clean reinstall succeeds
(`crash_during_copy_recovers`). Concurrency stress was expanded to 5 rounds
(`concurrent_install_stress_repeated`), all PASS.

Forensic session update: the `after-staging-verify` and `before-activate` points
are now also tested (previous active version intact, clean recovery); the stale-lock threshold
was lowered 300s→60s with fencing as the primary enforcer.

Native Certification session: additional hooks `after-lock-acquire`
(no staging/dest; previous active version intact; a stale lock can be reclaimed)
and `after-active-write` (activation already atomic and valid; the new version
correctly becomes active) — both integration-tested
(`crash_at_lock_and_active_write_points`). Concurrent stress was repeated for 3 rounds
(`concurrent_install_stress_repeated`) with no inconsistency.
