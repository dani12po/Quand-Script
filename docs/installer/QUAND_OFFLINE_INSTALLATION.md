# Quand Offline Installation

Offline is currently the only implemented installation path —
the entire flow works from a local package directory:

1. Build the package: `scripts/package-sdk.ps1 -OutDir <dir>` (requires the Rust toolchain
   only on the package-builder machine, not on the target machine).
2. Copy `<dir>` to the target machine (USB/internal/common share).
3. Run `bin\quand.exe install --from <dir>` with the appropriate `QUAND_HOME`.
4. Verification happens automatically (manifest + SHA-256 of all files);
   corrupt/tampered → installation rejected, no change to the active version.

No network, no telemetry, no hidden downloads.
