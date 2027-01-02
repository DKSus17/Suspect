$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$tag = $env:SUSPECT_TAG
$launcher = "dist/launcher/$tag"
$meta = Get-Content "$launcher/build-info.json" -Raw | ConvertFrom-Json
if ($meta.dirty -or $tag -cne "v$($meta.version)" -or !(git rev-parse HEAD).StartsWith($meta.commit)) { throw 'Launcher revision mismatch' }
# Fetch the complete locked target graph for the offline license collector.
foreach ($path in 'engine/Cargo.toml','launcher/src-tauri/Cargo.toml') {
    cargo fetch --locked --target x86_64-pc-windows-msvc --manifest-path $path
}
python -I -X utf8 scripts/crate-licenses.py $PWD "$PWD/dist/notices"
python -I -X utf8 .github/ci/release_files.py guides
# Suspect-<tag> from 3.0.0 on, as release_files.py names it; VIctory-Suspect-<tag> before.
$name = if ([int]$tag.Substring(1).Split('.')[0] -ge 3) { "Suspect-$tag" } else { "VIctory-Suspect-$tag" }
./scripts/package-release.ps1 -Engine (Resolve-Path dist/engine/ci).Path -Launcher (Resolve-Path $launcher).Path -Guide (Resolve-Path dist/guides).Path -Licenses (Resolve-Path dist/notices).Path -Name $name
python -I -X utf8 .github/ci/release_files.py verify "dist/release/$name"
