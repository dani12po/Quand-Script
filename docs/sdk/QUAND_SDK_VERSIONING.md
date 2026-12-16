# Quand SDK Versioning

## Version sources today (honest)

| Version | Value | Source |
|---|---|---|
| CLI (`quand version`, `sdk info`) | `0.2.0` | `main.rs VERSION` |
| Cargo package | `0.1.0` | `Cargo.toml` |
| Compiler cache/build | `quandc-phase2-1` | `build.rs COMPILER_VERSION` |

All three are recorded as-is in `sdk-manifest.json` (not disguised).
Unifying them into a single version source is TD-04 (Roadmap Phase 06/10) and a prerequisite
before a public release channel.

## Design policy

- An SDK release binds: cli_version + compiler_version + git_commit +
  platform. Project compatibility is tested against the (cli, compiler) pair
  recorded in the manifest, not against a claim that "all versions are compatible".
- A channel (stable/beta) is planned after a green CI matrix; none exists yet.
- A breaking language change bumps the CLI minor version and is recorded in the changelog
  (no CHANGELOG.md yet — documentation debt, Phase 10).
