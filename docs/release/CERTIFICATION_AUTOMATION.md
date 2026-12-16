# Certification Automation

Entry point: `scripts/certify.ps1` (PowerShell 5.1+; PS7 compatible by design).

```powershell
.\scripts\certify.ps1            # full local stages
.\scripts\certify.ps1 -Quick     # schema/environment smoke only (tests)
.\scripts\certify.ps1 -OutDir <dir>
```

Stages: environment, fmt-check, clippy, test, build-release, cargo-audit,
cargo-deny, sdk-package-and-installer-smoke. Each records
{name,status,exit_code,duration_ms,log_excerpt}. Overall =
FAIL if any FAIL, else BLOCKED if any BLOCKED, else PASS.
Output: `certification-report.json` (schema_version 1) +
`certification-report.md` in dist\certification (gitignored).
External blockers are listed, never converted to PASS.

Note on PS 5.1: native stderr (e.g. cargo "Finished…") becomes a terminating
error under `$ErrorActionPreference=Stop` when invoked through a pipeline —
the packager wraps the cargo invocation with a temporary `Continue` (the exit code
is still checked). This bug was found and fixed in this certification session.
A POSIX mirror is not yet implemented (planned; the workflow runs stages natively).
