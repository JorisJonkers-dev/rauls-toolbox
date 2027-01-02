# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-smoke-test
# The smoke test of the Windows packages as a person gets them: the checksum list is made
# and checked, the zip is unpacked into an empty folder and its programs run, the installer
# installs silently into a folder and its programs run, and the uninstaller removes them.
# The installer and the uninstaller have a window: Start-Process -Wait -PassThru gives the
# real ExitCode, where $LASTEXITCODE says nothing. Inno Setup's uninstaller starts a copy of
# itself and ends, so after it we wait until the folder is empty, at most a minute.
#   install-test.ps1 -Product <raul|nvengine> -Version <text> -Packages <folder with zip+exe>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('raul', 'nvengine')][string]$Product,
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Packages
)
$ErrorActionPreference = 'Stop'
$base = "$Product-$Version-windows-x86_64"
Set-Location $Packages

# Prints the log of the installer when a step fails, so the next trial explains itself.
function Show-Log([string]$File) {
    if (Test-Path -LiteralPath $File) {
        Write-Host "--- $File ---"
        Get-Content -LiteralPath $File | Write-Host
        Write-Host "--- end of $File ---"
    } else {
        Write-Host "no log at $File"
    }
}

# The checksum list names every file that goes to the release: the zip and the installer. It is
# written with line feeds alone, for the publish job reads it on Linux.
node "$env:GITHUB_WORKSPACE\.github\scripts\packaging-sums.js" SHA256SUMS-windows "$base.zip" "$base.exe"
if ($LASTEXITCODE) { throw 'the checksum list was not written' }

# The names in the zip have forward slashes and begin with the folder of the package.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath "$base.zip").Path)
try {
    $bad = @($zip.Entries | Where-Object { $_.FullName.Contains('\') -or -not $_.FullName.StartsWith("$base/") })
} finally {
    $zip.Dispose()
}
if ($bad) { throw "the zip holds names that are no path of the package: $($bad.FullName -join ', ')" }

# Unpack the zip into an empty folder and run what is in it.
$unpacked = Join-Path $env:RUNNER_TEMP 'unpacked'
New-Item -ItemType Directory -Force -Path $unpacked | Out-Null
Expand-Archive -LiteralPath "$base.zip" -DestinationPath $unpacked -Force
node "$env:GITHUB_WORKSPACE\.github\scripts\packaging-inventory.js" (Join-Path $unpacked $base)
if ($LASTEXITCODE) { throw 'the zip does not match its list of files' }
& "$env:GITHUB_WORKSPACE\.github\packaging\windows\smoke-test.ps1" `
    -Tree (Join-Path $unpacked $base) -Product $Product `
    -Version $Version -Work (Join-Path $env:RUNNER_TEMP 'smoke-work')

# Install silently into a folder, run the installed programs, uninstall again.
$prefix = Join-Path $env:RUNNER_TEMP 'installed'
$installLog = Join-Path $env:RUNNER_TEMP 'install.log'
$install = Start-Process -FilePath "$Packages\$base.exe" `
    -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/DIR=`"$prefix`"", "/LOG=`"$installLog`"" `
    -Wait -PassThru
if ($install.ExitCode -ne 0) {
    Show-Log $installLog
    throw "silent install failed: exit $($install.ExitCode)"
}
if (-not (Test-Path -LiteralPath $prefix)) {
    Show-Log $installLog
    throw "the installer exited 0 but $prefix does not exist"
}
# An installed copy is not updated by Raul: the installer leaves the list for the update out.
if (Test-Path -LiteralPath (Join-Path $prefix 'INSTALLED-FILES.sha256')) { throw 'the installer installed INSTALLED-FILES.sha256' }
& "$env:GITHUB_WORKSPACE\.github\packaging\windows\smoke-test.ps1" `
    -Tree $prefix -Product $Product `
    -Version $Version -Work (Join-Path $env:RUNNER_TEMP 'smoke-installed')
$uninstall = Get-ChildItem -Recurse -Filter 'unins*.exe' -LiteralPath $prefix |
    Select-Object -First 1 -ExpandProperty FullName
if (-not $uninstall) {
    Show-Log $installLog
    throw 'the installer wrote no uninstaller'
}
$uninstallLog = Join-Path $env:RUNNER_TEMP 'uninstall.log'
$null = Start-Process -FilePath $uninstall `
    -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$uninstallLog`"" `
    -Wait -PassThru
$deadline = (Get-Date).AddMinutes(1)
do {
    $left = if (Test-Path $prefix) { @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -File).Count } else { 0 }
    if ($left -eq 0) { break }
    if ((Get-Date) -gt $deadline) {
        Show-Log $uninstallLog
        throw "the uninstaller left $left file(s) after a minute"
    }
    Start-Sleep -Seconds 2
} while ($true)

# Install once without /DIR, as the wizard proposes it: with PrivilegesRequired=lowest the
# folder is {userpf}\{product}, below {localappdata}, which BadFolder allows.
$defaultLog = Join-Path $env:RUNNER_TEMP 'install-default.log'
$default = Start-Process -FilePath "$Packages\$base.exe" `
    -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$defaultLog`"" `
    -Wait -PassThru
if ($default.ExitCode -ne 0) {
    Show-Log $defaultLog
    throw "silent install without /DIR failed: exit $($default.ExitCode)"
}
$defaultPrefix = Join-Path $env:LOCALAPPDATA "Programs\$Product"
if (-not (Test-Path $defaultPrefix)) {
    Show-Log $defaultLog
    throw "the default install did not put files in $defaultPrefix"
}
& "$env:GITHUB_WORKSPACE\.github\packaging\windows\smoke-test.ps1" `
    -Tree $defaultPrefix -Product $Product `
    -Version $Version -Work (Join-Path $env:RUNNER_TEMP 'smoke-default')
$defaultUninstall = Get-ChildItem -Recurse -Filter 'unins*.exe' -LiteralPath $defaultPrefix |
    Select-Object -First 1 -ExpandProperty FullName
if (-not $defaultUninstall) {
    Show-Log $defaultLog
    throw 'the default install wrote no uninstaller'
}
$defaultUninstallLog = Join-Path $env:RUNNER_TEMP 'uninstall-default.log'
$null = Start-Process -FilePath $defaultUninstall `
    -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$defaultUninstallLog`"" `
    -Wait -PassThru
$deadline = (Get-Date).AddMinutes(1)
do {
    $left = if (Test-Path $defaultPrefix) { @(Get-ChildItem -LiteralPath $defaultPrefix -Recurse -Force -File).Count } else { 0 }
    if ($left -eq 0) { break }
    if ((Get-Date) -gt $deadline) {
        Show-Log $defaultUninstallLog
        throw "the default uninstaller left $left file(s) after a minute"
    }
    Start-Sleep -Seconds 2
} while ($true)

# A folder that is forbidden (AppData outside the per-user program folder) ends a silent install with
# an exit code that is not 0, and nothing is written there.
$forbidden = Join-Path $env:LOCALAPPDATA "forbidden-$Product"
$forbiddenLog = Join-Path $env:RUNNER_TEMP 'install-forbidden.log'
$refused = Start-Process -FilePath "$Packages\$base.exe" `
    -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/DIR=`"$forbidden`"", "/LOG=`"$forbiddenLog`"" `
    -Wait -PassThru
if ($refused.ExitCode -eq 0) {
    Show-Log $forbiddenLog
    throw "the installer accepted $forbidden"
}
if (Test-Path -LiteralPath $forbidden) {
    Show-Log $forbiddenLog
    throw "the installer refused $forbidden but wrote there"
}

Write-Host 'install test passed'
