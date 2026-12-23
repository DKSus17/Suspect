# The GPU unit test executable exports D3D12SDKVersion = 620. Give it
# the matching Agility runtime and a software adapter on headless runners.
# Keep both in the test directory, outside the build and release artifacts.
param([string]$Destination = 'engine/target/debug/deps')
$ErrorActionPreference = 'Stop'

function Install-TestRuntime {
    param([string]$Package, [string]$Version, [string]$Digest, [string]$Member, [string]$RelativePath)
    $archive = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
    try {
        $uri = "https://api.nuget.org/v3-flatcontainer/$Package/$Version/$Package.$Version.nupkg"
        Invoke-WebRequest -Uri $uri -OutFile $archive -MaximumRetryCount 2
        if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $Digest) {
            throw "Unexpected SHA-256 for $Package $Version"
        }
        $zip = [IO.Compression.ZipFile]::OpenRead($archive)
        try {
            $entry = $zip.GetEntry("build/native/bin/x64/$Member")
            if (!$entry) { throw "Missing $Member in $Package $Version" }
            $target = [IO.Path]::GetFullPath((Join-Path $Destination $RelativePath))
            [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target)) | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target, $true)
            Write-Output "Installed test runtime $Package $Version ($Member)"
        } finally { $zip.Dispose() }
    } finally {
        if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive }
    }
}

Install-TestRuntime 'microsoft.direct3d.d3d12' '1.620.2' '70489669c2bbeaf318b62d72b0ac3e753d521387bfc848c9763791c4e920bfcc' 'D3D12Core.dll' 'D3D12/D3D12Core.dll'
Install-TestRuntime 'microsoft.direct3d.warp' '1.0.21' 'ea44b77eb30eec14427193e20f40cdb2e4c31ed11ab39cb880538fdf4bac2681' 'd3d10warp.dll' 'd3d10warp.dll'
