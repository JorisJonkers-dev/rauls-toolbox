# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-smoke-test
# Smoke test of the programs of an unpacked package on a PC with no game: runs each program
# from the tree and checks that it starts (no missing runtime, no crash at load), parses its
# arguments and says the version of the release. Every file made here is empty or plain text
# made by this script. No game data is needed or read.
#
#   smoke-test.ps1 -Tree <unpacked package folder or install prefix> -Product <raul|nvengine> -Version <text> -Work <scratch folder>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Tree,
    [Parameter(Mandatory)][ValidateSet('raul', 'nvengine')][string]$Product,
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Work
)
$ErrorActionPreference = 'Stop'
$Tree = (Resolve-Path -LiteralPath $Tree).Path
New-Item -ItemType Directory -Force -Path $Work | Out-Null
$Work = (Resolve-Path -LiteralPath $Work).Path
$script:failures = @()

function Invoke-Program([string]$FilePath, [string[]]$Arguments) {
    $out = Join-Path $Work 'stdout.txt'
    $err = Join-Path $Work 'stderr.txt'
    $p = Start-Process -FilePath $FilePath -ArgumentList $Arguments -NoNewWindow -PassThru `
        -RedirectStandardOutput $out -RedirectStandardError $err
    if (-not $p.WaitForExit(120000)) { $p.Kill(); throw "$FilePath did not finish in 120 s" }
    [pscustomobject]@{ Code = $p.ExitCode; Out = (Get-Content -Raw -LiteralPath $out); Err = (Get-Content -Raw -LiteralPath $err) }
}
function Expect([string]$What, [bool]$Ok, $Result) {
    if ($Ok) { Write-Host "ok   $What" }
    else {
        Write-Host "FAIL $What (exit $($Result.Code))"
        Write-Host "     stdout: $($Result.Out)"
        Write-Host "     stderr: $($Result.Err)"
        $script:failures += $What
    }
}

# Every program of the tree: the .exe files that are not the uninstaller.
$programs = Get-ChildItem -LiteralPath $Tree -Filter '*.exe' -File |
    Where-Object { $_.Name -notlike 'unins*' }
if (-not $programs) { throw "no program found in $Tree" }

foreach ($program in $programs) {
    $name = $program.BaseName
    if ($name -eq 'nvengine') {
        $r = Invoke-Program $program.FullName @('describe')
        # describe prints JSON; the version appears as "engine_version": "<version>"
        # (serde_json pretty) or "engine_version":"<version>" (compact).
        Expect "$name describe says the version $Version" `
            ($r.Code -eq 0 -and $r.Out -match '"engine_version"' -and $r.Out -match [regex]::Escape("`"$Version`"")) $r
    } else {
        $r = Invoke-Program $program.FullName @('--version')
        Expect "$name --version says $Version" ($r.Code -eq 0 -and $r.Out -match [regex]::Escape($Version)) $r
        if ($env:RAUL_RELEASE_BUILD) {
            Expect "$name of a release is no development build" ($r.Out -notmatch 'development build') $r
        }
        if ($name -eq 'raul') {
            # `raul --version` is the plain number; `raul version` names a development build.
            $r = Invoke-Program $program.FullName @('version')
            Expect "$name version says $Version" ($r.Code -eq 0 -and $r.Out -match [regex]::Escape($Version)) $r
            if ($env:RAUL_RELEASE_BUILD) {
                Expect "$name of a release is no development build" ($r.Out -notmatch 'development build') $r
            }
        }
        $r = Invoke-Program $program.FullName @('--help')
        Expect "$name --help prints the usage and exits 0" ($r.Code -eq 0 -and $r.Out -match 'Usage|usage') $r
    }
}

if ($script:failures) { throw "smoke test failed: $($script:failures -join '; ')" }
Write-Host 'smoke test passed'
