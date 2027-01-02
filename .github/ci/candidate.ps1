$ErrorActionPreference = 'Stop'
$sha = $env:GITHUB_SHA
if ($sha -notmatch '^[a-f0-9]{40}$') { throw 'Missing commit ID' }
$engine = "inputs/engine-$sha"
$launcher = "inputs/launcher-$sha"
foreach ($path in $engine,$launcher) {
    $info = Get-Content "$path/build-info.json" -Raw | ConvertFrom-Json
    if ($info.dirty -or !$info.commit -or !$sha.StartsWith($info.commit)) { throw 'Wrong build revision' }
    $bins = @(Get-ChildItem $path -File -Filter '*.exe')
    if ($bins.Count -ne 1 -or (Get-FileHash $bins[0].FullName).Hash -ne $info.sha256) { throw 'Executable mismatch' }
}
./scripts/package-engine.ps1 -Artifact (Resolve-Path $engine).Path -RuntimeDlls (Resolve-Path runtime/files).Path -Folder ci
New-Item -ItemType Directory candidate | Out-Null
Copy-Item -Path 'dist/engine/ci/*.zip' -Destination candidate
Copy-Item -LiteralPath "$launcher/Suspect-Launcher.exe","$launcher/build-info.json",'LICENSE','launcher/NOTICE.md' -Destination candidate
git archive --format=zip --output=candidate/source.zip HEAD
if ($LASTEXITCODE) { throw 'Source export failed' }
# As in scripts/package-release.ps1: no mod goes out with the source.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path candidate/source.zip).Path)
try {
    $found = @(foreach ($entry in $zip.Entries) {
        $stream = $entry.Open()
        try { $program = $stream.ReadByte() -eq 0x4D -and $stream.ReadByte() -eq 0x5A } finally { $stream.Dispose() }
        if ($program -or $entry.FullName -match '\.(asi|dll|dat|exe|disabled|zip|7z|rar)$') { $entry.FullName }
    })
} finally { $zip.Dispose() }
if ($found.Count) { throw "The source has files that may be a mod: $($found -join ', ')" }
@"
Internal test build from $sha. No mod comes with it.
Use Versions > Add local ZIP to test this engine. Download engine uses the original release URL.
Review dependency notices, hardware tests and release metadata before distribution.
"@ | Set-Content candidate/README.txt
$files = @(Get-ChildItem candidate -File | Sort-Object Name)
if (!($files.Name -match '^Suspect-Classic-.*\.zip$')) { throw 'Missing engine ZIP' }
$files | ForEach-Object {
    "$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant())  $($_.Name)"
} | Set-Content candidate/SHA256SUMS.txt -Encoding ascii
