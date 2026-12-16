<#
.SYNOPSIS
  Fail-closed intake verification for the frozen migration bundle.
  Optionally copies the bundle (per manifest entry, never wildcard) into an
  EMPTY destination directory, then verifies the destination against
  NEW_REPOSITORY_SOURCE_MANIFEST.json + NEW_REPOSITORY_SOURCE_SHA256SUMS:
  every entry present with matching size + SHA-256, no extra files, no
  missing files, and no forbidden artifacts (.git, target, dist, caches,
  logs, binaries, RC archives, env/credential/private-key files).
  This script never deletes anything and never modifies the source bundle.
.PARAMETER BundleDir
  Frozen bundle root (contains docs/production/NEW_REPOSITORY_SOURCE_MANIFEST.json).
.PARAMETER CopyTo
  Optional EMPTY destination directory to copy the verified bundle into.
  Refuses to run if the destination exists and is non-empty.
.PARAMETER ReportPath
  Optional path for the JSON intake report (PASS/FAIL + failures). Written
  only on explicit request; parent directory is created if needed.
.EXAMPLE
  .\scripts\verify-migration-bundle.ps1 -BundleDir D:\quand-migration-bundle -ReportPath .\intake-report.json
.EXAMPLE
  .\scripts\verify-migration-bundle.ps1 -BundleDir D:\quand-migration-bundle -CopyTo D:\quand-new-repo -ReportPath .\intake-report.json
.NOTES
  Exit codes: 0 = PASS, 1 = FAIL (verification failures listed), 2 = usage/IO.
#>
param(
    [Parameter(Mandatory = $true)][string]$BundleDir,
    [string]$CopyTo = "",
    [string]$ReportPath = ""
)
$ErrorActionPreference = "Stop"

$failures = @()
function Add-Failure([string]$Message) { $script:failures += $Message }

$manifestRel = "docs/production/NEW_REPOSITORY_SOURCE_MANIFEST.json"
$sumsRel = "docs/production/NEW_REPOSITORY_SOURCE_SHA256SUMS"

$bundle = [System.IO.Path]::GetFullPath($BundleDir)
if (-not (Test-Path -LiteralPath $bundle -PathType Container)) {
    Write-Host "RESULT: FAIL bundle directory not found: $bundle"
    exit 2
}
$manifestPath = Join-Path $bundle ($manifestRel -replace '/', '\')
$sumsPath = Join-Path $bundle ($sumsRel -replace '/', '\')
if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) { Write-Host "RESULT: FAIL manifest missing: $manifestPath"; exit 2 }
if (-not (Test-Path -LiteralPath $sumsPath -PathType Leaf)) { Write-Host "RESULT: FAIL checksum file missing: $sumsPath"; exit 2 }

try {
    $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
} catch {
    Write-Host "RESULT: FAIL manifest is not valid JSON: $($_.Exception.Message)"
    exit 2
}
$entries = @($manifest.files)
if ($entries.Count -eq 0) { Write-Host "RESULT: FAIL manifest contains no files"; exit 2 }
if ([string]$manifest.baseline -ne "c5b0e8f8e1340c50ba5078faa651e10ba7f6265d") {
    Add-Failure "manifest baseline mismatch: $($manifest.baseline)"
}
if ($null -ne $manifest.bundle_file_count -and [int]$manifest.bundle_file_count -ne $entries.Count) {
    Add-Failure "manifest bundle_file_count mismatch: declared=$($manifest.bundle_file_count) actual_entries=$($entries.Count)"
}
if ($ReportPath -and (Test-Path -LiteralPath ([System.IO.Path]::GetFullPath($ReportPath)))) {
    Write-Host "RESULT: FAIL report path already exists (refusing to overwrite evidence): $ReportPath"
    exit 2
}

function Test-ReparseSegments([string]$Root, [string]$Rel) {
    # Returns the first reparse-point segment under Root along Rel, or $null.
    $cur = $Root
    foreach ($seg in ($Rel -split '/')) {
        $cur = Join-Path $cur $seg
        if (Test-Path -LiteralPath $cur) {
            $attr = (Get-Item -LiteralPath $cur -Force).Attributes
            if ($attr -band [System.IO.FileAttributes]::ReparsePoint) { return $seg }
        }
    }
    return $null
}

# --- Optional copy into an empty destination (per-entry, source untouched) ---
$targetRoot = $bundle
if ($CopyTo) {
    $dest = [System.IO.Path]::GetFullPath($CopyTo)
    $bundleNorm = $bundle.TrimEnd('\') + '\'
    if ($dest.TrimEnd('\') -eq $bundle.TrimEnd('\') -or ($dest + '\').StartsWith($bundleNorm, [System.StringComparison]::OrdinalIgnoreCase)) {
        Write-Host "RESULT: FAIL destination is inside the source bundle (refusing to modify the frozen source): $dest"
        exit 2
    }
    if (Test-Path -LiteralPath $dest) {
        $kids = @(Get-ChildItem -LiteralPath $dest -Force)
        if ($kids.Count -gt 0) {
            Write-Host "RESULT: FAIL destination is not empty: $dest ($($kids.Count) items present); refusing to copy"
            exit 2
        }
    } else {
        New-Item -ItemType Directory -Force -Path $dest | Out-Null
    }
    foreach ($e in $entries) {
        $badSeg = Test-ReparseSegments $bundle ([string]$e.path)
        if ($badSeg) { Add-Failure "reparse point in source path $($e.path) at segment '$badSeg' (refusing to copy through it)"; continue }
        $src = Join-Path $bundle ($e.path -replace '/', '\')
        $dst = Join-Path $dest ($e.path -replace '/', '\')
        New-Item -ItemType Directory -Force -Path (Split-Path $dst -Parent) | Out-Null
        try { Copy-Item -LiteralPath $src -Destination $dst -ErrorAction Stop }
        catch { Add-Failure "copy failed for $($e.path): $($_.Exception.Message)" }
    }
    foreach ($meta in @($manifestRel, $sumsRel)) {
        $src = Join-Path $bundle ($meta -replace '/', '\')
        $dst = Join-Path $dest ($meta -replace '/', '\')
        New-Item -ItemType Directory -Force -Path (Split-Path $dst -Parent) | Out-Null
        try { Copy-Item -LiteralPath $src -Destination $dst -ErrorAction Stop }
        catch { Add-Failure "copy failed for meta file ${meta}: $($_.Exception.Message)" }
    }
    $targetRoot = $dest
}

function Test-Forbidden([string]$Rel) {
    $parts = $rel -split '/'
    foreach ($seg in $parts) {
        if ($seg -in @(".git", "target", "dist", "__pycache__", ".quand-cache", ".quand")) { return "forbidden directory segment '$seg'" }
    }
    $name = $parts[-1]
    if ($name -match '^\.env(\..+)?$') { return "env/credential file" }
    if ($name -match '^id_(rsa|ed25519|ecdsa|dsa)(\..+)?$') { return "private key file" }
    if ($name -match '\.(pem|key|p12|pfx|keystore|kdbx)$') { return "key/credential material extension" }
    if ($name -match '\.(zip|exe|dll|so|dylib|pdb|ilk|obj|o|a|lib|log|tmp|temp)$') { return "build/RC/log artifact extension" }
    return $null
}

# --- Manifest entry validation ---
$seen = @{}
foreach ($e in $entries) {
    $rel = [string]$e.path
    if ([string]::IsNullOrWhiteSpace($rel)) { Add-Failure "manifest entry with empty path"; continue }
    if ($rel -match '^[/\\]' -or $rel -match '^[A-Za-z]:' -or ($rel -split '/') -contains '..') {
        Add-Failure "unsafe manifest path: $rel"
        continue
    }
    $key = $rel.ToLowerInvariant()
    if ($seen.ContainsKey($key)) { Add-Failure "duplicate manifest path (case-insensitive): $rel" }
    $seen[$key] = $true
    if ([string]::IsNullOrWhiteSpace([string]$e.classification)) { Add-Failure "missing classification: $rel" }
    if ([string]$e.sha256 -notmatch '^[0-9a-fA-F]{64}$') { Add-Failure "invalid sha256 field: $rel" }
    if ([string]$e.size -notmatch '^\d+$') { Add-Failure "invalid size field: $rel" }
    $badSeg = Test-ReparseSegments $targetRoot $rel
    if ($badSeg) { Add-Failure "reparse point in target path ${rel} at segment '$badSeg'" }
    $forbid = Test-Forbidden $rel
    if ($forbid) { Add-Failure "forbidden manifest entry ${rel}: $forbid" }
    $full = Join-Path $targetRoot ($rel -replace '/', '\')
    if (-not (Test-Path -LiteralPath $full -PathType Leaf)) { Add-Failure "missing file: $rel"; continue }
    try {
        $item = Get-Item -LiteralPath $full -ErrorAction Stop
        if ($item.Length -ne [long]$e.size) { Add-Failure "size mismatch: $rel (manifest=$($e.size) actual=$($item.Length))" }
        $actual = (Get-FileHash -LiteralPath $full -Algorithm SHA256 -ErrorAction Stop).Hash
        if ($actual -ne ([string]$e.sha256).ToUpperInvariant()) { Add-Failure "sha256 mismatch: $rel (manifest=$($e.sha256) actual=$actual)" }
    } catch {
        Add-Failure "unreadable file: ${rel}: $($_.Exception.Message)"
    }
}

# --- Checksum file validation (covers every manifest entry + the manifest) ---
$sumsMap = @{}
foreach ($line in Get-Content -LiteralPath $sumsPath) {
    if ([string]::IsNullOrWhiteSpace($line)) { continue }
    if ($line -notmatch '^([0-9a-fA-F]{64})  (.+)$') { Add-Failure "malformed checksum line: $line"; continue }
    if ($sumsMap.ContainsKey($Matches[2])) { Add-Failure "duplicate checksum path: $($Matches[2])"; continue }
    $sumsMap[$Matches[2]] = $Matches[1].ToUpperInvariant()
}
foreach ($e in $entries) {
    $rel = [string]$e.path
    if (-not $sumsMap.ContainsKey($rel)) { Add-Failure "file absent from checksum list: $rel" }
    elseif ($sumsMap[$rel] -ne ([string]$e.sha256).ToUpperInvariant()) { Add-Failure "checksum list disagrees with manifest: $rel" }
}
if (-not $sumsMap.ContainsKey($manifestRel)) { Add-Failure "manifest itself absent from checksum list: $manifestRel" }

# --- Extra / forbidden files actually present in the target ---
$allowedMeta = @($manifestRel.ToLowerInvariant(), $sumsRel.ToLowerInvariant())
# Manual descent that never follows reparse points (junction/symlink loops and
# traversal outside the root are rejected, not recursed into).
$actualFiles = [System.Collections.Generic.List[object]]::new()
$dirStack = [System.Collections.Generic.Stack[string]]::new()
$dirStack.Push($targetRoot)
while ($dirStack.Count -gt 0) {
    $dir = $dirStack.Pop()
    try { $kids = @(Get-ChildItem -LiteralPath $dir -Force -ErrorAction Stop) }
    catch { Add-Failure "cannot enumerate directory: ${dir}: $($_.Exception.Message)"; continue }
    foreach ($k in $kids) {
        if ($k.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            Add-Failure "reparse point present (refusing to follow): $($k.FullName)"
            continue
        }
        if ($k.PSIsContainer) { $dirStack.Push($k.FullName) } else { $actualFiles.Add($k) }
    }
}
foreach ($f in $actualFiles) {
    $rel = $f.FullName.Substring($targetRoot.Length).TrimStart('\', '/') -replace '\\', '/'
    $forbid = Test-Forbidden $rel
    if ($forbid) { Add-Failure "forbidden file present: ${rel}: $forbid"; continue }
    if (-not $seen.ContainsKey($rel.ToLowerInvariant()) -and $rel.ToLowerInvariant() -notin $allowedMeta) {
        Add-Failure "unexpected extra file: $rel"
    }
}

$result = if ($failures.Count -eq 0) { "PASS" } else { "FAIL" }
$report = [ordered]@{
    result        = $result
    timestamp     = (Get-Date).ToString("o")
    bundle        = $bundle
    target        = $targetRoot
    copied        = [bool]$CopyTo
    manifest_entries = $entries.Count
    baseline      = [string]$manifest.baseline
    failures      = @($failures)
}
Write-Host "RESULT: $result bundle=$bundle target=$targetRoot entries=$($entries.Count) failures=$($failures.Count)"
foreach ($f in $failures) { Write-Host "FAIL: $f" }
if ($ReportPath) {
    $rp = [System.IO.Path]::GetFullPath($ReportPath)
    $rpParent = Split-Path $rp -Parent
    if ($rpParent -and -not (Test-Path -LiteralPath $rpParent)) {
        New-Item -ItemType Directory -Force -Path $rpParent | Out-Null
    }
    $report | ConvertTo-Json -Depth 4 | Set-Content -Encoding UTF8 -LiteralPath $rp
    Write-Host "report written: $rp"
}
if ($result -eq "PASS") { exit 0 } else { exit 1 }
