# Quand Installer Threat Model

Assets: integrity of the installed SDK, the correct active version, user files outside the root, user OS privileges.
Actors: malicious package server/relay, modified local package, concurrent installer processes, user misdirection.

| Threat | Mitigation status |
|---|---|
| Modified package → checksum mismatch | **Mitigated** (SHA-256 per file + binary in manifest; tamper rollback tested) |
| Manifest substitution (hash diganti konsisten) | **BLOCKED** — requires signature; checksums alone are not authentic |
| Path traversal via checksums/manifest paths | **Mitigated** (Normal-only components, strict version-name charset; tested) |
| Uninstall traversal deleting outside the root | **Mitigated** (version validation + target under versions/) |
| Partial install appearing successful | **Mitigated** (staging+rename; on failure staging is discarded, active version unchanged) |
| Overwriting an installed version | **Mitigated** (rejected if the version already exists) |
| Silent downgrade | PLANNED (requires signed metadata + minimum-version policy) |
| Download MITM/host jahat | N/A in this phase (no network path); PLANNED HTTPS+pinning |
| Symlink escape during copy | PARTIAL: copy_tree rejects non-file/non-dir entries; symlinks in the source package are not followed as files (file_type symlink → error) |
| Konkurensi dua installer | PARTIAL: per-PID staging; two-version activation race is not locked (risk accepted in this phase, documented) |
| BOM/parsing quirks | Mitigated (UTF-8 BOM tolerated — real bug found by E2E) |
