# SPDX-License-Identifier: GPL-3.0-or-later
# The files of a release page: the launcher, the engine's ZIP as it was packaged (the launcher downloads it
# from that page), the guide in Spanish and English, the licences, the source of those very programs
# (GPL-3.0, section 6), and their SHA-256. Nothing of the game; of NVIDIA only the SDK
# files that package-engine.ps1 put in the engine's ZIP. It publishes nothing: it writes dist\<folder>\<name>.
param(
    # dist\engine\v<version>, as package-engine.ps1 leaves it.
    [Parameter(Mandatory)][string]$Engine,
    # The folder build-launcher.ps1 wrote.
    [Parameter(Mandatory)][string]$Launcher,
    # The folder with LEEME.txt and README.txt.
    [Parameter(Mandatory)][string]$Guide,
    # Licences of the libraries compiled into the two programs (crate-licenses.py writes them).
    [Parameter(Mandatory)][string]$Licenses,
    # dist\native\v<version>, as build-native.ps1 leaves it: Suspect Native (Darner with our identity) with its source and papers.
    [string]$Native,
    # The commit whose source goes with them. The programs may come from earlier ones, as long as
    # nothing they are built from has changed since.
    [string]$Commit = 'HEAD',
    [ValidatePattern('^[A-Za-z0-9.-]+$')][string]$Folder = 'release',
    # Suspect-v<version> for a release: mantenimiento\preparar_github.py takes the folder only under that name.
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
# The settings codes of this version have to last.
& (Join-Path $PSScriptRoot 'check-share-table.ps1') -Commit $Commit
$info = Get-Content -LiteralPath (Join-Path $Engine 'package\build-info.json') -Raw | ConvertFrom-Json
$launcherInfo = Get-Content -LiteralPath (Join-Path $Launcher 'build-info.json') -Raw | ConvertFrom-Json
# The source given is the source of these programs: only texts may differ from what each was built from.
foreach ($part in @(
        @{ Name = 'engine'; Info = $info; Paths = 'engine', 'scripts/build-engine.ps1', ':(exclude,glob)engine/**/*.md', ':(exclude)engine/packaging/licenses' }
        @{ Name = 'launcher'; Info = $launcherInfo; Paths = 'launcher', 'engine/crates/suspect-settings-core', 'scripts/build-launcher.ps1', ':(exclude)launcher/ui-preview' })) {
    if ($part.Info.dirty) { throw "The $($part.Name) was built from uncommitted changes: its source cannot be given" }
    & git -C $repo diff --quiet $part.Info.commit $Commit -- @($part.Paths)
    if ($LASTEXITCODE) { throw "The $($part.Name)'s source at $Commit is not the one it was built from ($($part.Info.commit))" }
}

# The engine the launcher downloads is this one.
$wanted = & git -C $repo show "$($launcherInfo.commit):launcher/src-tauri/engine-release.json" | ConvertFrom-Json
$engineZip = Join-Path $Engine "Suspect-Classic-$($info.version).zip"
if (!$Tester -and ($wanted.sha256 -ne (Get-FileHash -LiteralPath $engineZip -Algorithm SHA256).Hash -or $wanted.size -ne (Get-Item -LiteralPath $engineZip).Length -or (Split-Path -Leaf $wanted.url) -ne (Split-Path -Leaf $engineZip))) {
    throw 'The launcher downloads another engine (launcher\src-tauri\engine-release.json)'
}

# And the Suspect Native it downloads is this one.
$nativeInfo = if ($Native) { Get-Content -LiteralPath (Join-Path $Native 'build-info.json') -Raw | ConvertFrom-Json }
# (Both ways: a launcher that names one is not packaged without it, which would leave its Install with nothing to fetch.)
$pinned = & git -C $repo show "$($launcherInfo.commit):launcher/src-tauri/native-release.json" | ConvertFrom-Json
$pins = $pinned -and $pinned.PSObject.Properties['sha256']
if (!$Tester -and ($pins -or $nativeInfo)) {
    if (!$pins -or !$nativeInfo -or $pinned.sha256 -ne $nativeInfo.sha256 -or $pinned.size -ne $nativeInfo.size -or (Split-Path -Leaf $pinned.url) -ne "Suspect-Native-$($nativeInfo.version).exe") {
        throw 'The launcher downloads another Suspect Native than the one given with -Native (launcher\src-tauri\native-release.json)'
    }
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
    # The launcher twice: VIctory-Suspect-Launcher.exe is the same file under the name the launchers 1.x and 2.x ask for.
    Copy-Checked $Launcher 'Suspect-Launcher.exe' $root
    Copy-Checked $Launcher 'VIctory-Suspect-Launcher.exe' $root
    Copy-Checked $Engine "Suspect-Classic-$($info.version).zip" $root
    if ($nativeInfo) {
        Copy-Checked $Native "Suspect-Native-$($nativeInfo.version).exe" $root
        Copy-Checked $Native "Suspect-Native-$($nativeInfo.version)-source.zip" $root
        New-Item -ItemType Directory -Force (Join-Path $texts 'licenses\native') | Out-Null
        Copy-Item -Path (Join-Path $Native 'licenses\*') -Destination (Join-Path $texts 'licenses\native')
        Copy-Item -LiteralPath (Join-Path $Native 'SOURCE.txt') -Destination (Join-Path $texts 'licenses\native')
    }
    # With a byte order mark and CRLF: any Notepad shows the accents and the lines.
    foreach ($f in 'LEEME.txt', 'README.txt') {
        $text = [IO.File]::ReadAllText((Join-Path $Guide $f)) -replace "`r?`n", "`r`n"
        [IO.File]::WriteAllText((Join-Path $root $f), $text, [Text.UTF8Encoding]::new($true))
    }
    Copy-Item -LiteralPath (Join-Path $repo 'LICENSE') -Destination (Join-Path $texts 'LICENSE.txt')
    Copy-Item -LiteralPath (Join-Path $Engine 'package\NOTICE.md') -Destination $texts
    Copy-Item -Path (Join-Path $Licenses '*') -Destination (Join-Path $texts 'licenses') -Recurse
    Copy-Item -Path (Join-Path $Engine 'package\licenses\*') -Destination (Join-Path $texts 'licenses') -Recurse
    # The papers that name whose work is in the engine, as they are now: a package made for an earlier version has them as
    # they were then.
    Copy-Item -LiteralPath (Join-Path $repo 'engine\NOTICE.md') -Destination $texts
    Copy-Item -LiteralPath (Join-Path $repo 'engine\packaging\licenses\Ported-code-NOTICE.txt') -Destination (Join-Path $texts 'licenses')
    Copy-Item -LiteralPath (Join-Path $repo 'engine\docs\upstream\NOTICE-previous-engine.md') -Destination (Join-Path $texts 'licenses\PREVIOUS-ENGINE-NOTICE.md')
    Copy-Item -LiteralPath (Join-Path $repo 'launcher\NOTICE.md') -Destination (Join-Path $texts 'licenses\LAUNCHER-NOTICE.md')
    # RenoDX, in the engine.
    Copy-Item -LiteralPath (Join-Path $repo 'engine\shaders\hdr\renodx\LICENSE') -Destination (Join-Path $texts 'licenses\RenoDX-LICENSE.txt')
    $about = "$Name-source.zip is the source of both programs (commit $Commit).", "suspect-classic.exe was built from $($info.commit) and the launcher from $($launcherInfo.commit); what they are built from is the same.", 'How to build them: README.md inside it.'
    if ($nativeInfo) { $about += "Suspect-Native-$($nativeInfo.version).exe is a modified version of Darner $($nativeInfo.darner) (commit $($nativeInfo.commit)): our name, icon, colours and texts, and changes of our own; its source is Suspect-Native-$($nativeInfo.version)-source.zip." }
    $source = Join-Path $root "$Name-source.zip"
    & git -C $repo archive --format=zip "--prefix=$Name-source/" -o $source $Commit
    if ($LASTEXITCODE) { throw "git archive failed ($LASTEXITCODE)" }
    # No mod goes out with the source: nothing that can be one, by its extension or because it starts with "MZ" as a
    # Windows program does, but for what is named here once looked at (none today).
    $reviewed = @()
    $zip = [IO.Compression.ZipFile]::OpenRead($source)
    try {
        $found = @(foreach ($entry in $zip.Entries) {
            $stream = $entry.Open()
            try { $program = $stream.ReadByte() -eq 0x4D -and $stream.ReadByte() -eq 0x5A } finally { $stream.Dispose() }
            if (($program -or $entry.FullName -match '\.(asi|dll|dat|exe|disabled|zip|7z|rar)$') -and $entry.FullName.Substring("$Name-source/".Length) -notin $reviewed) { $entry.FullName }
        })
    } finally { $zip.Dispose() }
    if ($found.Count) { throw "The source has files that may be a mod: $($found -join ', ')" }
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
