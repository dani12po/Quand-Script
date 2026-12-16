# Reproducible Build

Result of this session's test: **NOT reproducible with the current setup.**

Two consecutive release rebuilds (only the mtime of `main.rs` was touched, with no
source changes) produced different binary SHA-256 values:
`53CB431A…` then `731307C0…`. The specific cause has not yet been isolated
(candidates: debug-info/path embedding/toolchain gnu linker nondeterminism).

Honest consequences:
- An artifact digest is meaningful only for that artifact itself (verification is
  performed against the announced digest, not against an expectation of an identical rebuild).
- A reproducible-build claim is FORBIDDEN until two identical builds are proven.
- Further investigation (not yet done): stripping debug info, `-C link-arg` build-id
  handling, SOURCE_DATE_EPOCH, comparing binary sections between builds.

## Forensic session resolution (2026-12-15)

Controlled experiment (rustc 1.100.0-nightly, windows-gnu):
- E1/E2 (normal configuration): different hashes, same size 11,681,845 B.
- Binary diff: exactly **2 bytes** differ out of 11,681,845 — offset 136
  (PE TimeDateStamp from the linker) and offset 216 (the derived PE checksum).
- E3/E4 with `SOURCE_DATE_EPOCH=0`: identical hash `CAC22D57…`, diff of 0 bytes.
- Permanent fix: `.cargo/config.toml` sets
  `SOURCE_DATE_EPOCH=0` (forced) for all repository builds.
- Proof: 3 consecutive builds after the fix (clean shell environment,
  only the mtime touched) produced the identical hash `CAC22D57…` ×3.

Updated conclusion: **reproducible on this toolchain/platform** with
the repository configuration above. Residual: other platforms (Linux/macOS linker)
are not yet proven; a toolchain change can change the result — the same lockfile +
toolchain version remain required.

## Linux/macOS (this session)

- Linux x86_64-gnu: `cargo check` PASS (compile only — no
  Linux linker on the Windows host; the ELF build-id cannot be evaluated).
- macOS: BLOCKED (no target/runner).
Status is recorded per platform; the Windows claim is not generalised.

Linux attempt in this session: `cargo build --target x86_64-unknown-linux-gnu`
failed at the host linker (mingw ld rejects `--eh-frame-hdr`) — an ELF build from
this Windows host cannot be performed without an ELF/lld linker; the status remains
COMPILE-CHECK only (cargo check PASS). macOS: BLOCKED (no target).
