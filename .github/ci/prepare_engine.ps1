# Work in a disposable Actions checkout. Only the generated manifest is committed
# locally so the existing GPL source archive contains precisely the launcher inputs.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if ($env:GITHUB_ACTIONS -ne 'true' -or (git rev-parse HEAD) -ne $env:GITHUB_SHA) { throw 'Expected a clean CI checkout' }
$version = $env:SUSPECT_TAG.Substring(1)
$seed = 'VIctory-Suspect-v1.1.0.zip'
$archive = "seed/$seed"
if ((Get-FileHash $archive).Hash -ne '8e711c16b53ef0da0250ad11737becf34701f39aeb281dcca343c61bb05ae2fe') { throw 'Runtime archive mismatch' }
Expand-Archive -LiteralPath $archive -DestinationPath seed/files
$info = Get-Content seed/files/build-info.json -Raw | ConvertFrom-Json
$src = "seed/$($info.menu_source)"
if ((Get-FileHash $src).Hash -ne $info.menu_source_sha256) { throw 'Menu source mismatch' }
$menu = @{
    project='bogdy-menu'; version=$info.menu; commit=$info.menu_commit; zip=(Split-Path -Leaf $info.menu_zip)
    sha256=$info.menu_sha256; asi_sha256=$info.asi_sha256; vicehook_sha256=$info.vicehook_sha256
    source=$info.menu_source; source_sha256=$info.menu_source_sha256
}
$menu | ConvertTo-Json | Set-Content seed/menu.json -Encoding utf8NoBOM
$engine = (Resolve-Path staging).Path
$built = Get-Content staging/build-info.json -Raw | ConvertFrom-Json
if ($version -cne $built.version -or $built.dirty -or !$env:GITHUB_SHA.StartsWith($built.commit)) { throw 'Engine revision mismatch' }
# The build includes retired replacements for local tests. Package only active files.
$retired = Get-Content engine/crates/bogdy-gpu/src/retired_shaders.rs -Raw
$active = Join-Path $PWD 'dist/active'
New-Item $active -ItemType Directory -Force | Out-Null
Copy-Item -LiteralPath "$engine/victory-suspect.exe","$engine/build-info.json" -Destination $active
foreach ($file in Get-ChildItem "$engine/shader-replace" -Recurse -File) {
    $relative = [IO.Path]::GetRelativePath($engine,$file.FullName)
    if ($file.DirectoryName -eq (Join-Path $engine 'shader-replace') -and $retired.Contains('"' + $file.BaseName + '"')) { continue }
    $dest = Join-Path $active $relative
    New-Item (Split-Path $dest) -ItemType Directory -Force | Out-Null
    Copy-Item -LiteralPath $file.FullName -Destination $dest
}
./scripts/package-engine.ps1 -Artifact $active -RuntimeDlls (Resolve-Path seed/files).Path -MenuZip "seed/files/$($info.menu_zip)" -MenuInfo seed/menu.json -Folder ci
$env:SUSPECT_SHADER_REPLACE_DIR = (Resolve-Path dist/engine/ci/package/shader-replace).Path
Push-Location engine
try {
    cargo test --locked -p bogdy-gpu --test v072_cache_compat shipped_replacements -- --exact
} finally {
    Pop-Location
    $env:SUSPECT_SHADER_REPLACE_DIR = $null
}
$zip = Get-Item "dist/engine/ci/VIctory-Suspect-$env:SUSPECT_TAG.zip"
$manifest = [ordered]@{
    version=$version; tag=$env:SUSPECT_TAG
    url="https://git.victorybogdy.com/victory-bogdy/victory-suspect/releases/download/$env:SUSPECT_TAG/$($zip.Name)"
    size=$zip.Length; sha256=(Get-FileHash $zip.FullName).Hash.ToLowerInvariant(); exe_sha256=$built.sha256
}
$path = 'launcher/src-tauri/engine-release.json'
$manifest | ConvertTo-Json | Set-Content $path -Encoding utf8NoBOM
git add -- $path
git -c user.name='Suspect build' -c user.email='actions@users.noreply.github.com' commit --only -m "Embed engine checksums for $env:SUSPECT_TAG (runner only)" -- $path
if ((git rev-parse HEAD^) -ne $env:GITHUB_SHA -or (git diff --name-only $env:GITHUB_SHA HEAD) -ne $path) { throw 'Unexpected source changes' }
