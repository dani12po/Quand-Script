<#
.SYNOPSIS
  Validate a PROPOSED production root public key (format + fingerprint +
  duplicate check against the embedded PRODUCTION_ROOT_KEYS).
  This script NEVER generates keys and NEVER modifies trust.rs.
  Provisioning still requires explicit owner approval and a reviewed PR.
.EXAMPLE
  .\scripts\validate-public-key.ps1 -KeyId owner-root-2026 -PublicKeyHex <64 hex chars>
#>
param(
    [Parameter(Mandatory = $true)][string]$KeyId,
    [Parameter(Mandatory = $true)][string]$PublicKeyHex
)
$ErrorActionPreference = "Stop"
function Fail($m) { Write-Error $m; exit 1 }

if ($KeyId -notmatch '^[A-Za-z0-9._-]+$') { Fail "invalid key_id format" }
if ($PublicKeyHex -notmatch '^[0-9a-fA-F]{64}$') { Fail "public key must be exactly 64 hex chars (32 bytes)" }
$bytes = [byte[]]::new(32)
for ($i = 0; $i -lt 32; $i++) { $bytes[$i] = [Convert]::ToByte($PublicKeyHex.Substring($i * 2, 2), 16) }
if (($bytes | Where-Object { $_ -ne 0 }).Count -eq 0) { Fail "all-zero public key rejected" }

# duplicate check against embedded production roots in trust.rs
$trustRs = Join-Path (Split-Path -Parent $PSScriptRoot) "crates\quand\src\trust.rs"
$text = Get-Content -LiteralPath $trustRs -Raw
if ($text.Contains("`"$KeyId`"")) { Fail "key_id '$KeyId' already present in PRODUCTION_ROOT_KEYS" }
if ($text.ToLower().Contains($PublicKeyHex.ToLower())) { Fail "public key already present in PRODUCTION_ROOT_KEYS" }

$sha = [System.Security.Cryptography.SHA256]::Create()
$fingerprint = ([System.BitConverter]::ToString($sha.ComputeHash($bytes))).Replace('-', '')
Write-Output "PASS format valid"
Write-Output "key_id=$KeyId"
Write-Output "fingerprint_sha256=$fingerprint"
Write-Output "duplicate_check=clear (embedded roots in trust.rs)"
Write-Output "NOTE: validation only. Provisioning requires owner approval + reviewed PR; this script changed nothing."
exit 0
