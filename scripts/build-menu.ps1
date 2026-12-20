# SPDX-License-Identifier: GPL-3.0-or-later
# Builds the mod menu that the engine package brings: Bogdy Menu 1.0.0 (MIT) with menu\suspect.patch, which
# teaches it the name of this engine and lets it stay out without ViceHook.dll. Writes dist\menu\BogdyMenu-<version>.zip (what
# package-engine.ps1 puts in the engine package), its source and build-info.json.
#
#   -Source    a git clone of the menu that has the commit below
#   -ViceHook  ViceHook.dll of that release, checked against the SHA-256 the menu pins
param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][string]$ViceHook
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
# https://git.victorybogdy.com/victory-bogdy/bogdy-menu, "Bogdy Menu 1.0.0 (#7)"
$commit = '575d11f'
$hookSha = 'f9925ee7590e8d06f4d4e8a0e1ea7922a268b86b993008e852df206a63cd406b'
$patch = Join-Path $repo 'menu\suspect.patch'
$work = Join-Path $repo 'target\menu\build'
$out = Join-Path $repo 'dist\menu'

function Get-Sha([string]$file) { (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() }
function Write-Zip([string]$folder, [string]$zip) {
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Confirm:$false }
    [IO.Compression.ZipFile]::CreateFromDirectory($folder, $zip, [IO.Compression.CompressionLevel]::SmallestSize, $false)
}

if ((Get-Sha $ViceHook) -ne $hookSha) { throw "$ViceHook is not the ViceHook.dll this menu ships" }
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force -Confirm:$false }
$src = Join-Path $work 'src'
New-Item -ItemType Directory -Force $src, $out | Out-Null
$tar = Join-Path $work 'menu.tar'
& git -c core.autocrlf=false -C $Source archive --format=tar "--output=$tar" $commit
if ($LASTEXITCODE) { throw "git archive $commit failed" }
& "$env:SystemRoot\System32\tar.exe" -xf $tar -C $src
if ($LASTEXITCODE) { throw 'tar failed' }
Remove-Item -LiteralPath $tar -Confirm:$false
# Outside any repository for git: `git apply` leaves out files that the one above ignores.
$ceiling = $env:GIT_CEILING_DIRECTORIES
$env:GIT_CEILING_DIRECTORIES = $work
Push-Location $src
try { & git apply --ignore-whitespace --whitespace=nowarn $patch; if ($LASTEXITCODE) { throw 'menu\suspect.patch does not apply' } }
finally { Pop-Location; $env:GIT_CEILING_DIRECTORIES = $ceiling }
# The release menu includes the adapter and the matching call sites.
$menuSource = Join-Path $repo 'menu\source'
foreach ($file in 'src\main.cpp','src\locations.cpp','src\suspect_presence.cpp','SUSPECT-DISCORD.txt') {
    Copy-Item -LiteralPath (Join-Path $menuSource $file) -Destination (Join-Path $src $file) -Force
}
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $src 'src\version.h')), 'MENU_VERSION_STRING "([^"]+)"').Groups[1].Value
if ($version -notlike '*-suspect') { throw 'the patch did not change the version' }
$sourceZip = Join-Path $out "BogdyMenu-$version-source.zip"
Write-Zip $src $sourceZip

# cmd finds no program of the current folder with this one set.
$kept = $env:NoDefaultCurrentDirectoryInExePath
$env:NoDefaultCurrentDirectoryInExePath = $null
try {
    & cmd.exe /d /c "`"$(Join-Path $src 'build.bat')`" < nul"
    if ($LASTEXITCODE) { throw "build.bat failed ($LASTEXITCODE)" }
} finally { $env:NoDefaultCurrentDirectoryInExePath = $kept }

# The folder the engine loads, with the licences inside the menu's own data folder.
$pack = Join-Path $work 'pack'
$licenses = Join-Path $pack 'BogdyMenu\licenses'
New-Item -ItemType Directory -Force $pack | Out-Null
$asi = Join-Path $pack 'BogdyMenu.asi'
Copy-Item -LiteralPath (Join-Path $src 'build\BogdyMenu.asi') -Destination $asi
Copy-Item -LiteralPath $ViceHook -Destination (Join-Path $pack 'ViceHook.dll')
Copy-Item -LiteralPath (Join-Path $src 'data') -Destination (Join-Path $pack 'BogdyMenu') -Recurse
New-Item -ItemType Directory -Force $licenses | Out-Null
foreach ($l in @(
        @('LICENSE', 'BogdyMenu-LICENSE.txt'), @('NOTICE', 'BogdyMenu-NOTICE.txt'), @('sdk\vicehook\LICENSE', 'ViceHook-LICENSE.txt'),
        @('sdk\vicehook\NOTICE.md', 'ViceHook-NOTICE.md'), @('release\NOTICE-THIRD-PARTY.txt', 'NOTICE-THIRD-PARTY.txt'), @('release\THIRD-PARTY.txt', 'THIRD-PARTY.txt'))) {
    Copy-Item -LiteralPath (Join-Path $src $l[0]) -Destination (Join-Path $licenses $l[1])
}
[IO.File]::WriteAllText((Join-Path $licenses 'MODIFIED-BY-VICTORY-SUSPECT.txt'), @"
This Bogdy Menu is a modified build, made by VIctory Suspect from Bogdy Menu 1.0.0 (commit $commit of
https://git.victorybogdy.com/victory-bogdy/bogdy-menu). It is not ByBogdy's own build.

Changed: it knows victory-suspect.exe, so that its keys do not clash with the engine's; its version says
"suspect"; without ViceHook.dll it is left out instead of ending the game. It includes the optional Discord activity bridge. See menu/suspect.patch and menu/source/SUSPECT-DISCORD.txt.

Tell VIctory Suspect about problems with this build, not ByBogdy or the Kerosene authors.
"@.Replace("`r`n", "`n").Replace("`n", "`r`n"))
$zip = Join-Path $out "BogdyMenu-$version.zip"
Write-Zip $pack $zip
$info = [ordered]@{
    project = 'bogdy-menu'; version = $version; commit = $commit; patch_sha256 = Get-Sha $patch; zip = Split-Path -Leaf $zip; sha256 = Get-Sha $zip
    asi_sha256 = Get-Sha $asi; vicehook_sha256 = $hookSha; source = Split-Path -Leaf $sourceZip; source_sha256 = Get-Sha $sourceZip
}
[IO.File]::WriteAllText((Join-Path $out 'build-info.json'), ($info | ConvertTo-Json))
Write-Output "MENU=$zip"
Write-Output "SHA256=$($info.sha256)"
Write-Output "ASI=$($info.asi_sha256)"
