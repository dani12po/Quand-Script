# Quand SDK Architecture (SDK-01)

The SDK is a developer installation package built from components that **already exist** (the same
Rust compiler, with no duplicate implementation). Verified minimum layout:

```text
Quand-SDK-<cli_version>-<platform>/
├── bin/quand.exe            # compiler+runtime+CLI (stdlib embedded builtins)
├── lib/std/README.md        # honest: stdlib = builtins in the binary (not yet .qd modules)
├── templates/basic/         # actual output of `quand new basic` (main.qd, manifest, README)
├── docs/                    # README + docs/language + docs/migrations
├── examples/*.qd            # official examples
├── licenses/LICENSE
├── sdk-manifest.json        # versions (cli/cargo/compiler), platform, commit, sha256 of bin
└── checksums.sha256         # sha256 of all files (relative, '/')
```

Components: **required** bin+templates+examples+manifest+checksums;
**future** a separate lib/runtime & lib/compiler (when the runtime is separated from
the binary), include/, a native installer, and a POSIX packaging script.

Versions are recorded as-is from three sources (TD-04 not yet fixed):
`cli_version` from `quand version`, `cargo_version` from Cargo.toml,
`compiler_version` from `build.rs COMPILER_VERSION`.
