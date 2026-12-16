# Quand Bootstrap Design

Problem: `quand install` cannot run if `quand` does not yet exist.

## Implemented now

The `quand` binary itself is the offline bootstrap: copy the binary + SDK package
(produced by `scripts/package-sdk.ps1`) to the target machine, then:

```text
quand install --from <sdk-dir>
```

No Rust is required, and no previously installed Quand is required (proven by
the clean-install test from TEMP). Unverified scripts are never executed.

## Designed, not yet available (PLANNED/BLOCKED)

- A separate small bootstrap binary per platform (Windows .exe, Linux/macOS
  binary) that downloads a signed official release — **blocked**: no official
  release, signing key, or distribution URL has yet been issued by the owner.
  Do not invent URLs.
- One-line install (`curl | sh`, etc.): **rejected by design** unless
  the published script is verified by checksum/signature by the owner.
- WinGet/Homebrew/package repo: possible future alternative channels, not core.
