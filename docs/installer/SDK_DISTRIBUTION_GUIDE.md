# SDK Distribution Guide

The package is built by `scripts/package-sdk.ps1` (Windows verified; POSIX = PLANNED):

```text
bin/quand.exe · lib/std/README.md (stdlib embedded builtins — jujur)
templates/basic · docs/ · examples/*.qd · licenses/LICENSE
sdk-manifest.json (cli=cargo=0.2.0 sejak unifikasi versi; compiler build id terpisah)
checksums.sha256
```

Version: Cargo unified to `0.2.0` = the CLI version (formerly 0.1.0 — TD-04 closed
for cargo↔CLI; `compiler_version` remains a separate cache build-id, not the product version).

Distribution: offline folder/ZIP (`install --from` / `install --from-zip`) and
signed URL (`install --url`). Templates: `quand new <name>` (cli, default)
and `--template library` (lib.qd) — both tested.
