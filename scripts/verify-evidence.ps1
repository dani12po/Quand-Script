<#
.SYNOPSIS
  Verify an external-certification evidence bundle:
  required files present, RC_SHA256SUMS matches every listed file,
  certification-report.json parses with schema_version 1 and a run_id.
  Exit 0 = bundle consistent, 1 = inconsistency, 2 = usage/io.
  This validates evidence integrity, not the truth of the stages inside.
.EXAMPLE
  .\scripts\verify-evidence.ps1 -BundleDir dist\external-certification-handoff
.NOTES
  Assurance without identity pinning is INTEGRITY ONLY: checksums, schema,
  stage/commit/branch consistency. Freshness (that the report came from the
  run you expect) additionally requires -ExpectedLocalRunId (local run_id
  printed by certify) or -ExpectedRunId (GitHub run). Digest verification is
  not cryptographic attestation.
#>
param(
    [Parameter(Mandatory = $true)][string]$BundleDir,
    [string]$ExpectedCommit = "",
    [string]$ExpectedRunId = "",
    [string]$ExpectedLocalRunId = "",
    [string]$ExpectedRepository = "",
    [string]$ExpectedWorkflow = "",
    [string]$ExpectedRef = "",
    [string]$ExpectedRunAttempt = "",
    [string]$ExpectedBranch = "",
    [switch]$RequireFull,
    [switch]$RequireCleanTree
)
$ErrorActionPreference = "Stop"
function Fail($m) { Write-Error $m; exit 1 }

if (-not (Test-Path -LiteralPath $BundleDir)) { Write-Host "RESULT: FAIL bundle missing: $BundleDir"; exit 2 }
$required = @(
    "README.md", "REPOSITORY_STATE.md", "RC_IDENTITY.json", "RC_SHA256SUMS",
    "CERTIFICATION_PLAN.md", "PLATFORM_MATRIX.md", "WORKFLOW_DISPATCH.md",
    "EVIDENCE_ACCEPTANCE.md", "OWNER_SECURITY_CEREMONY.md", "BLOCKERS.md",
    "FINAL_READINESS.md", "certification-report.json"
)
foreach ($f in $required) {
    if (-not (Test-Path (Join-Path $BundleDir $f))) { Fail "missing evidence file: $f" }
}
$rawReport = Get-Content (Join-Path $BundleDir "certification-report.json") -Raw
# Duplicate JSON keys are silently last-wins in ConvertFrom-Json; reject them.
# Case-insensitive because PS property access is case-insensitive.
foreach ($k in @("schema_version", "run_id", "source_commit", "overall_status", "working_tree_clean", "quick_mode")) {
    $count = ([regex]::Matches($rawReport, "(?i)`"$k`"")).Count
    if ($count -gt 1) { Fail "duplicate JSON key '$k' in certification report" }
}
# Escaped keys (e.g. "run\u005fid") decode to the same property in
# ConvertFrom-Json but evade the raw-text count above; reject \u escapes
# in the header region (everything before the stages array).
$stagesIndex = $rawReport.IndexOf('"stages"')
$headerRegion = if ($stagesIndex -ge 0) { $rawReport.Substring(0, $stagesIndex) } else { $rawReport }
if ($headerRegion -match '\\u[0-9a-fA-F]{4}') { Fail "ambiguous escaped keys in certification report header" }
$report = $rawReport | ConvertFrom-Json
if ($report.schema_version -ne 1) { Fail "certification report schema_version != 1" }
if ([string]::IsNullOrWhiteSpace($report.run_id)) { Fail "certification report has no run_id (stale or foreign report)" }
if ($ExpectedLocalRunId -ne "" -and [string]$report.run_id -ne $ExpectedLocalRunId) {
    Fail "local run_id mismatch: report=$($report.run_id) expected=$ExpectedLocalRunId (stale or foreign report)"
}
if ([string]::IsNullOrWhiteSpace($report.overall_status)) { Fail "certification report has no overall_status" }
if ($report.overall_status -notin @("PASS", "FAIL", "BLOCKED")) { Fail "invalid overall_status value: $($report.overall_status)" }
if ($report.source_commit -notmatch '^[0-9a-fA-F]{40}$') { Fail "source_commit is not a full 40-hex commit SHA: '$($report.source_commit)'" }
$reportCommitNorm = ([string]$report.source_commit).ToLowerInvariant()
if ([string]::IsNullOrWhiteSpace($report.branch)) { Fail "certification report missing branch" }
if ([string]::IsNullOrWhiteSpace($report.platform) -or [string]::IsNullOrWhiteSpace($report.architecture)) {
    Fail "certification report missing platform/architecture"
}
# Stage integrity: empty/duplicate stages, or PASS claimed over non-PASS stages, is inconsistent.
# Nested duplicate keys inside stage objects are caught by counting raw
# "name":/"status": occurrences against the parsed stage count.
$nameCount = ([regex]::Matches($rawReport, '"name":')).Count
$statusCount = ([regex]::Matches($rawReport, '"status":')).Count
$stageList = @($report.stages)
if ($nameCount -ne $stageList.Count -or $statusCount -ne $stageList.Count) {
    Fail "stage object key counts inconsistent (raw name=$nameCount status=$statusCount parsed=$($stageList.Count)); possible duplicate nested keys"
}
if ($stageList.Count -eq 0) { Fail "certification report has empty stages" }
$stageNames = @($stageList | ForEach-Object { $_.name })
if (($stageNames | Sort-Object -Unique).Count -ne $stageNames.Count) { Fail "duplicate stage names in certification report" }
if ($report.overall_status -eq "PASS") {
    $nonPass = @($stageList | Where-Object { $_.status -ne "PASS" })
    if ($nonPass.Count -gt 0) {
        Fail "inconsistent report: overall PASS but stage(s) not PASS: $(($nonPass | ForEach-Object { $_.name }) -join ', ')"
    }
}
if ($RequireFull) {
    $requiredStages = @("environment", "fmt-check", "clippy", "test", "build-release", "cargo-audit", "cargo-deny", "reproducible-build", "sdk-package-and-installer-smoke")
    foreach ($stName in $stageNames) {
        if ($stName -notin $requiredStages) { Fail "unknown stage in full certification report: $stName" }
    }
    foreach ($req in $requiredStages) {
        $st = $stageList | Where-Object { $_.name -eq $req }
        if (-not $st) { Fail "full certification missing required stage: $req" }
        if ($st.status -ne "PASS") { Fail "required stage $req is $($st.status), not PASS" }
    }
}
if ($RequireFull -and $report.quick_mode -eq $true) {
    Fail "quick-mode report is not full certification evidence (quick_mode=true)"
}
if ($ExpectedCommit -ne "" -and $reportCommitNorm -ne $ExpectedCommit.ToLowerInvariant()) {
    Fail "source commit mismatch: report=$($report.source_commit) expected=$ExpectedCommit"
}
if ($RequireCleanTree -and $report.working_tree_clean -ne $true) {
    Fail "working tree not clean (official certification requires a committed clean tree)"
}
if ($ExpectedRunId -ne "") {
    if ([string]$report.github_run_id -ne $ExpectedRunId) {
        Fail "GitHub run id mismatch: report=$($report.github_run_id) expected=$ExpectedRunId"
    }
    if ($report.identity_source -ne "github-actions") {
        Fail "report identity_source is not github-actions (local evidence cannot substitute for GitHub runs)"
    }
}
if ($ExpectedRepository -ne "" -and [string]$report.github_repository -ne $ExpectedRepository) {
    Fail "repository mismatch: report=$($report.github_repository) expected=$ExpectedRepository"
}
if (-not [string]::IsNullOrWhiteSpace([string]$report.github_run_id) -and [string]$report.github_run_id -notmatch '^[0-9]+$') {
    Fail "github_run_id is not numeric: $($report.github_run_id)"
}
if (-not [string]::IsNullOrWhiteSpace([string]$report.github_run_attempt) -and [string]$report.github_run_attempt -notmatch '^[0-9]+$') {
    Fail "github_run_attempt is not numeric: $($report.github_run_attempt)"
}
if ($ExpectedWorkflow -ne "" -and [string]$report.github_workflow -ne $ExpectedWorkflow) {
    Fail "workflow mismatch: report=$($report.github_workflow) expected=$ExpectedWorkflow"
}
if ($ExpectedRef -ne "" -and [string]$report.github_ref -ne $ExpectedRef) {
    Fail "ref mismatch: report=$($report.github_ref) expected=$ExpectedRef"
}
if ($ExpectedRunAttempt -ne "" -and [string]$report.github_run_attempt -ne $ExpectedRunAttempt) {
    Fail "run attempt mismatch: report=$($report.github_run_attempt) expected=$ExpectedRunAttempt"
}
if ($ExpectedBranch -ne "" -and [string]$report.branch -ne $ExpectedBranch) {
    Fail "branch mismatch: report=$($report.branch) expected=$ExpectedBranch"
}
if (-not [string]::IsNullOrWhiteSpace([string]$report.github_sha) -and ([string]$report.github_sha).ToLowerInvariant() -ne $reportCommitNorm) {
    Fail "github_sha does not match source_commit"
}
Write-Host "report: schema=1 run_id=$($report.run_id) overall=$($report.overall_status)"

$identity = Get-Content (Join-Path $BundleDir "RC_IDENTITY.json") -Raw | ConvertFrom-Json
if ([string]::IsNullOrWhiteSpace($identity.zip_sha256)) { Fail "RC_IDENTITY.json missing zip_sha256" }
if (-not [string]::IsNullOrWhiteSpace($identity.source_commit) -and ([string]$identity.source_commit).ToLowerInvariant() -ne $reportCommitNorm) {
    Fail "source identity mismatch: report=$($report.source_commit) identity=$($identity.source_commit)"
}

$bad = 0
$seenRel = @{}
foreach ($line in Get-Content (Join-Path $BundleDir "RC_SHA256SUMS")) {
    if ([string]::IsNullOrWhiteSpace($line)) { continue }
    $parts = $line.Trim() -split '\s+', 2
    if ($parts.Count -lt 2) { Fail "malformed RC_SHA256SUMS line: $line" }
    $expected, $rel = $parts[0], $parts[1].Trim()
    if ($rel -match '(^|/)\.\.(/|$)' -or $rel.StartsWith('/') -or $rel -match '^[A-Za-z]:' -or $rel.Contains('\')) {
        Fail "unsafe path in RC_SHA256SUMS: $rel"
    }
    if ([string]::IsNullOrWhiteSpace($rel)) { Fail "empty path in RC_SHA256SUMS" }
    $dupKey = $rel.Normalize([Text.NormalizationForm]::FormC).ToLowerInvariant()
    if ($seenRel.ContainsKey($dupKey)) { Fail "duplicate/case-colliding entry in RC_SHA256SUMS: $rel" }
    $seenRel[$dupKey] = $true
    $path = Join-Path $BundleDir ($rel -replace '/', '\')
    if (-not (Test-Path -LiteralPath $path)) { Fail "evidence file referenced but missing: $rel" }
    $item = Get-Item -LiteralPath $path
    if ($item.Length -eq 0) { Fail "empty evidence file (rejected): $rel" }
    if ($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
        Fail "evidence entry is a symlink/reparse point (rejected): $rel"
    }
    # Component-wise reparse check: a symlinked/junctioned intermediate
    # directory must not smuggle outside content into the bundle.
    $cursor = $BundleDir
    foreach ($part in ($rel -split '/')) {
        if ($part -eq "" -or $part -eq ".") { continue }
        $cursor = Join-Path $cursor $part
        if ((Test-Path -LiteralPath $cursor) -and ((Get-Item -LiteralPath $cursor).Attributes -band [System.IO.FileAttributes]::ReparsePoint)) {
            Fail "evidence path traverses a symlink/reparse point (rejected): $rel"
        }
    }
    $actual = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    if ($actual -ne $expected.ToUpperInvariant()) {
        Write-Host "MISMATCH $rel expected=$expected actual=$actual"
        $bad++
    }
}
if ($bad -gt 0) { Fail "$bad evidence file(s) failed checksum verification" }
Write-Host "RESULT: PASS evidence bundle consistent (run_id=$($report.run_id))"
exit 0
