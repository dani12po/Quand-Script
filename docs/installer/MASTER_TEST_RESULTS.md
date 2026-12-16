# QUAND — Master Test Results

Environment: Windows x86_64, local toolchain, 2026-12-15 session.
Phase 03 baseline: 100 tests (49 unit + 51 integration) after 1 transient failure
on one full run (green on rerun).

## This master session (exact commands)

- `cargo test --workspace installer` → 10 installer unit tests PASS (lock, fencing,
  stale, state, symlink/cleanup).
- `cargo test --workspace --test cli sdk_install_from_url_local_server` →
  PASS (after fixing the test server: blocking socket).
- `cargo test --workspace sdk` → PASS (sdk commands).
- Full suite repeated at this session's final validation — figures recorded in
  the session closing report (unit + integration).

## Flake investigation (Phase 04.5)

Differential: the old failure occurred 1× on a full Phase 03 run, green on 2 full reruns
+ 3× isolated runs of the concurrent test. This session ran the full suite
repeatedly; final results at the report close. Strongest hypothesis: machine resource
contention (parallel tests + child quand processes) — **not yet proven**;
no assertion was weakened.

Final master-session result: full suite **110 tests PASS (55 unit + 55 integration)**
on two consecutive runs; fmt PASS; clippy PASS; release PASS; examples PASS.
`cargo audit`: BLOCKED (`no such command: audit`, exit 101).
