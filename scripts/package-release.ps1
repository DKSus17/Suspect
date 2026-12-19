# SPDX-License-Identifier: GPL-3.0-or-later
# The files of a release page: the launcher, the engine's ZIP as it was packaged (the launcher downloads it
# from that page), the guide in Spanish and English, the licences, the source of those very programs and of
# the mod menu in the engine package (GPL-3.0, section 6), and their SHA-256. Nothing of NVIDIA nor of the
# game. It publishes nothing: it writes dist\<folder>\<name>.
param(
    # dist\engine\v<version>, as package-engine.ps1 leaves it.
    [Parameter(Mandatory)][string]$Engine,
    # The folder build-launcher.ps1 wrote.
    [Parameter(Mandatory)][string]$Launcher,
    # The folder build-menu.ps1 wrote (dist\menu by default): the source of the engine package's mod menu.
    [string]$MenuFolder,
    # The folder with LEEME.txt and README.txt.
    [Parameter(Mandatory)][string]$Guide,
    # Licences of the libraries compiled into the two programs (crate-licenses.py writes them).
    [Parameter(Mandatory)][string]$Licenses,
    # The commit whose source goes with them. The programs may come from earlier ones, as long as
    # nothing they are built from has changed since.
    [string]$Commit = 'HEAD',
    [ValidatePattern('^[A-Za-z0-9.-]+$')][string]$Folder = 'release',
    [Parameter(Mandatory)][ValidatePattern('^[A-Za-z0-9.-]+$')][string]$Name,
    # A beta for testers: they add the engine's ZIP by hand (Versions > Add local ZIP), so the
    # launcher's engine-release.json may still name the last release.
    [switch]$Tester,
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$out = Join-Path $repo "dist\$Folder\$Name"
if (Test-Path -LiteralPath $out) {
    if (!$Force) { throw "$out is already there (-Force makes it again)" }
    Remove-Item -LiteralPath $out -Recurse -Force
}

$Commit = (& git -C $repo rev-parse --verify --short=8 "$Commit^{commit}").Trim()
if ($LASTEXITCODE) { throw 'No such commit' }
$info = Get-Content -LiteralPath (Join-Path $Engine 'package\build-info.json') -Raw | ConvertFrom-Json
$launcherInfo = Get-Content -LiteralPath (Join-Path $Launcher 'build-info.json') -Raw | ConvertFrom-Json
# The source given is the source of these programs: only texts may differ from what each was built from.
foreach ($part in @(
        @{ Name = 'engine'; Info = $info; Paths = 'engine', 'scripts/build-engine.ps1', ':(exclude,glob)engine/**/*.md', ':(exclude)engine/packaging/licenses' }
        @{ Name = 'launcher'; Info = $launcherInfo; Paths = 'launcher', 'scripts/build-launcher.ps1', ':(exclude)launcher/ui-preview' })) {
    if ($part.Info.dirty) { throw "The $($part.Name) was built from uncommitted changes: its source cannot be given" }
    & git -C $repo diff --quiet $part.Info.commit $Commit -- @($part.Paths)
    if ($LASTEXITCODE) { throw "The $($part.Name)'s source at $Commit is not the one it was built from ($($part.Info.commit))" }
}

# The engine the launcher downloads is this one.
$wanted = & git -C $repo show "$($launcherInfo.commit):launcher/src-tauri/engine-release.json" | ConvertFrom-Json
$engineZip = Join-Path $Engine "VIctory-Suspect-v$($info.version).zip"
if (!$Tester -and ($wanted.sha256 -ne (Get-FileHash -LiteralPath $engineZip -Algorithm SHA256).Hash -or $wanted.size -ne (Get-Item -LiteralPath $engineZip).Length -or (Split-Path -Leaf $wanted.url) -ne (Split-Path -Leaf $engineZip))) {
    throw 'The launcher downloads another engine (launcher\src-tauri\engine-release.json)'
}

# The mod menu comes in the engine package (package-engine.ps1), not inside the launcher. If the package has it,
# its licences come with the engine's (licenses\mod-menu) and its source goes along.
if ($launcherInfo.PSObject.Properties['menu_sha256'] -and $launcherInfo.menu_sha256) {
    throw 'This launcher has the mod menu inside it: the menu goes in the engine package now (package-engine.ps1)'
}
$menu = $null
if ($info.PSObject.Properties['menu_sha256'] -and $info.menu_sha256) {
    $menu = $info
    $menuDir = if ($MenuFolder) { $MenuFolder } else { Join-Path $repo 'dist\menu' }
    $inPackage = Join-Path $Engine "package\$($menu.menu_zip)"
    if ((Get-FileHash -LiteralPath $inPackage -Algorithm SHA256).Hash -ne $menu.menu_sha256) { throw "$inPackage is not the mod menu its build-info.json names" }
    if ((Get-FileHash -LiteralPath (Join-Path $menuDir $menu.menu_source) -Algorithm SHA256).Hash -ne $menu.menu_source_sha256) {
        throw "$($menu.menu_source) in $menuDir is not the source of the mod menu in the engine package"
    }
    if (!(Get-ChildItem -LiteralPath (Join-Path $Engine 'package\licenses\mod-menu') -File -ErrorAction SilentlyContinue)) { throw 'The engine package has the mod menu without its licences' }
}

# Each part is what its own SHA256SUMS.txt says.
function Copy-Checked([string]$Folder, [string]$File, [string]$To) {
    $line = Get-Content -LiteralPath (Join-Path $Folder 'SHA256SUMS.txt') | Where-Object { $_ -match "^([0-9a-f]{64})  $([regex]::Escape($File))$" }
    if (!$line) { throw "$File is not in the SHA256SUMS.txt of $Folder" }
    $from = Join-Path $Folder $File
    if ((Get-FileHash -LiteralPath $from -Algorithm SHA256).Hash -ne $line.Substring(0, 64)) { throw "$from is not the file that was built" }
    Copy-Item -LiteralPath $from -Destination $To
}

$stage = Join-Path ([IO.Path]::GetTempPath()) "suspect-release-$([guid]::NewGuid())"
$root = Join-Path $stage $Name
$texts = Join-Path $stage 'texts'
New-Item -ItemType Directory -Force $root, (Join-Path $texts 'licenses'), $out | Out-Null
try {
    Copy-Checked $Launcher 'VIctory-Suspect-Launcher.exe' $root
    Copy-Checked $Engine "VIctory-Suspect-v$($info.version).zip" $root
    # With a byte order mark and CRLF: any Notepad shows the accents and the lines.
    foreach ($f in 'LEEME.txt', 'README.txt') {
        $text = [IO.File]::ReadAllText((Join-Path $Guide $f)) -replace "`r?`n", "`r`n"
        [IO.File]::WriteAllText((Join-Path $root $f), $text, [Text.UTF8Encoding]::new($true))
    }
    Copy-Item -LiteralPath (Join-Path $repo 'LICENSE') -Destination (Join-Path $texts 'LICENSE.txt')
    Copy-Item -LiteralPath (Join-Path $Engine 'package\NOTICE.md') -Destination $texts
    Copy-Item -Path (Join-Path $Licenses '*') -Destination (Join-Path $texts 'licenses') -Recurse
    Copy-Item -Path (Join-Path $Engine 'package\licenses\*') -Destination (Join-Path $texts 'licenses') -Recurse
    Copy-Item -LiteralPath (Join-Path $repo 'launcher\NOTICE.md') -Destination (Join-Path $texts 'licenses\LAUNCHER-NOTICE.md')
    $about = "$Name-source.zip is the source of both programs (commit $Commit).", "victory-suspect.exe was built from $($info.commit) and the launcher from $($launcherInfo.commit); what they are built from is the same.", 'How to build them: README.md inside it.'
    if ($menu) {
        # Its licences came with the engine package's, in licenses\mod-menu.
        if (!(Get-ChildItem -LiteralPath (Join-Path $texts 'licenses\mod-menu') -File -ErrorAction SilentlyContinue)) { throw 'The mod menu has no licences' }
        Copy-Item -LiteralPath (Join-Path $menuDir $menu.menu_source) -Destination $root
        $about += "$($menu.menu_source) is the source of the mod menu in the engine package (Bogdy Menu, commit $($menu.menu_commit), with menu\suspect.patch)."
    }
    $source = Join-Path $root "$Name-source.zip"
    & git -C $repo archive --format=zip "--prefix=$Name-source/" -o $source $Commit
    if ($LASTEXITCODE) { throw "git archive failed ($LASTEXITCODE)" }
    [IO.File]::WriteAllText((Join-Path $texts 'SOURCE.txt'), ($about -join "`r`n") + "`r`n")

    [IO.Compression.ZipFile]::CreateFromDirectory($texts, (Join-Path $root "$Name-licenses.zip"), [IO.Compression.CompressionLevel]::Optimal, $false)

    $sums = Get-ChildItem -LiteralPath $root -File | Sort-Object Name | ForEach-Object {
        "$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant())  $($_.Name)"
    }
    [IO.File]::WriteAllText((Join-Path $root 'SHA256SUMS.txt'), ($sums -join "`n") + "`n")
    Copy-Item -Path (Join-Path $root '*') -Destination $out
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
Write-Output "FOLDER=$out"
$sums
