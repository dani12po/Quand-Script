# Production Recovery Policy

| Scenario | Current behavior |
|---|---|
| Interrupted installation (crash) | Orphaned staging is cleaned up by the next lock holder; the previous active version remains intact |
| Stale lock left behind | Stale (>300s) / corrupt locks are reclaimed; fencing prevents activation by a previous owner |
| Corrupt trust state | Safe failure: official installation is rejected, doctor honestly reports FAIL |
| Lost state | The floor falls back to the signed metadata/env (not permanently locked) |
| Corrupt/missing active version | `quand use <another healthy version>` or uninstall the damaged version; doctor shows this |
| Failed update | The previous active version remains (transactional); state only advances after success |
| Failed bootstrap | Offline `--from/--from-zip` remains the recovery path |
