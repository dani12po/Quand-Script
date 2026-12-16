# Installation Concurrency

Mechanism: **cross-process file lock** (`installer.lock` in the install root).

- Acquisition: `OpenOptions::create_new` (atomic cross-process on NTFS/POSIX)
  containing token `pid=<pid> ts=<unix>`. 30 s timeout → explicit error.
- Holding: `install_from`, `use_version`, `uninstall` hold the lock
  for the entire transaction (staging→rename→activation / change active / delete).
- Release: only if the file contents are still its own token (never deletes
  another process's lock).
- Crash recovery: a lock with a timestamp >300 s or corrupt contents is considered
  stale and reclaimed; a crash also leaves orphaned `.staging-*` entries
  cleaned by the next installation (staging named by PID).
- `doctor` reports lock status (`not held`/`held by pid`/`stale`).

Evidence: unit (blocking, release, stale, corrupt) + cross-process integration
(two concurrent `quand install` runs: both succeed serialized, both versions
present, user files intact). A real bug found by the unit test: the lock
timestamp must be looked up per-token, not per-line.

Limitation: stale detection is based on the system clock (an extreme backwards clock can
delay reclaim); locks across network hosts (NFS etc.) are not guaranteed.
