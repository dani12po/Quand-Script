# Quand Cross-Platform Support

Honest status (SUPPORTED only if build+package+install+run+uninstall are tested):

| Platform | Status | Evidence |
|---|---|---|
| Windows x86_64 | PARTIAL (verified locally) | Package + offline install + doctor + uninstall tested on this machine; no native installer yet |
| Windows ARM64 | PLANNED | Build has never been run |
| Linux x86_64 | PLANNED | Root dir (`~/.local/share/quand`) implemented in code; POSIX packaging does not exist yet |
| Linux ARM64 | PLANNED | — |
| macOS ARM64/x86_64 | PLANNED | Root dir implemented; not yet tested |
| FreeBSD | PLANNED (future) | — |
| WSL/container/CI | PLANNED | Follows Linux |

Platform code (`default_root`, PATH separator, bin name) is centralized in
`installer.rs`; core logic is OS-independent.
