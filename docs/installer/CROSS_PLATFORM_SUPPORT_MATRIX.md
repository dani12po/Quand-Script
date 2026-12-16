# Cross-Platform Support Matrix

| Target | Compile | Native E2E | Status |
|---|---|---|---|
| Windows x86_64 (gnu) | PASS | PASS locally (package/offline/URL-loopback/uninstall) | VERIFIED locally |
| Linux x86_64 (gnu) | `cargo check --target x86_64-unknown-linux-gnu` PASS in this session | no (no linker/runner) | COMPILED only |
| Windows ARM64 | not built | no | PLANNED |
| Linux ARM64 | no | no | PLANNED |
| macOS ARM64/x86_64 | no | no | PLANNED |

Cross-compile/check is not evidence of a native installation. The release workflow lists
windows/ubuntu/macos runners if run by the owner (never executed).
