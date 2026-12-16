<#
.SYNOPSIS
  Verify a downloaded/built artifact against an expected SHA-256 (and
  optional expected size). Exit 0 = match, 1 = mismatch, 2 = usage/io.
  This checks integrity only; authenticity requires the signed-manifest
  verification in `quand trust verify`.
.EXAMPLE
  .\scripts\verify-artifact.ps1 -Artifact .\quand.exe -ExpectedSha256 ABC...
#>
param(
    [Parameter(Mandatory = $true)][string]$Artifact,
    [Parameter(Mandatory = $true)][string]$ExpectedSha256,
    [long]$ExpectedSize = -1
)
$ErrorActionPreference = "Stop"
if (-not (Test-Path -LiteralPath $Artifact)) {
    Write-Error "artifact not found: $Artifact"; exit 2
}
$item = Get-Item -LiteralPath $Artifact
if ($ExpectedSize -ge 0 -and $item.Length -ne $ExpectedSize) {
    Write-Error "size mismatch: expected $ExpectedSize, got $($item.Length)"; exit 1
}
$actual = (Get-FileHash -LiteralPath $Artifact -Algorithm SHA256).Hash
if ($actual -ne $ExpectedSha256.ToUpperInvariant()) {
    Write-Error "sha256 mismatch: expected $ExpectedSha256, got $actual"; exit 1
}
Write-Output "PASS sha256=$actual size=$($item.Length)"
exit 0
