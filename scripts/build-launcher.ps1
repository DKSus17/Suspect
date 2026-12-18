# SPDX-License-Identifier: GPL-3.0-or-later
# Builds VIctory-Suspect-Launcher.exe into dist\launcher\v<version>\ with SHA256SUMS.txt. Needs only
# cargo (the window's files are plain HTML, CSS and JavaScript, built into the program). -Label names
# another folder than the version's, so that a released one stays as it is. build-info.json says which
# commit it is. The mod menu of build-menu.ps1 (dist\menu) goes inside the program; -NoMenu leaves it out.
param([ValidatePattern('^[A-Za-z0-9.-]*$')][string]$Label, [switch]$NoMenu)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$src = Join-Path $repo 'launcher\src-tauri'
$version = ([regex]::Match([IO.File]::ReadAllText((Join-Path $src 'Cargo.toml')), '(?m)^version = "([^"]+)"')).Groups[1].Value
$commit = (& git -C $repo rev-parse --short=8 HEAD).Trim()
$dirty = [bool]@(& git -C $repo status --porcelain -- launcher scripts).Count
$home_ = [Environment]::GetFolderPath('UserProfile')
$menu = $null
if (-not $NoMenu) {
    $made = Join-Path $repo 'dist\menu\build-info.json'
    if (-not (Test-Path -LiteralPath $made)) { throw 'the mod menu is not built: scripts\build-menu.ps1, or -NoMenu' }
    $menu = Get-Content -LiteralPath $made -Raw | ConvertFrom-Json
    $menuZip = Join-Path $repo "dist\menu\$($menu.zip)"
    if ((Get-FileHash -LiteralPath $menuZip -Algorithm SHA256).Hash -ne $menu.sha256) { throw "$menuZip is not the one build-menu.ps1 made" }
}
$saved = @{ T = $env:CARGO_TARGET_DIR; F = $env:CARGO_ENCODED_RUSTFLAGS; R = $env:RUSTFLAGS; M = $env:SUSPECT_MENU_ZIP }
$target = Join-Path $repo 'target\launcher'
Push-Location $src
try {
    $env:CARGO_TARGET_DIR = $target
    $env:RUSTFLAGS = $null
    $env:SUSPECT_MENU_ZIP = if ($menu) { $menuZip } else { $null }
    $env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$repo=/source", "--remap-path-prefix=$(Join-Path $home_ '.cargo')=/cargo", "--remap-path-prefix=$(Join-Path $home_ '.rustup')=/rustup") -join [char]0x1f
    # `custom-protocol` is what `tauri build` adds: the window's files from inside the program.
    & cargo build --release --locked --features tauri/custom-protocol
    if ($LASTEXITCODE) { throw "cargo build failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
    $env:CARGO_TARGET_DIR = $saved.T; $env:CARGO_ENCODED_RUSTFLAGS = $saved.F; $env:RUSTFLAGS = $saved.R; $env:SUSPECT_MENU_ZIP = $saved.M
}
$out = Join-Path $repo "dist\launcher\$(if ($Label) { $Label } else { "v$version" })"
New-Item -ItemType Directory -Force $out | Out-Null
$exe = Join-Path $out 'VIctory-Suspect-Launcher.exe'
Copy-Item -LiteralPath (Join-Path $target 'release\victory-suspect-launcher.exe') -Destination $exe -Force
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), "$sha  VIctory-Suspect-Launcher.exe`n")
$info = [ordered]@{ project = 'victory-suspect-launcher'; version = $version; commit = $commit; dirty = $dirty; sha256 = $sha; menu = if ($menu) { $menu.version } else { '' }; menu_sha256 = if ($menu) { $menu.sha256 } else { '' }; built = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }
[IO.File]::WriteAllText((Join-Path $out 'build-info.json'), ($info | ConvertTo-Json))
Write-Output "LAUNCHER=$exe"
Write-Output "SHA256=$sha"
