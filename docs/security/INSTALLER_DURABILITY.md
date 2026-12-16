# Installer Filesystem Durability

## Actual transaction order (install_from)

1. Copy to private staging; **every file is synced** (`sync_all`) after copying.
2. Revalidate the staging checksum; fencing check.
3. Atomic rename of staging → `versions/<v>` (single volume); **sync the parent directory**.
4. Revalidate the destination checksum.
5. Fencing check again → write `active.txt` via a tmp file + **sync file + rename + sync dir**.
6. Trust state: the same tmp+sync+rename+sync-dir pattern.

## Per-platform guarantees (honest)

- Windows: file sync = FlushFileBuffers (supported); directory sync **not
  supported** (documented no-op in code) — atomic rename within a volume is
  supported by NTFS; directory power-loss durability is not claimed.
- Linux/macOS (POSIX): file fsync + directory fsync attempted on a best-effort
  basis; not yet natively tested in this session (compile-check only for Linux).
- Cross-filesystem rename fails explicitly (rename error), not silently.

A simulated crash (process exit) ≠ power loss. No fsync can make a transaction
withstand power loss on every filesystem — this limitation is stated, not hidden.
