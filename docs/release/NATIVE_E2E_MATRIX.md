# Native E2E Matrix

| Platform | Actual native E2E | Evidence |
|---|---|---|
| Windows x86_64 | PASS (local) | integration suite + manual E2E from the RC package |
| Linux x86_64 | BLOCKED_EXTERNAL_RUNNER | compile-check only; no Docker/WSL/runner on this machine |
| macOS ARM64/x86_64 | BLOCKED_EXTERNAL_RUNNER | no runner/target |
| Windows ARM64 | BLOCKED | not built |

The `cross-platform-certification.yml` workflow runs the same matrix
on GitHub runners when the owner executes it (it has never run).
