# Quand Release Distribution (design)

Chosen official channel: **GitHub Releases** repo
(dani12po/Quand-Script) — proposed artifact names:
`Quand-SDK-<v>-windows-x64.zip`, `Quand-SDK-<v>-linux-x64.tar.gz`, dst.

Status: **PLANNED** — no release has been published yet; no URL may be
assumed. The draft workflow `.github/workflows/release.yml`
(build+test+package per runner, minimal permissions) was added as an
untested draft on GitHub.

Future release gate: green build matrix, per-platform packages verified by
checksum, signed manifest (key separate from the repo), owner approval,
then publish. No automatic publishing from a build branch.
