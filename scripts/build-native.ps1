# SPDX-License-Identifier: GPL-3.0-or-later
# Builds Suspect Native: Darner (git.gtahub.st/TrustNo1/Darner, GPL-3.0-or-later) with Suspect's identity (its
# name, icon, colours and texts: native\identity.patch, put on a release tag of Darner's, then native\switches.py and native\names.py, which give its switches and all it is made of our name: committed, and then native\features.patch, what it has of its own), into dist\native\v<version>\Suspect-Native-<version>.exe with
# SHA256SUMS.txt, build-info.json, SOURCE.txt and Darner's licence and credits. First `native\` (the game's Windows
# program's parts), then the program with those parts and Microsoft's Direct3D runtime inside (its apps\suspect\build.rs).
# Nothing of a game goes in: Darner makes that on the player's PC. That is also why this build carries no list of the
# game's pipelines (SUSPECT_NATIVE_NATIVE_LIST), which Darner's own releases do: such a list is made from the game. Without it
# the first session compiles its draw pipelines while playing, and the start after it prepares them once.
#
# -Source   the checkout of Darner: a release tag with our commits on it, and nothing uncommitted. To make one:
#           git clone --branch <tag> https://git.gtahub.st/TrustNo1/Darner; git am <this repository>\native\vibration.patch
#           <this repository>\native\identity.patch (the first is Darner's own, of a later release);
#           python -I <this repository>\native\switches.py <checkout>; git commit -am "The switches have our name";
#           python -I <this repository>\native\names.py <checkout>; cargo update --workspace --offline, there and in its
#           native\; git add -A; git commit -m "What it is made of has our name"; git am --keep-cr <this repository>\native\features.patch
#           (scripts\native-patch.ps1 writes that one from our branch and proves that these steps give its tree again)
#           And then every other patch in native\, in any order: git am --3way --keep-cr <this repository>\native\<its name>.patch
# -Version  Suspect Native's own number (3.0.0), the one the player reads. Darner's tag stays in build-info.json,
#           SOURCE.txt and the notices, as where it comes from. Every one that is published has a number of its own.
# -D3D12    a folder with Microsoft's D3D12Core.dll (Agility SDK, the version Darner's parts.rs asks for) and, for a
#           release, its microsoft-d3d12-license.txt.
# -Release  our release the file is published in (v3.0.0): with it, launcher\src-tauri\native-release.json is written,
#           which the launcher built afterwards downloads Native by.
# -Label    a name for a build that is only a test: it goes into dist\native\v<version>-<label>\ and leaves dist\native\v<version>\
#           as it is. Not with -Release.
param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][ValidatePattern('^[0-9]+\.[0-9]+\.[0-9]+$')][string]$Version,
    [Parameter(Mandatory)][string]$D3D12,
    [ValidatePattern('^(v[0-9][A-Za-z0-9.-]*)?$')][string]$Release,
    [ValidatePattern('^[A-Za-z0-9.-]*$')][string]$Label
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($Label -and $Release) { throw 'a build with -Label is a test: it is not the one a release names' }
# (A test build says so itself, in F1, in its log and in a benchmark's results.)
$shown = if ($Label) { "$Version-$Label" } else { $Version }
$repo = Split-Path -Parent $PSScriptRoot
$Source = (Resolve-Path -LiteralPath $Source).Path
if (-not (Test-Path -LiteralPath (Join-Path $D3D12 'D3D12Core.dll'))) { throw "no D3D12Core.dll in $D3D12" }
$tag = "$(& git -C $Source describe --tags --abbrev=0 HEAD)".Trim()
if ($LASTEXITCODE -or $tag -notmatch '^v\d{4}\.\d{2}\.\d{2}\.\d{2}$') { throw "the checkout of Darner is not on a release tag ($tag)" }
# (native\target is what the build below leaves: Darner's .gitignore only names the other one.)
if (@(& git -C $Source status --porcelain | Where-Object { $_ -ne '?? native/target/' }).Count) { throw 'the checkout has uncommitted changes: the source that goes with the program is what is committed' }
# The icon comes with the second of the patch's commits, the About page's last words with the seventh, and
# the last one takes Darner's name out of the online page.
if (-not (Test-Path -LiteralPath (Join-Path $Source 'apps\suspect\victory-suspect.ico')) -or
    -not (Select-String -LiteralPath (Join-Path $Source 'native\crates\suspect-pc\src\panels\f1\studio.rs') -SimpleMatch 'row("SUSPECT NATIVE"' -CaseSensitive -Quiet) -or
    (Select-String -LiteralPath (Join-Path $Source 'locales\en.json') -SimpleMatch 'Darner' -CaseSensitive -Quiet)) { throw 'the checkout has not the whole identity of ours: native\identity.patch is not on it' }
if (-not (Select-String -LiteralPath (Join-Path $Source 'apps\suspect\build.rs') -SimpleMatch '"SUSPECT_NATIVE_BUILD"' -CaseSensitive -Quiet)) { throw 'the checkout has Darner''s names: native\switches.py and native\names.py were not run on it' }
# And what it has of its own: every commit of the patches native\patches.txt names is in the checkout, by its subject. Any
# order of those after features.patch gives the same source; the list is the one order a release is made in.
$have = @(& git -C $Source log --format=%s "$tag..HEAD")
$order = @(Get-Content -LiteralPath (Join-Path $repo 'native\patches.txt') | ForEach-Object { $_.Trim() } | Where-Object { $_ -and $_ -notlike '#*' })
$there = @(Get-ChildItem -LiteralPath (Join-Path $repo 'native') -Filter '*.patch' | ForEach-Object Name | Where-Object { $_ -notin 'vibration.patch', 'identity.patch' })
$unnamed = @($there | Where-Object { $_ -notin $order })
if ($unnamed.Count -or 'features.patch' -notin $there) { throw "native\patches.txt and the patches in native\ do not fit together: $($unnamed -join ', ')" }
foreach ($patch in $order | Where-Object { $_ -in $there }) {
    $mail = [IO.File]::ReadAllText((Join-Path $repo "native\$patch")) -replace "`r", ''
    $lacking = @([regex]::Matches($mail, '(?m)^Subject: \[PATCH[^\]]*\] (.*(?:\n .*)*)') | ForEach-Object { $_.Groups[1].Value -replace '\n', '' } | Where-Object { $have -cnotcontains $_ })
    if ($lacking.Count) { throw "native\$patch is not on the checkout: $($lacking -join '; ')" }
}
$commit = (& git -C $Source rev-parse "$tag^{commit}").Trim()
# The tag our patches begin on: the later ones of Darner's came by merges, which are in features.patch.
$base = "$(& git -C $Source describe --first-parent --tags --abbrev=0 HEAD)".Trim()
if ($LASTEXITCODE -or $base -notmatch '^v\d{4}\.\d{2}\.\d{2}\.\d{2}$') { throw "no release tag of Darner's that our commits begin on ($base)" }
$brings = if ($base -ne $tag) { ", which brings in Darner up to $tag" }
$head = (& git -C $Source rev-parse HEAD).Trim()
$saved = @{ N = $env:SUSPECT_NATIVE_NATIVE_DIR; D = $env:SUSPECT_NATIVE_D3D12_DIR; B = $env:SUSPECT_NATIVE_BUILD; I = $env:SUSPECT_NATIVE_BUILD_ID; C = $env:SUSPECT_NATIVE_COMMIT; L = $env:SUSPECT_NATIVE_NATIVE_LIST; E = $env:SUSPECT_NATIVE_EMBED_DLSS5; W = $env:SUSPECT_NATIVE_EMBED_LATEWARP; F = $env:CARGO_ENCODED_RUSTFLAGS; R = $env:RUSTFLAGS }
# Built from a drive letter that stands for the checkout while this runs: Darner's code keeps the folder it was built in
# (CARGO_MANIFEST_DIR) and Opus's C code its own (__FILE__), and no flag below changes those two. Darner looks for that
# folder on the player's PC too: first the letters that are seldom a network drive, which may be slow to answer.
$letter = [char[]]'QOJKLRUVWTIGHMNPSXYZ' | Where-Object { -not [IO.Directory]::Exists("${_}:\") } | Select-Object -First 1
if (-not $letter) { throw 'no free drive letter to build from' }
$root = "${letter}:\"
try {
    & subst "${letter}:" $Source
    if ($LASTEXITCODE) { throw "subst ${letter}: failed ($LASTEXITCODE)" }
    # No folder of this PC in the program, as build-engine.ps1 and build-launcher.ps1 do (Darner's own .cargo\config.toml
    # sets no flags of its own that these would replace).
    $home_ = [Environment]::GetFolderPath('UserProfile')
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $home_ '.cargo' }
    $rustHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $home_ '.rustup' }
    $env:RUSTFLAGS = $null
    $env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$Source=/source/suspect-native", "--remap-path-prefix=$root=/source/suspect-native", "--remap-path-prefix=$cargoHome=/cargo", "--remap-path-prefix=$rustHome=/rustup", '-C', 'link-arg=/PDBALTPATH:%_PDB%') -join [char]0x1f
    # (NVIDIA's files are never carried: the player's own, or the fetch they ask for.)
    $env:SUSPECT_NATIVE_EMBED_DLSS5 = $null; $env:SUSPECT_NATIVE_EMBED_LATEWARP = $null; $env:SUSPECT_NATIVE_NATIVE_LIST = $null
    # (What the game's program says it is: in its log, and in F1 where it says its version. Without it: "dev".)
    $env:SUSPECT_NATIVE_BUILD_ID = $shown
    # (And the commit it is of, which a benchmark notes with its results.)
    $env:SUSPECT_NATIVE_COMMIT = $head
    Push-Location -LiteralPath "${root}native"
    try {
        & cargo build --release --locked -p suspect-native-maker
        if ($LASTEXITCODE) { throw "cargo build of native failed ($LASTEXITCODE)" }
    } finally { Pop-Location }
    $env:SUSPECT_NATIVE_NATIVE_DIR = Join-Path $Source 'native\target\release'
    $env:SUSPECT_NATIVE_D3D12_DIR = (Resolve-Path -LiteralPath $D3D12).Path
    $env:SUSPECT_NATIVE_BUILD = $shown
    Push-Location -LiteralPath $root
    try {
        & cargo build --release --locked -p suspect-native
        if ($LASTEXITCODE) { throw "cargo build of the program failed ($LASTEXITCODE)" }
    } finally { Pop-Location }
} finally {
    if ([IO.Directory]::Exists($root)) { & subst "${letter}:" /d }
    $env:SUSPECT_NATIVE_NATIVE_DIR = $saved.N; $env:SUSPECT_NATIVE_D3D12_DIR = $saved.D; $env:SUSPECT_NATIVE_BUILD = $saved.B; $env:SUSPECT_NATIVE_BUILD_ID = $saved.I; $env:SUSPECT_NATIVE_COMMIT = $saved.C; $env:SUSPECT_NATIVE_NATIVE_LIST = $saved.L; $env:SUSPECT_NATIVE_EMBED_DLSS5 = $saved.E; $env:SUSPECT_NATIVE_EMBED_LATEWARP = $saved.W
    $env:CARGO_ENCODED_RUSTFLAGS = $saved.F; $env:RUSTFLAGS = $saved.R
}
$out = Join-Path $repo ("dist\native\v$Version" + $(if ($Label) { "-$Label" }))
New-Item -ItemType Directory -Force (Join-Path $out 'licenses') | Out-Null
$name = "Suspect-Native-$version.exe"
$exe = Join-Path $out $name
Copy-Item -LiteralPath (Join-Path $Source 'target\release\suspect-native.exe') -Destination $exe -Force
# Darner's own papers, and those of what is compiled into the program with a licence of its own (Menyoo DX12's part of
# the online play, D3D12 Memory Allocator, NVIDIA Image Scaling, libdeflate, Opus, Hustler, the panels' typeface Inter). One that is gone stops the build.
$papers = 'LICENSE', 'NOTICE.md', 'CREDITS.md', 'THIRD-PARTY-NOTICES.md', 'native\LICENSE', 'native\truekeys\LICENSE', 'native\truekeys\THIRD-PARTY.md',
    'crates\suspect-coop\LICENSE-MIT', 'crates\suspect-gpu\d3d12ma\LICENSE.txt', 'crates\suspect-gpu\d3d12ma\NOTICES.txt',
    'native\crates\suspect-pc\shaders\nis\LICENSE.txt', 'native\third-party\libdeflate-1.27\COPYING', 'native\third-party\opus-1.5.2\COPYING',
    'assets\fonts\Inter-LICENSE.txt'
foreach ($paper in $papers) {
    $from = Join-Path $Source $paper
    if (-not (Test-Path -LiteralPath $from)) { throw "the checkout has no ${paper}: the release would go without it" }
    Copy-Item -LiteralPath $from -Destination (Join-Path $out "licenses\$($paper -replace '[\\/]', '-')") -Force
}
$terms = Join-Path $D3D12 'microsoft-d3d12-license.txt'
if (Test-Path -LiteralPath $terms) { Copy-Item -LiteralPath $terms -Destination (Join-Path $out 'licenses') -Force }
# And those of the Rust libraries in it, by crate-licenses.py: it stops at one without its text.
$python = @'
import importlib.util, pathlib, sys
repo, source, out = map(pathlib.Path, sys.argv[1:])
spec = importlib.util.spec_from_file_location("licences", repo / "scripts" / "crate-licenses.py")
licences = importlib.util.module_from_spec(spec)
spec.loader.exec_module(licences)
licences.PROGRAMS = [
    ("Suspect Native, the program", str(source / "Cargo.toml"), "suspect-native", [], "crates-native.txt"),
    ("Suspect Native, the game's Windows program inside it", str(source / "native" / "Cargo.toml"), "suspect-native-maker", [], "crates-native-game.txt"),
]
sys.argv = ["crate-licenses.py", str(repo), str(out)]
licences.main()
# Some of Darner's own crates are MIT, or GPL-3.0-only.
for program in licences.PROGRAMS:
    file = out / program[4]
    text = file.read_bytes().replace(b"are GPL-3.0-or-later: see LICENSE and NOTICE.md.", b"are Darner's: their licences are in files of their own, in this folder.")
    file.write_bytes(text)
'@
& python -I -W ignore -c $python $repo $Source (Join-Path $out 'licenses')
if ($LASTEXITCODE) { throw "crate-licenses.py failed ($LASTEXITCODE)" }
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$size = (Get-Item -LiteralPath $exe).Length
# The source of that very program (GPL-3.0, section 6): Darner's at the tag, with our changes.
$sourceName = "Suspect-Native-$version-source.zip"
& git -C $Source -c core.autocrlf=false archive --format=zip "--prefix=Suspect-Native-$version-source/" -o (Join-Path $out $sourceName) HEAD
if ($LASTEXITCODE) { throw "git archive of Darner failed ($LASTEXITCODE)" }
$sourceSha = (Get-FileHash -LiteralPath (Join-Path $out $sourceName) -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), "$sha  $name`n$sourceSha  $sourceName`n")
# (The script that made the program belongs to its source too: it is not in Darner's tree. Among the licences, which is
# where package-release.ps1 takes them and SOURCE.txt from.)
Copy-Item -LiteralPath $PSCommandPath -Destination (Join-Path $out 'licenses\build-native.ps1') -Force
[IO.File]::WriteAllText((Join-Path $out 'SOURCE.txt'), "SUSPECT NATIVE $version, a program of Suspect, is a modified version of Darner $tag (commit $commit, https://git.gtahub.st/TrustNo1/Darner), by TrustNo1 and the Darner contributors, GPL-3.0-or-later.`nModified by the Suspect project, which is not Darner's: its names (program, windows, logs, texts), the look of its windows and menus, its icon and version resource; its version number, which is Suspect's own; the names of its switches (SUSPECT_NATIVE_ and the rest, DARNER_ in Darner) and of its crates, libraries and folders (suspect and the rest, darner in Darner); a start without its own window for Suspect's launcher; no question to Darner's site about new versions; the vibration of Xbox pads as Darner put it right in v2026.12.26.01; its list of folders and its achievements kept under the folder SUSPECT_NATIVE_HOME names; mods see their host as darner.exe, as they did; nothing is read from or written to a Darner of the player's own (%LOCALAPPDATA%\darner); and what Suspect Native has of its own after that, in native\features.patch, whose commits say what they do and who wrote it (a merged branch is one commit, which names its commits and authors). NOTICE.md, among the licences that come with this file, says so with the date.`nIts complete source, with those changes, comes with this release: $sourceName (commit $head of the checkout: Darner $base with native\vibration.patch (two commits of Darner's own) and native\identity.patch of https://github.com/DKSus17/Suspect on it, native\switches.py and native\names.py run after it, then native\features.patch$brings, and then the other patches in native\). build-native.ps1, among those licences too, built it: cargo build --release --locked, first in native\, then of the program, with SUSPECT_NATIVE_BUILD and SUSPECT_NATIVE_BUILD_ID set to $Version and Microsoft's D3D12Core.dll from the Agility SDK.`n")
$info = [ordered]@{ project = 'suspect-native'; darner = $tag; commit = $commit; head = $head; version = $version; size = $size; sha256 = $sha; built = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }
[IO.File]::WriteAllText((Join-Path $out 'build-info.json'), ($info | ConvertTo-Json))
if ($Release) {
    $pin = [ordered]@{ tag = "v$Version"; version = $version; url = "https://github.com/DKSus17/Suspect/releases/download/$Release/$name"; size = $size; sha256 = $sha; min_launcher = '3.0.1' }
    [IO.File]::WriteAllText((Join-Path $repo 'launcher\src-tauri\native-release.json'), (($pin | ConvertTo-Json) + "`n"))
}
Write-Output "NATIVE=$exe"
Write-Output "SHA256=$sha"
