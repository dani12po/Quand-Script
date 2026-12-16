# Cross-Platform Certification

The `.github/workflows/cross-platform-certification.yml` workflow runs
fmt/clippy/test/build/package/E2E-smoke + the certification harness on each runner
(windows/ubuntu/macos-latest; the actual architecture is recorded from the runner).

Evidence status: **NEVER EXECUTED** — no run ID can be
reported. Windows is verified locally (not in CI). Native Linux/macOS
remains BLOCKED until the owner runs it. See also
`CROSS_PLATFORM_SUPPORT_MATRIX.md` (docs/installer/).
