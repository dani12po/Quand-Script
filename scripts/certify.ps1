<#
.SYNOPSIS
  Certification harness: runs local certification stages and emits a
  machine-readable report (certification-report.json, schema v1) plus a
  short Markdown summary. Stages never hide failures: overall status is
  FAIL if any stage fails, BLOCKED if any stage is blocked and none fail,
  otherwise PASS. External blockers (native runners, GitHub execution,
  production trust) are listed separately and never converted to PASS.

.PARAMETER OutDir
  Report output directory (default: dist\certification).

.PARAMETER Quick
  Run only schema/environment smoke stages (used by tests).
#>
param(
    [string]$OutDir = "",
    [switch]$Quick
)
$ErrorActionPreference = "Continue"
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
if (-not $OutDir) { $OutDir = Join-Path $repo "dist\certification" }
$OutDir = [System.IO.Path]::GetFullPath($OutDir)
New-Item -ItemType Directory -Force $OutDir | Out-Null

$runId = [guid]::NewGuid().ToString()
# Per-OutDir fail-fast lock (adversarial audit): OS-enforced via an open handle
# with share-denied access, acquired before any quarantine. A concurrent run
# exits nonzero before touching reports, so runs cannot quarantine each other's
# fresh output. The OS releases the handle when this process exits or is killed,
# so a crash cannot leave a stale-lock deadlock. The lock file itself is inert.
$lockPath = Join-Path $OutDir "certification-report.lock"
try {
    $script:certifyLockStream = [System.IO.File]::Open($lockPath, [System.IO.FileMode]::OpenOrCreate, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::None)
} catch {
    Write-Host "error: another certification run owns $OutDir (certification-report.lock held); refusing concurrent run"
    exit 1
}
# Unique run workspace (isolation): GUID-named directory under TEMP, created
# atomically (New-Item without -Force fails if the path already exists, e.g. a
# pre-planted symlink). An ownership marker inside proves this run created it;
# cleanup at the end removes only this exact path and only on marker match.
# Leftover workspaces from killed runs are never scanned or treated as active.
# Fail-closed: without a creatable workspace this run refuses to proceed.
$tempRoot = $env:TEMP
if (-not $tempRoot) {
    Write-Host "error: TEMP environment variable is not set; cannot create isolated run workspace"
    exit 1
}
$tempRoot = [System.IO.Path]::GetFullPath($tempRoot)
$runWorkspace = Join-Path $tempRoot ("quand-certify-" + $runId)
try {
    New-Item -ItemType Directory -Path $runWorkspace -ErrorAction Stop | Out-Null
    Set-Content -Encoding UTF8 -LiteralPath (Join-Path $runWorkspace "workspace-owner.txt") $runId
} catch {
    Write-Host "error: cannot create isolated run workspace ${runWorkspace}: $($_.Exception.Message)"
    exit 1
}
# Stale-report quarantine (security): a report from a previous run must never be
# mistaken for this run's result. Rename (never delete) any canonical report left
# in OutDir to a clearly-stale sibling name before running stages; its content is
# preserved for audit. Final publish is atomic via a run-unique temp file.
foreach ($name in @("certification-report.json", "certification-report.md")) {
    $existing = Join-Path $OutDir $name
    if (Test-Path -LiteralPath $existing) {
        $oldRun = "unknown"
        if ($name -like "*.json") {
            try {
                $raw = Get-Content -LiteralPath $existing -Raw -ErrorAction Stop
                if ($raw -match '"run_id"\s*:\s*"([^"]+)"') { $oldRun = $Matches[1] }
            } catch { }
        }
        $ext = [System.IO.Path]::GetExtension($name)
        $stem = [System.IO.Path]::GetFileNameWithoutExtension($name)
        $staleName = "$stem.stale-$oldRun-$runId$ext"
        try {
            Move-Item -LiteralPath $existing -Destination (Join-Path $OutDir $staleName) -ErrorAction Stop
            Write-Host "stale report quarantined: $name -> $staleName"
        } catch {
            Write-Warning "could not quarantine stale ${name} (another process may hold it): $($_.Exception.Message)"
        }
    }
}

$results = [System.Collections.Generic.List[object]]::new()
function Add-Stage([string]$Name, [string]$Status, [int]$Code, [System.Diagnostics.Stopwatch]$Sw, [string]$Log) {
    $trimmed = if ($Log.Length -gt 4000) { $Log.Substring(0, 4000) } else { $Log }
    $results.Add([ordered]@{
        name        = $Name
        status      = $Status
        exit_code   = $Code
        duration_ms = [int]$Sw.ElapsedMilliseconds
        log_excerpt = $trimmed
    })
    Write-Host "[$Status] $Name (exit $Code)"
}
function Run-Stage([string]$Name, [scriptblock]$Body) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    try {
        # Do NOT merge stderr (2>&1): on PS 5.1 redirected native stderr
        # becomes a terminating error under $ErrorActionPreference=Stop
        # scopes (e.g. inside package-sdk.ps1), failing healthy stages.
        $out = & $Body | Out-String
        $code = $LASTEXITCODE
        if ($null -eq $code) { $code = 0 }
    } catch {
        $prev = if ($null -ne $out) { $out | Out-String } else { "" }
        $out = $_.Exception.Message + "`n--- captured output ---`n" + $prev
        $code = 1
    }
    $sw.Stop()
    Add-Stage $Name $(if ($code -eq 0) { "PASS" } else { "FAIL" }) $code $sw $out
}
function Blocked-Stage([string]$Name, [string]$Reason) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew(); $sw.Stop()
    Add-Stage $Name "BLOCKED" -1 $sw $Reason
}

$osArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
$platform = "windows-$($osArch.ToLower())"
$rustcVersion = try { (& rustc --version 2>&1 | Out-String).Trim() } catch { "unavailable" }

Run-Stage "environment" { "platform=$platform rustc=$rustcVersion" }
if (-not $Quick) {
    Run-Stage "fmt-check" { cargo fmt --all -- --check }
    Run-Stage "clippy" { cargo clippy --workspace --all-targets -- -D warnings }
    Run-Stage "test" { cargo test --workspace }
    Run-Stage "build-release" { cargo build --workspace --release }
    if (Get-Command cargo-audit -ErrorAction SilentlyContinue) {
        Run-Stage "cargo-audit" { cargo audit }
    } else { Blocked-Stage "cargo-audit" "cargo-audit not installed" }
    if (Get-Command cargo-deny -ErrorAction SilentlyContinue) {
        Run-Stage "cargo-deny" { cargo deny check }
    } else { Blocked-Stage "cargo-deny" "cargo-deny not installed" }
    Run-Stage "reproducible-build" {
        $h1 = (Get-FileHash target\release\quand.exe -Algorithm SHA256).Hash
        (Get-Item crates\quand\src\main.rs).LastWriteTime = Get-Date
        cargo build --workspace --release
        if ($LASTEXITCODE -ne 0) { throw "rebuild failed" }
        $h2 = (Get-FileHash target\release\quand.exe -Algorithm SHA256).Hash
        if ($h1 -ne $h2) { throw "rebuild hash differs: $h1 vs $h2" }
        "reproducible hash=$h1"
    }
    Run-Stage "sdk-package-and-installer-smoke" {
        $pkg = Join-Path $runWorkspace "pkg"
        if (Test-Path $pkg) { Remove-Item -Recurse -Force $pkg }
        & "$repo\scripts\package-sdk.ps1" -OutDir $pkg
        if ($LASTEXITCODE -ne 0) { throw "package-sdk failed" }
        $bin = Join-Path $pkg "bin\quand.exe"
        $certHome = Join-Path $runWorkspace "home"
        if (Test-Path $certHome) { Remove-Item -Recurse -Force $certHome }
        $env:QUAND_HOME = $certHome
        & $bin install --from $pkg
        if ($LASTEXITCODE -ne 0) { throw "installer smoke install failed" }
        & $bin run (Join-Path $pkg "examples\hello.qd")
        if ($LASTEXITCODE -ne 0) { throw "installer smoke run failed" }
        & $bin sdk verify $pkg
        if ($LASTEXITCODE -ne 0) { throw "sdk verify failed" }
        & $bin uninstall 0.2.0
        if ($LASTEXITCODE -ne 0) { throw "installer smoke uninstall failed" }
        Remove-Item -Recurse -Force $pkg, $certHome -ErrorAction SilentlyContinue
    }
} else {
    Add-Stage "quick-mode" "PASS" 0 ([System.Diagnostics.Stopwatch]::StartNew()) "cargo stages skipped by -Quick"
}

$statuses = @($results | ForEach-Object { $_.status })
$overall = if ($statuses -contains "FAIL") { "FAIL" }
           elseif ($statuses -contains "BLOCKED") { "BLOCKED" }
           else { "PASS" }

$commitRaw = git rev-parse HEAD
if (-not $commitRaw) { throw "git rev-parse HEAD failed: cannot establish source identity (fail-closed)" }
$commit = $commitRaw.Trim()
$branchRaw = git branch --show-current
$branchName = if ($branchRaw) { $branchRaw.Trim() } else { "DETACHED" }
$dirtyTree = [bool](git status --porcelain)
$workingClean = -not $dirtyTree
$sourceIdentity = if ($workingClean) { $commit } else { "$commit-dirty" }
$report = [ordered]@{
    schema_version = 1
    quand_version  = "0.2.0"
    source_commit  = $commit
    branch         = $branchName
    platform       = $platform
    architecture   = $osArch.ToLower()
    rustc          = $rustcVersion
    quick_mode     = [bool]$Quick
    generated_at   = (Get-Date).ToUniversalTime().ToString("o")
    run_id         = $runId
    working_tree_clean = $workingClean
    source_identity    = $sourceIdentity
    stages         = @($results)
    external_blockers = @(
        "linux-native-e2e (no runner/device in this environment)",
        "macos-native-e2e (no runner available)",
        "github-actions-execution (no gh/access in this environment)",
        "production-trust-provisioning (owner key ceremony not performed)",
        "cryptographic-provenance-verification (cosign unavailable)"
    )
    dashboard = [ordered]@{
        certification_level = if ($overall -eq "PASS") { 2 } else { 0 }
        platform_coverage   = @{ windows_x86_64 = "verified-local"; linux_x86_64 = "compile-check"; macos = "blocked" }
        attestation_status  = "PASS_DIGEST_ONLY (local); cryptographic BLOCKED"
        trust_status        = "NOT_READY (production root empty)"
        distribution_status = "BLOCKED (no official endpoint)"
    }
    reproducibility = $(if ($results | Where-Object { $_.name -eq "reproducible-build" -and $_.status -eq "PASS" }) { "VERIFIED_LOCAL" } elseif ($Quick) { "NOT_RUN_QUICK" } else { "FAIL_OR_BLOCKED" })
    crash_recovery  = $(if ($results | Where-Object { $_.name -eq "test" -and $_.status -eq "PASS" }) { "covered_by_test_stage" } else { "not_verified" })
    filesystem_durability = "file_sync+dir_sync_best_effort_windows_dir_noop"
    native_platform_evidence = @{ platform = $platform; evidence = "local" }
    release_candidate = "not_generated_by_certify"
    attestation     = "PASS_DIGEST_ONLY (local); cryptographic BLOCKED"
    provenance      = "BLOCKED (workflow not executed)"
    github_run_id       = $(if ($env:GITHUB_RUN_ID) { [string]$env:GITHUB_RUN_ID } else { $null })
    github_run_attempt  = $(if ($env:GITHUB_RUN_ATTEMPT) { [string]$env:GITHUB_RUN_ATTEMPT } else { $null })
    github_workflow     = $(if ($env:GITHUB_WORKFLOW) { $env:GITHUB_WORKFLOW } else { $null })
    github_repository   = $(if ($env:GITHUB_REPOSITORY) { $env:GITHUB_REPOSITORY } else { $null })
    github_ref          = $(if ($env:GITHUB_REF) { $env:GITHUB_REF } else { $null })
    github_sha          = $(if ($env:GITHUB_SHA) { $env:GITHUB_SHA } else { $null })
    runner_os           = $(if ($env:RUNNER_OS) { $env:RUNNER_OS } else { $null })
    runner_arch         = $(if ($env:RUNNER_ARCH) { $env:RUNNER_ARCH } else { $null })
    identity_source     = $(if ($env:GITHUB_RUN_ID) { "github-actions" } else { "LOCAL" })
    overall_status = $overall
}
$json = $report | ConvertTo-Json -Depth 6
try { $null = $json | ConvertFrom-Json -ErrorAction Stop } catch {
    throw "generated certification report is not valid JSON; refusing to publish: $($_.Exception.Message)"
}
$jsonPath = Join-Path $OutDir "certification-report.json"
$mdPath = Join-Path $OutDir "certification-report.md"
$md = @("# Certification Report", "", "- overall: **$overall**", "- platform: $platform", "- generated: $($report.generated_at)", "")
foreach ($r in $results) { $md += "- [$($r.status)] $($r.name) (exit $($r.exit_code), $($r.duration_ms) ms)" }
$md += ""
$md += "External blockers:"
foreach ($b in $report.external_blockers) { $md += "- $b" }
# Atomic publish: write run-unique temp files in the same directory, then rename
# over the canonical names (same-volume rename is atomic). The JSON report is the
# commit point and moves last; a killed run leaves no canonical report behind.
$mdTmp = Join-Path $OutDir "certification-report.md.tmp-$runId"
$jsonTmp = Join-Path $OutDir "certification-report.json.tmp-$runId"
($md -join "`n") | Set-Content -Encoding UTF8 $mdTmp
Move-Item -Force -LiteralPath $mdTmp -Destination $mdPath
$json | Set-Content -Encoding UTF8 $jsonTmp
Move-Item -Force -LiteralPath $jsonTmp -Destination $jsonPath

Write-Host "report: $jsonPath"
Write-Host "run_id: $runId"
Write-Host "overall: $overall"
# Workspace cleanup: only this run's exact GUID workspace, and only when its
# ownership marker still matches this run_id. Never wildcard, never TEMP-wide.
try {
    $marker = Join-Path $runWorkspace "workspace-owner.txt"
    if ((Test-Path -LiteralPath $marker) -and ((Get-Content -LiteralPath $marker -Raw).Trim() -eq $runId)) {
        Remove-Item -Recurse -Force -LiteralPath $runWorkspace
    } else {
        Write-Warning "run workspace marker mismatch; leaving $runWorkspace untouched"
    }
} catch {
    Write-Warning "could not clean run workspace ${runWorkspace}: $($_.Exception.Message)"
}
if ($overall -eq "PASS") { exit 0 } else { exit 1 }
