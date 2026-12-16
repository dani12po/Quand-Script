<#
.SYNOPSIS
  Layered artifact/attestation verification with explicit result classes:
    1. Artifact SHA-256 integrity (+ optional size)
    2. Attestation subject/digest binding (textual)
    3. Identity fields (repository/workflow/issuer) if expectations given
    4. Cryptographic provenance verification — ONLY via cosign when present
  Result codes: PASS_CRYPTOGRAPHICALLY_VERIFIED (cosign path only),
  PASS_DIGEST_ONLY, FAIL_DIGEST_MISMATCH, FAIL_INVALID_SIGNATURE,
  FAIL_IDENTITY_MISMATCH, BLOCKED_VERIFICATION_TOOL_UNAVAILABLE.
  Without cosign this script can never emit PASS_CRYPTOGRAPHICALLY_VERIFIED.
.EXAMPLE
  .\scripts\verify-attestation.ps1 -Artifact .\sdk.zip -ExpectedSha256 <hex> -AttestationFile .\attestation.json
  .\scripts\verify-attestation.ps1 -Artifact .\sdk.zip -ExpectedSha256 <hex> -AttestationFile .\attestation.json -RequireCryptographic
#>
param(
    [Parameter(Mandatory = $true)][string]$Artifact,
    [Parameter(Mandatory = $true)][string]$ExpectedSha256,
    [Parameter(Mandatory = $true)][string]$AttestationFile,
    [long]$ExpectedSize = -1,
    [string]$ExpectedRepository = "",
    [string]$ExpectedWorkflow = "",
    [string]$ExpectedIssuer = "",
    [switch]$RequireCryptographic
)
$ErrorActionPreference = "Stop"
function Fail([string]$Code, [string]$Msg) {
    Write-Output "RESULT: $Code"
    Write-Error $Msg
    exit 1
}

if (-not (Test-Path -LiteralPath $Artifact)) { Fail "FAIL_DIGEST_MISMATCH" "artifact not found: $Artifact" }
if (-not (Test-Path -LiteralPath $AttestationFile)) { Fail "FAIL_IDENTITY_MISMATCH" "missing attestation file: $AttestationFile" }
$item = Get-Item -LiteralPath $Artifact
if ($ExpectedSize -ge 0 -and $item.Length -ne $ExpectedSize) {
    Fail "FAIL_DIGEST_MISMATCH" "size mismatch: expected $ExpectedSize, got $($item.Length)"
}
$actual = (Get-FileHash -LiteralPath $Artifact -Algorithm SHA256).Hash
if ($actual -ne $ExpectedSha256.ToUpperInvariant()) {
    Fail "FAIL_DIGEST_MISMATCH" "digest mismatch: expected $ExpectedSha256, got $actual"
}
Write-Output "layer1_integrity=PASS digest=$actual size=$($item.Length)"

$att = Get-Content -LiteralPath $AttestationFile -Raw
$attJson = $null
try { $attJson = $att | ConvertFrom-Json } catch { Fail "FAIL_INVALID_SIGNATURE" "attestation is not parseable JSON" }
if ($att -notmatch [regex]::Escape($ExpectedSha256)) {
    Fail "FAIL_IDENTITY_MISMATCH" "attestation does not bind expected digest"
}
Write-Output "layer2_binding=PASS"

foreach ($pair in @(
    @("repository", $ExpectedRepository),
    @("workflow", $ExpectedWorkflow),
    @("issuer", $ExpectedIssuer)
)) {
    $label, $expected = $pair
    if ($expected -ne "") {
        if ($att -notmatch [regex]::Escape($expected)) {
            Fail "FAIL_IDENTITY_MISMATCH" "$label mismatch: expected '$expected' not found in attestation"
        }
        Write-Output "layer3_identity[$label]=PASS"
    } else {
        Write-Output "layer3_identity[$label]=UNCHECKED (no expectation supplied)"
    }
}

# Layer 4: cryptographic verification — only via cosign, never faked.
$cosign = Get-Command cosign -ErrorAction SilentlyContinue
if ($RequireCryptographic -and -not $cosign) {
    Fail "BLOCKED_VERIFICATION_TOOL_UNAVAILABLE" "cosign not found; cryptographic provenance verification cannot be performed"
}
if ($cosign -and $RequireCryptographic) {
    $output = & cosign verify-attestation --type slsaprovenance $Artifact 2>&1
    if ($LASTEXITCODE -ne 0) { Fail "FAIL_INVALID_SIGNATURE" "cosign verify-attestation failed: $output" }
    Write-Output "RESULT: PASS_CRYPTOGRAPHICALLY_VERIFIED"
    exit 0
}
Write-Output "layer4_cryptographic=BLOCKED_VERIFICATION_TOOL_UNAVAILABLE (cosign absent)"
Write-Output "RESULT: PASS_DIGEST_ONLY"
exit 0
