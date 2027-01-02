# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-windows-installer
# Builds the unsigned installer with Inno Setup from the staged package folder.
#   build-installer.ps1 -Product raul -Version 0.1.0 -Stage dist\raul-0.1.0-windows-x86_64 -Out dist
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('raul', 'nvengine')][string]$Product,
    [Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9._-]+$')][string]$Version,
    [Parameter(Mandatory)][string]$Stage,
    [Parameter(Mandatory)][string]$Out
)
$ErrorActionPreference = 'Stop'
$iscc = @(
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source,
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup (ISCC.exe) is not installed.' }
# X.Y.Z becomes X.Y.Z.0 for the file's version resource; any other version text stays 0.0.0.0 there.
$numeric = '0.0.0.0'
if ($Version -match '^(\d+)\.(\d+)\.(\d+)$') { $numeric = '{0}.{1}.{2}.0' -f [int]$Matches[1], [int]$Matches[2], [int]$Matches[3] }
$stageFull = (Resolve-Path -LiteralPath $Stage).Path
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$outFull = (Resolve-Path -LiteralPath $Out).Path
& $iscc "/DProduct=$Product" "/DVersion=$Version" "/DVersionNumeric=$numeric" "/DStage=$stageFull" "/DOutputDir=$outFull" (Join-Path $PSScriptRoot 'raul.iss')
if ($LASTEXITCODE) { throw 'ISCC failed.' }
$setup = Join-Path $outFull "$Product-$Version-windows-x86_64.exe"
if (-not (Test-Path -LiteralPath $setup)) { throw "the installer was not written: $setup" }
Write-Host "$setup $((Get-Item -LiteralPath $setup).Length) bytes"
