# SPDX-License-Identifier: GPL-3.0-or-later
# Makes VIctory-Suspect-v<version>.zip and SHA256SUMS.txt from a build-engine.ps1 folder, into
# dist\engine\v<version>\ (or -Folder: an earlier package of the same version stays; or -OutDirectory, any
# other folder). Third-party runtime files are taken from -RuntimeDlls and checked against pinned SHA-256s.
# The mod menu of build-menu.ps1 goes in as mods\BogdyMenu-<version>-suspect.zip with its .sha256 beside it,
# as VIctory Bogdy's packages bring it: the engine does not load it, the launcher puts it in place while it is
# on. Its licences go to licenses\mod-menu. -NoMenu leaves it out. Builds nothing and publishes nothing.
param(
    [Parameter(Mandatory)][string]$Artifact,
    # A folder with D3D12\D3D12Core.dll, SDL3.dll and fsr\ (see engine\packaging\licenses\THIRD-PARTY.txt).
    [Parameter(Mandatory)][string]$RuntimeDlls,
    [ValidatePattern('^[A-Za-z0-9.-]+$')][string]$Folder,
    # Where the package goes instead of dist\engine\<folder>, such as a test folder outside the repository.
    [string]$OutDirectory,
    # The mod menu's ZIP and the build-info.json that build-menu.ps1 wrote with it.
    [string]$MenuZip = (Join-Path (Split-Path -Parent $PSScriptRoot) 'dist\menu\BogdyMenu-1.0.0-suspect.zip'),
    [string]$MenuInfo = (Join-Path (Split-Path -Parent $PSScriptRoot) 'dist\menu\build-info.json'),
    [switch]$NoMenu,
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName System.IO.Compression.FileSystem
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
function Get-EntrySha256($Entry) {
    $s = $Entry.Open()
    try { [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($s)).ToLowerInvariant() } finally { $s.Dispose() }
}

$info = Get-Content -LiteralPath (Join-Path $Artifact 'build-info.json') -Raw | ConvertFrom-Json
$exe = Join-Path $Artifact 'victory-suspect.exe'
if ($info.project -ne 'victory-suspect') { throw 'Not a VIctory Suspect build' }
if ($info.sha256 -ne (Get-Sha256 $exe)) { throw 'victory-suspect.exe does not match its build-info.json' }
if ($info.dirty) {
    if ($info.version -notmatch '-') { throw 'A release is not packaged from a tree with uncommitted changes.' }
    Write-Warning 'Built from a tree with uncommitted changes.'
}

# The mod menu: the very ZIP build-menu.ps1 made, as the launcher takes it (launcher\src-tauri\src\mods.rs): its
# two libraries at the root, and every name inside the folder it is unpacked to.
$menu = $null
if (!$NoMenu) {
    # Full paths: .NET reads the ZIP, and it does not know PowerShell's current folder.
    $MenuZip, $MenuInfo = $MenuZip, $MenuInfo | ForEach-Object { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($_) }
    foreach ($f in $MenuZip, $MenuInfo) {
        if (!(Test-Path -LiteralPath $f -PathType Leaf)) { throw "Missing: $f (scripts\build-menu.ps1 makes it; -NoMenu leaves the menu out)" }
    }
    $menu = Get-Content -LiteralPath $MenuInfo -Raw | ConvertFrom-Json
    $menuName = Split-Path -Leaf $MenuZip
    if ($menu.project -ne 'bogdy-menu') { throw "$MenuInfo is not the build-info.json of a Bogdy Menu build" }
    if ($menuName -cnotmatch '^BogdyMenu-[A-Za-z0-9.-]+-suspect\.zip$' -or $menuName -cne $menu.zip -or $menuName -cne "BogdyMenu-$($menu.version).zip") {
        throw "$menuName is not the ZIP $MenuInfo names ($($menu.zip))"
    }
    if ((Get-Sha256 $MenuZip) -ne $menu.sha256) { throw "$MenuZip does not match $MenuInfo" }
    $inside = [IO.Compression.ZipFile]::OpenRead($MenuZip)
    try {
        $bad = @($inside.Entries | Where-Object { $_.FullName -eq '' -or $_.FullName -match '(^|[\\/])\.\.([\\/]|$)|^[\\/]|:' })
        if ($bad) { throw "Names outside the folder in $menuName`: $($bad.FullName -join ', ')" }
        foreach ($lib in @(@('BogdyMenu.asi', $menu.asi_sha256), @('ViceHook.dll', $menu.vicehook_sha256))) {
            $e = $inside.GetEntry($lib[0])
            if (!$e) { throw "$menuName has no $($lib[0]) at its root" }
            if ((Get-EntrySha256 $e) -ne $lib[1]) { throw "The $($lib[0]) in $menuName is not the one $MenuInfo names" }
        }
        $menuLicences = @($inside.Entries | Where-Object { $_.FullName -cmatch '^BogdyMenu/licenses/[^\\/]+$' })
        if (!$menuLicences) { throw "$menuName has no licences (BogdyMenu/licenses)" }
    } finally { $inside.Dispose() }
}

if ($OutDirectory -and $Folder) { throw '-Folder and -OutDirectory both name the folder: give one' }
$out = if ($OutDirectory) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDirectory) } else { Join-Path $repo "dist\engine\$(if ($Folder) { $Folder } else { "v$($info.version)" })" }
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
$thirdParty = Join-Path $package 'licenses\THIRD-PARTY.txt'
if ($menu) {
    # The ZIP as it is, its SHA-256 beside it (`<sha256>  <name>`, what the launcher checks), its licences.
    $mods = New-Item -ItemType Directory (Join-Path $package 'mods')
    Copy-Item -LiteralPath $MenuZip -Destination $mods.FullName
    [IO.File]::WriteAllText((Join-Path $mods.FullName "$menuName.sha256"), "$($menu.sha256)  $menuName`n")
    $to = New-Item -ItemType Directory (Join-Path $package 'licenses\mod-menu')
    $inside = [IO.Compression.ZipFile]::OpenRead($MenuZip)
    try {
        foreach ($e in $inside.Entries | Where-Object { $_.FullName -cmatch '^BogdyMenu/licenses/[^\\/]+$' }) {
            [IO.Compression.ZipFileExtensions]::ExtractToFile($e, (Join-Path $to.FullName $e.Name))
        }
    } finally { $inside.Dispose() }
    # What the menu is, for package-release.ps1 and for whoever checks the package.
    $infoFile = Join-Path $package 'build-info.json'
    $all = Get-Content -LiteralPath $infoFile -Raw | ConvertFrom-Json -AsHashtable -DateKind String
    $added = [ordered]@{
        menu = $menu.version; menu_commit = $menu.commit; menu_zip = "mods/$menuName"; menu_sha256 = $menu.sha256
        asi_sha256 = $menu.asi_sha256; vicehook_sha256 = $menu.vicehook_sha256; menu_source = $menu.source; menu_source_sha256 = $menu.source_sha256
    }
    foreach ($k in $added.Keys) {
        if ($all.Contains($k)) { throw "The engine's build-info.json already has $k" }
        $all[$k] = $added[$k]
    }
    [IO.File]::WriteAllText($infoFile, ($all | ConvertTo-Json))
} else {
    # A package without the menu does not name it among its files.
    $text = [IO.File]::ReadAllText($thirdParty)
    $cut = [regex]::Replace($text, '(?m)^Bogdy Menu [^\r\n]*\r?\n(?:  [^\r\n]*\r?\n)*\r?\n', '')
    if ($cut -eq $text -or $cut -match 'mod-menu\\|BogdyMenu') { throw 'THIRD-PARTY.txt: the mod menu paragraph was not found' }
    [IO.File]::WriteAllText($thirdParty, $cut)
}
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
# The engine loads every .asi and .dll of its mods folder: nothing but the menu's ZIP and its .sha256 goes there.
$inMods = @($files | Where-Object { $_.FullName.StartsWith((Join-Path $package 'mods\'), [StringComparison]::OrdinalIgnoreCase) })
$loose = @($inMods | Where-Object { !$menu -or ($_.Name -cne $menuName -and $_.Name -cne "$menuName.sha256") -or $_.DirectoryName -ne (Join-Path $package 'mods') })
if ($loose -or ($menu -and $inMods.Count -ne 2)) { throw "Must not be in mods: $(($loose | ForEach-Object Name) -join ', ')" }
$thirdPartyText = [IO.File]::ReadAllText($thirdParty)
foreach ($m in [regex]::Matches($thirdPartyText, 'mod-menu\\[A-Za-z0-9.-]+\.(?:txt|md)|[A-Za-z0-9.-]+-(?:LICENSE|license|NOTICE|files)\.(?:txt|md)')) {
    if (!(Test-Path -LiteralPath (Join-Path $package "licenses\$($m.Value)") -PathType Leaf)) { throw "THIRD-PARTY.txt names $($m.Value), not in the package" }
}
if ($menu -and !$thirdPartyText.Contains("mods\$menuName")) { throw "THIRD-PARTY.txt does not name mods\$menuName" }
$zip = Join-Path $out "VIctory-Suspect-v$($info.version).zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
[IO.Compression.ZipFile]::CreateFromDirectory($package, $zip, [IO.Compression.CompressionLevel]::Optimal, $false)
$sha = Get-Sha256 $zip
$sums = "$sha  $(Split-Path -Leaf $zip)`n$($info.sha256)  victory-suspect.exe`n"
if ($menu) { $sums += "$($menu.sha256)  mods/$menuName`n" }
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), $sums)
Write-Output "FILES=$($files.Count)"
Write-Output "ZIP=$zip"
Write-Output "SIZE=$((Get-Item -LiteralPath $zip).Length)"
Write-Output "SHA256=$sha"
if ($menu) { Write-Output "MENU=mods/$menuName $($menu.sha256)" }
