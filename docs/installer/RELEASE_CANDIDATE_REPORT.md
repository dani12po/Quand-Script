# Release Candidate Report (LOCAL, UNSIGNED — not a public release)

Version: 0.2.0 (Cargo=CLI) · compiler build id: quandc-phase2-1 · source commit: ecc9386 (+ working tree containing all previous phases).
This artifact's platform: windows-x86_64 only (the Linux compile-check produces no artifact).

| Artifact (in `dist/rc-0.2.0/`, gitignored) | Bytes | SHA-256 |
|---|---:|---|
| Quand-SDK-0.2.0-windows-x86_64.zip | 3,439,746 | `81B168C2F741AE4C9C4DCA42F70EC0090CEE9C2443D6736C74858FC1D9AA7858` |
| bin/quand.exe (inside the package) | — | `731307C019C105D3499A300AACB4AED7FF889E680BA154744EA86618535FF642` |

Status: RC **unsigned** (package-internal checksums are verified on local
installation; there is no production signature). Must not be forwarded as an official release.

Level-6 session note: a packager bug was found & fixed — a relative `OutDir`
corrupted paths in `checksums.sha256` (derived by trimming from an absolute path with
relative length); the installer correctly rejected it (fail-safe). The packager now
normalizes `OutDir` to absolute; the RC above was regenerated & E2E ran.
