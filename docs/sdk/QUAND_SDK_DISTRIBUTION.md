# Quand SDK Distribution (design + status)

| Target platform | Status |
|---|---|
| Windows x86_64 | **Verified** — `scripts/package-sdk.ps1`; the package was built and run from a separate directory |
| Linux x86_64 | PLANNED — a POSIX script + a tested CI build are required |
| macOS ARM64 / x86_64 | PLANNED — a tested build on a macOS runner is required |

Strategy: a checksum-verified portable archive/directory first;
a native installer (MSI/dmg/deb) only after the archive has been proven.
Update: the manifest states the version; an automatic update mechanism is **not yet**
implemented (design: download the archive + verify sha256 + explicit user confirmation;
rollback = restore the previous version folder). Uninstall =
deleting the SDK folder (unrelated files are untouched — tested).

Signing: planned (manifest signed with minisign/sigstore) —
**not yet present**; current integrity = `checksums.sha256` + the binary hash in
`sdk-manifest.json`. Offline installation is supported by construction
(local archive/directory, no network).
