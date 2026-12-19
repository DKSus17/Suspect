# SPDX-License-Identifier: GPL-3.0-or-later
# Builds victory-suspect.exe (the `suspect` profile: fat LTO, one code unit) into
# build\engine\<version>-<commit>-<time>\ with its SHA-256 and the build-info.json the launcher checks.
param(
    # x86-64-v3 (AVX2, BMI2, FMA): every Ryzen, and Intel since Haswell.
    [ValidateSet('generic', 'x86-64-v3')][string]$CpuTarget = 'x86-64-v3',
    [switch]$AllowDirty,
    # For build-engine-pgo.ps1: more rustc flags, Cargo features of the `bogdy` app, and a word for the folder name.
    [string[]]$ExtraRustFlags = @(),
    [string]$Features = '',
    [string]$Tag = ''
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$engine = Join-Path $repo 'engine'
$version = ([regex]::Match([IO.File]::ReadAllText((Join-Path $engine 'Cargo.toml')), '(?ms)^\[workspace\.package\].*?^version = "([^"]+)"')).Groups[1].Value
if (!$version) { throw 'No version in engine\Cargo.toml' }
$commit = (& git -C $repo rev-parse --short=8 HEAD).Trim()
$dirty = [bool]@(& git -C $repo status --porcelain -- engine scripts).Count
if ($dirty -and !$AllowDirty) { throw 'engine\ has uncommitted changes: commit them, or use -AllowDirty for a test build.' }
$suffix = if ($Tag) { "-$Tag" } else { '' }
$out = Join-Path $repo "build\engine\$version-$commit$suffix-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
New-Item -ItemType Directory -Force $out | Out-Null
$home_ = [Environment]::GetFolderPath('UserProfile')
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $home_ '.cargo' }
$rustHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $home_ '.rustup' }
# No folder of this PC in the program.
$flags = @('-C', "target-cpu=$CpuTarget", '-C', 'link-arg=/PDBALTPATH:victory-suspect.pdb',
    "--remap-path-prefix=$engine=/source/victory-suspect", "--remap-path-prefix=$cargoHome=/cargo", "--remap-path-prefix=$rustHome=/rustup") + $ExtraRustFlags
$saved = @{ T = $env:CARGO_TARGET_DIR; F = $env:CARGO_ENCODED_RUSTFLAGS; R = $env:RUSTFLAGS; S = $env:SUSPECT_SOURCE_ROOT; I = $env:SUSPECT_BUILD_ID }
$target = Join-Path $repo 'target\engine-release'
Push-Location $engine
try {
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
    $env:RUSTFLAGS = $null
    $env:SUSPECT_SOURCE_ROOT = '/source/victory-suspect/crates/bogdy-core'
    $env:SUSPECT_BUILD_ID = "$version-$commit"
    $cargoArgs = @('build', '--profile', 'suspect', '--locked', '-p', 'bogdy')
    if ($Features) { $cargoArgs += @('--features', $Features) }
    & cargo @cargoArgs 2>&1 | ForEach-Object { "$_" } | Tee-Object -FilePath (Join-Path $out 'build.log')
    if ($LASTEXITCODE) { throw "cargo build failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
    $env:CARGO_TARGET_DIR = $saved.T; $env:CARGO_ENCODED_RUSTFLAGS = $saved.F; $env:RUSTFLAGS = $saved.R; $env:SUSPECT_SOURCE_ROOT = $saved.S; $env:SUSPECT_BUILD_ID = $saved.I
}
$exe = Join-Path $out 'victory-suspect.exe'
Copy-Item -LiteralPath (Join-Path $target 'suspect\bogdy.exe') -Destination $exe
$pdb = Join-Path $target 'suspect\bogdy.pdb'
if (Test-Path -LiteralPath $pdb) { Copy-Item -LiteralPath $pdb -Destination (Join-Path $out 'victory-suspect.pdb') }
# build.rs writes the replacement shaders here whatever the target folder; the NVIDIA set only.
Copy-Item -Recurse -LiteralPath (Join-Path $engine 'target\shader-replace') -Destination (Join-Path $out 'shader-replace')
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$info = [ordered]@{ project = 'victory-suspect'; version = $version; commit = $commit; dirty = $dirty; cpuTarget = $CpuTarget; profile = 'suspect'; sha256 = $sha; built = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }
if ($Tag) { $info['tag'] = $Tag }
[IO.File]::WriteAllText((Join-Path $out 'build-info.json'), ($info | ConvertTo-Json))
Write-Output "BUILT=$out"
Write-Output "SHA256=$sha"
