# Troubleshooting

## `quand doctor` says `[BLOCKED] trust root`

Expected until the production key ceremony. Official signed installs are
blocked in this state **by design**; offline installs from a local SDK
package still work (`quand install --from <sdk-dir>`) and are labeled
unsigned on stderr. Do not work around this by disabling verification —
there is no such switch.

## `quand install` / `quand update`: "no official release channel is configured yet"

Either install offline (`--from <sdk-dir>` / `--from-zip <zip>`) or set
`QUAND_RELEASE_BASE` to the official endpoint base URL. Plaintext HTTP
is refused for non-loopback hosts.

## "SDK version X is already installed" on update

Same-version reinstall via `update` is refused. To refresh, uninstall
first (`quand uninstall X`) then install again — this is also the
recovery path after a failed install.

## Two certification runs refuse to share an output directory

Intentional: `certify.ps1`/`certify.sh` take a fail-fast per-output-dir
lock so concurrent runs cannot quarantine each other's fresh reports.
Wait for the first run to finish, or give the second run its own
`OutDir`. A killed run releases the lock via the OS automatically
(Windows/POSIX `flock`); see the reliability audits in `docs/production/`.

## A stale `certification-report.json` will not be trusted

Reports from previous runs are quarantined to
`certification-report.stale-*.json` at run start (never deleted). If a
run fails before publishing, there is deliberately **no** canonical
report. Verify bundles with run pinning:
`scripts/verify-evidence.ps1 -BundleDir <dir> -ExpectedLocalRunId <id>`.

## Permissions denial when running a program

Programs run with default-deny capabilities (`read=[] write=[]` unless
the project manifest grants more). Add the needed grants to
`quand.manifest`, e.g. `# read: data`. `quand run` prints the effective
permission set on stderr.

## Both `main.qd` and `main.quand` exist

Ambiguous module/entry resolution is an error by design. Keep one:
rename the legacy file to `.qd` (contents are compatible).

## Still stuck?

Run `quand doctor` and `quand sdk doctor`, then check the audit reports
in `docs/production/` — known limitations (Bash/PS7 runtime, power-loss
durability, CI execution) are documented there with their exact status.
