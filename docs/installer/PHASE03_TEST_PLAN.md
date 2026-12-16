# Phase 03 Test Plan & Results

| Scenario | Result |
|---|---|
| Valid delegation (root→release key within window) | PASS unit |
| Delegated outside the sequence window | REJECT unit |
| Metadata tamper / expired | REJECT unit |
| Trust metadata rollback (state) | REJECT (installer logic; unit state roundtrip+corrupt) |
| Corrupt state → safe failure | PASS unit |
| Lock: block, release, stale, corrupt | PASS unit |
| Two concurrent cross-process installs | PASS integration |
| `trust verify` valid + artifact tamper | PASS/REJECT integration |
| Official install via delegation + stored state | PASS integration |
| Empty production ring rejects test keys | PASS unit |
| Phase 02 regression (100 tests) | PASS (full suite green) |

Local signing simulation = the integration test chain above (deterministic test key);
**not** a GitHub Actions simulation (workflow not yet run — BLOCKED).
