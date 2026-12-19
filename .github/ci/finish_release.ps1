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
./scripts/package-release.ps1 -Engine (Resolve-Path dist/engine/ci).Path -Launcher (Resolve-Path $launcher).Path -Guide (Resolve-Path dist/guides).Path -MenuFolder (Resolve-Path seed).Path -Licenses (Resolve-Path dist/notices).Path -Name "VIctory-Suspect-$tag"
python -I -X utf8 .github/ci/release_files.py verify "dist/release/VIctory-Suspect-$tag"
