# Update & Recovery Policy

- Update: `quand update --from <dir>` / `--url <base>` / `QUAND_RELEASE_BASE`;
  transactional + sequence anti-rollback (signed floor + persisted state).
- Downgrade: rejected on the official path if below the sequence floor; the local
  unsigned path remains available and explicitly labeled (not a silent bypass).
- Recovery: orphaned staging is cleaned up by the next lock holder; corrupt state
  → safe failure (official installation rejected, doctor honestly FAILs); the previous active
  version is never changed by a failed transaction.
- Uninstall: only `versions/<v>` inside the installation root.
