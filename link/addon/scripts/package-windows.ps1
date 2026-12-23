# Build the Windows release files of Frame Audio Link. Run it on Windows, in a checkout:
#   .\scripts\package-windows.ps1
# Writes to dist\, each under a versioned and a fixed name with the same bytes:
#   frame-audio-link-setup-<version>-windows-x86_64.exe   the setup (link\setup), add-on inside
#   frame-audio-link-<version>-windows-x86_64.zip         the archive get-windows.ps1 downloads
# and their lines in dist\SHA256SUMS. Lines of other files in it are kept.
[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"

$crate = Split-Path $PSScriptRoot -Parent
$repo = Split-Path (Split-Path $crate -Parent) -Parent
$dist = Join-Path $crate "dist"
$setup = Join-Path (Split-Path $crate -Parent) "setup"

$manifest = Get-Content -Raw (Join-Path $crate "Cargo.toml")
if ($manifest -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw "No version in Cargo.toml" }
$version = $Matches[1]
if ((Get-Content -Raw (Join-Path $setup "Cargo.toml")) -notmatch '(?m)^version\s*=\s*"([^"]+)"' -or $Matches[1] -ne $version) {
    throw "link\setup and link\addon must have the same version."
}

# The add-on first: the setup embeds the program it finds in the add-on's target folder.
foreach ($folder in @($crate, $setup)) {
    Push-Location $folder
    try {
        # cargo reports progress on stderr. Windows PowerShell turns that into errors
        # when the output is redirected, so "Stop" is lifted for this one call.
        $ErrorActionPreference = "Continue"
        cargo build --release --locked
        $ErrorActionPreference = "Stop"
        if ($LASTEXITCODE -ne 0) { throw "The build in $folder failed." }
    } finally {
        Pop-Location
    }
}

$stage = Join-Path ([IO.Path]::GetTempPath()) ("frame-audio-link-stage-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $stage | Out-Null
try {
    Copy-Item (Join-Path $crate "target\release\frame-audio-link.exe") $stage
    Copy-Item (Join-Path $crate "scripts\install-windows.ps1") (Join-Path $stage "install.ps1")
    foreach ($notice in @("LICENSE", "NOTICE")) {
        $file = Join-Path $repo $notice
        if (Test-Path $file) { Copy-Item $file $stage }
    }
    # Scripts from a downloaded archive are blocked by the default execution policy. These
    # two start the installer with the policy lifted for that one run.
    Set-Content -Path (Join-Path $stage "install.cmd") -Encoding ascii -Value @(
        '@echo off',
        'powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*',
        'echo.',
        'pause'
    )
    Set-Content -Path (Join-Path $stage "uninstall.cmd") -Encoding ascii -Value @(
        '@echo off',
        'powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" -Uninstall %*',
        'echo.',
        'pause'
    )
    Set-Content -Path (Join-Path $stage "README.txt") -Encoding utf8 -Value @"
Frame Audio Link $version for Windows (x86_64)

The SteamVR add-on of Frame Audio Mixer. While SteamVR runs it gives this PC four
more microphones (B1-B4, the B outputs of the mixer on the Steam Frame) and four
outputs (PC1-PC4) that the mixer can take in as channels.

The easier way is Frame Audio Link Setup from the download page: a window where you
choose how many devices you get and what they are called.
https://frame-audio-mixer.marcus-universe.com/download.html

Install or update with this archive: double-click install.cmd. Windows asks once for
permission to create the sound devices.
Remove: double-click uninstall.cmd.

Needs Steam with its streaming audio drivers (Steam installs them the first time
Remote Play or wireless VR streaming is used) and Frame Audio Mixer 2.3 or newer
on the headset.

The devices are further instances of Steam's own two audio drivers. To use other
virtual cables instead, run install.cmd -NoDevices and name them in
%APPDATA%\frame-audio-link\config.json (mic_devices, output_devices).
"@

    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    $versioned = "frame-audio-link-$version-windows-x86_64.zip"
    $latest = "frame-audio-link-windows-x86_64.zip"
    $archive = Join-Path $dist $versioned
    if (Test-Path $archive) { Remove-Item $archive }
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $archive -CompressionLevel Optimal
    Copy-Item $archive (Join-Path $dist $latest) -Force

    # The website looks for the versioned setup and falls back to the fixed name.
    $setupVersioned = "frame-audio-link-setup-$version-windows-x86_64.exe"
    $setupLatest = "frame-audio-link-setup-windows-x86_64.exe"
    $setupExe = Join-Path $setup "target\release\frame-audio-link-setup.exe"
    foreach ($name in @($setupVersioned, $setupLatest)) { Copy-Item $setupExe (Join-Path $dist $name) -Force }

    # SHA256SUMS in the format of `sha256sum`: lower-case hash, two spaces, name. Lines of
    # other files (the Linux archive) stay.
    $files = @($versioned, $latest, $setupVersioned, $setupLatest)
    $sums = Join-Path $dist "SHA256SUMS"
    $kept = @()
    if (Test-Path $sums) {
        $kept = @(Get-Content $sums | Where-Object {
                $file = ($_ -split '\s+', 2)[1]
                $_ -and $file -and ($files -notcontains $file.TrimStart('*'))
            })
    }
    $lines = $kept + @($files | ForEach-Object {
            (Get-FileHash -Algorithm SHA256 (Join-Path $dist $_)).Hash.ToLowerInvariant() + "  $_"
        })
    # LF endings and no BOM, so `sha256sum -c` on Linux reads the same file.
    [IO.File]::WriteAllText($sums, (($lines -join "`n") + "`n"), (New-Object Text.UTF8Encoding $false))
    Write-Host "Wrote to ${dist}:"
    $files | ForEach-Object { Write-Host "  $_" }
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
