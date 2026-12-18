# SPDX-License-Identifier: GPL-3.0-or-later
# Makes VIctory-Suspect-v<version>.zip and SHA256SUMS.txt from a build-engine.ps1 folder, into
# dist\engine\v<version>\ (or -Folder: an earlier package of the same version stays). Third-party runtime files are taken from -RuntimeDlls and checked against
# pinned SHA-256s. Builds nothing and publishes nothing.
param(
    [Parameter(Mandatory)][string]$Artifact,
    # A folder with D3D12\D3D12Core.dll, SDL3.dll and fsr\ (see engine\packaging\licenses\THIRD-PARTY.txt).
    [Parameter(Mandatory)][string]$RuntimeDlls,
    [ValidatePattern('^[A-Za-z0-9.-]+$')][string]$Folder,
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$engine = Join-Path $repo 'engine'
$pinned = [ordered]@{
    'D3D12\D3D12Core.dll' = '70a6d47d335b4a15180544c01a35b84474522a369dc582d85fe057313a3aeaa0'
    'SDL3.dll' = '6cffcf8abea2d0368ac7685e1e9bdf02a4f8d02bc33f623801f5898de70c9aa1'
    # The upscaler of NVIDIA cards without DLSS (GTX 16) and of a PC without NVIDIA's DLSS files.
    'fsr\amd_fidelityfx_loader_dx12.dll' = 'e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb'
    'fsr\amd_fidelityfx_upscaler_dx12.dll' = 'aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace'
    # FSR frame generation (2x) on every card, NVIDIA's DLSS frame generation aside: same SDK build 4555.
    'fsr\amd_fidelityfx_framegeneration_dx12.dll' = 'e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6'
}
function Get-Sha256([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() }

$info = Get-Content -LiteralPath (Join-Path $Artifact 'build-info.json') -Raw | ConvertFrom-Json
$exe = Join-Path $Artifact 'victory-suspect.exe'
if ($info.project -ne 'victory-suspect') { throw 'Not a VIctory Suspect build' }
if ($info.sha256 -ne (Get-Sha256 $exe)) { throw 'victory-suspect.exe does not match its build-info.json' }
if ($info.dirty) {
    if ($info.version -notmatch '-') { throw 'A release is not packaged from a tree with uncommitted changes.' }
    Write-Warning 'Built from a tree with uncommitted changes.'
}
$out = Join-Path $repo "dist\engine\$(if ($Folder) { $Folder } else { "v$($info.version)" })"
$package = Join-Path $out 'package'
if (Test-Path -LiteralPath $package) {
    if (!$Force) { throw "$package exists (-Force makes it again)" }
    Remove-Item -LiteralPath $package -Recurse -Force
}
New-Item -ItemType Directory -Force $package | Out-Null
Copy-Item -LiteralPath $exe, (Join-Path $Artifact 'build-info.json') -Destination $package
Copy-Item -Recurse -LiteralPath (Join-Path $Artifact 'shader-replace') -Destination $package
foreach ($rel in $pinned.Keys) {
    $from = Join-Path $RuntimeDlls $rel
    if (!(Test-Path -LiteralPath $from -PathType Leaf)) { throw "Missing: $from" }
    $sha = Get-Sha256 $from
    if ($sha -ne $pinned[$rel]) { throw "$rel SHA-256 $sha is not the pinned $($pinned[$rel])" }
    $to = Join-Path $package $rel
    New-Item -ItemType Directory -Force (Split-Path -Parent $to) | Out-Null
    Copy-Item -LiteralPath $from -Destination $to
}
Copy-Item -LiteralPath (Join-Path $engine 'scripts\default-settings.ini'), (Join-Path $engine 'LICENSE'), (Join-Path $engine 'NOTICE.md') -Destination $package
Copy-Item -Recurse -LiteralPath (Join-Path $engine 'packaging\licenses') -Destination $package
# GPL-3.0, section 6: where the source of exactly this program is.
[IO.File]::WriteAllText((Join-Path $package 'SOURCE.txt'), @"
VIctory Suspect $($info.version), commit $($info.commit)$(if ($info.dirty) { ' (with local changes: a test build, not for distribution)' })
Licence: GPL-3.0-or-later (LICENSE, NOTICE.md).
Source: the engine folder of the VIctory Suspect repository at that commit. Whoever gives you this
program has to give you that source as well (GPL-3.0, section 6).
"@)
$files = @(Get-ChildItem -LiteralPath $package -Recurse -File)
$banned = $files | Where-Object { $_.Name -match '^(nvngx_|sl\.|d3d12SDKLayers|game_)|\.(pdb|log|dmp|rpf|ps1|cmd)$' }
if ($banned) { throw "Must not ship: $($banned.Name -join ', ')" }
foreach ($m in [regex]::Matches([IO.File]::ReadAllText((Join-Path $package 'licenses\THIRD-PARTY.txt')), '[A-Za-z0-9.-]+-(?:LICENSE|license|NOTICE|files)\.(?:txt|md)')) {
    if (!(Test-Path -LiteralPath (Join-Path $package "licenses\$($m.Value)"))) { throw "THIRD-PARTY.txt names $($m.Value), not in the package" }
}
$zip = Join-Path $out "VIctory-Suspect-v$($info.version).zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($package, $zip, [IO.Compression.CompressionLevel]::Optimal, $false)
$sha = Get-Sha256 $zip
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), "$sha  $(Split-Path -Leaf $zip)`n$($info.sha256)  victory-suspect.exe`n")
Write-Output "FILES=$($files.Count)"
Write-Output "ZIP=$zip"
Write-Output "SIZE=$((Get-Item -LiteralPath $zip).Length)"
Write-Output "SHA256=$sha"
