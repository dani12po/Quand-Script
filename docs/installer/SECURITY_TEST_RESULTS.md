# Security Test Results (Production Closure session)

| Test | Result | Evidence |
|---|---|---|
| TOCTOU staging reverify | PASS | `install_from` verifies staging + dest |
| Lock fencing (reclaim detected, another holder's lock intact) | PASS | unit `lock_fencing_detects_reclaim` |
| Stale/corrupt lock reclaim | PASS | unit `stale_and_corrupt_locks_are_reclaimed` |
| Symlink package rejected | PASS (if a symlink can be created) | unit `stale_staging_cleanup_and_symlink_rejection` |
| ZIP traversal rejected | PASS | integration `sdk_install_from_zip_offline` |
| Valid ZIP installed | PASS | same integration |
| URL signed install (loopback) | PASS | integration `sdk_install_from_url_local_server` |
| Artifact tamper rejected (URL flow) | PASS | integration trust-verify tamper (Phase 02 trust) |
| Delegation window/rotation/revoked | PASS | unit trust Phase 02–03 |
| Empty production ring menolak test key | PASS | unit + `trust status` integration |
| Clean-env bootstrap install+run | PASS | integration `bootstrap_clean_env_installs_and_runs` |
| Template library generated+checked | PASS | integration `new_library_template_generates_lib_qd` |

Full suite: see `PRODUCTION_CLOSURE_REPORT.md` §F (final session numbers).
