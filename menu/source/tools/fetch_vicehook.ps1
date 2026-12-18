# Bogdy Menu - get the ViceHook.dll we ship: an exact, SHA-pinned binary (ViceHook 0.3.2 + SDL 3 pads, MIT).
# Where it comes from: NOTICE-SOURCES.txt (VICEHOOK_ZIP_URL / VICEHOOK_ZIP_SHA256); credits in NOTICE.
# The zip's SHA-256 is pinned below, and the DLL's SHA-256 is printed so each release records what it ships.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\fetch_vicehook.ps1
#
# Writes build\ViceHook.dll. Nothing else is taken from that zip.
$ErrorActionPreference = 'Stop'
# .NET hashing: Get-FileHash can be missing when Windows PowerShell starts from PowerShell 7.
function Get-Sha256([string]$path) {
    $fs = [IO.File]::OpenRead($path)
    try { -join ([Security.Cryptography.SHA256]::Create().ComputeHash($fs) | ForEach-Object { $_.ToString('x2') }) }
    finally { $fs.Dispose() }
}
$root = Split-Path -Parent $PSScriptRoot
$src = @{}
foreach ($line in Get-Content (Join-Path $root 'NOTICE-SOURCES.txt')) {
    if ($line -match '^\s*([A-Z0-9_]+)=(.+)$') { $src[$Matches[1]] = $Matches[2].Trim() }
}
$url = $src['VICEHOOK_ZIP_URL']
$zipSha = $src['VICEHOOK_ZIP_SHA256']
if (-not $url -or -not $zipSha) { throw 'VICEHOOK_ZIP_URL / VICEHOOK_ZIP_SHA256 missing from NOTICE-SOURCES.txt' }
$build = Join-Path $root 'build'
New-Item -ItemType Directory -Force $build | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('bogdy-vicehook-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $tmp | Out-Null
try {
    $zip = Join-Path $tmp 'vicehook-source.zip'
    Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
    $got = Get-Sha256 $zip
    if ($got -ne $zipSha) { throw "ViceHook zip SHA-256 mismatch: $got (expected $zipSha)" }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $z = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $entry = $z.Entries | Where-Object { $_.FullName -eq 'mods/ViceHook.dll' } | Select-Object -First 1
        if (-not $entry) { throw 'mods/ViceHook.dll not in the zip' }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path $build 'ViceHook.dll'), $true)
    } finally { $z.Dispose() }
    $dll = Get-Sha256 (Join-Path $build 'ViceHook.dll')
    Write-Output "build\ViceHook.dll  sha256:$dll  (zip sha256:$zipSha)"
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
