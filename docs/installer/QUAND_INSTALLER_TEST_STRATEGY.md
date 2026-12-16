# Quand Installer Test Strategy

## Implemented & green

Unit (`installer.rs`): install/list/use/uninstall flow, tamper→rollback,
traversal rejected, doctor missing→ok, BOM checksums.
Integration (`tests/cli.rs sdk_offline_install_list_use_doctor_uninstall`):
bare install honestly fails, two versions coexist, use switches, doctor PASS
with PATH set, uninstall isolated, traversal fails.
Manual clean-install E2E (this session): PS1 package → TEMP bootstrap →
install/list/doctor/run/uninstall — PASS (found BOM bug, fixed).

## Planned / not yet

- Invalid signature/manifest substitution/downgrade: BLOCKED (no signing yet).
- Malicious zip/tar archives (archive traversal, zip-bomb): no archive path yet.
- Download interruption & installer concurrency: no network/lock path yet.
- Linux/macOS matrix: PLANNED (draft workflow, never run on GitHub).
