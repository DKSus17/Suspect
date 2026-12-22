param([Parameter(Mandatory)][ValidateSet('engine','launcher')][string]$Component)
$ErrorActionPreference = 'Stop'
$engine = $Component -eq 'engine'
$base = if ($engine) { 'build/engine' } else { 'dist/launcher' }
$exe = if ($engine) { 'victory-suspect.exe' } else { 'VIctory-Suspect-Launcher.exe' }
$folders = @(Get-ChildItem -LiteralPath $base -Directory)
if ($folders.Count -ne 1) { throw "Expected one build under $base" }
$src = $folders[0].FullName
$meta = Get-Content -LiteralPath "$src/build-info.json" -Raw | ConvertFrom-Json
if ($meta.dirty -or !$meta.commit -or !$env:GITHUB_SHA.StartsWith($meta.commit)) { throw 'Build revision mismatch or dirty checkout' }
$hash = (Get-FileHash -LiteralPath "$src/$exe" -Algorithm SHA256).Hash.ToLowerInvariant()
if ($hash -ne $meta.sha256) { throw 'Build checksum mismatch' }
New-Item -ItemType Directory staging | Out-Null
Copy-Item -LiteralPath "$src/$exe","$src/build-info.json" -Destination staging
if ($meta.version -notmatch '^2[.]') { throw 'Expected a 2.x build' }
if ($engine -and $meta.cpuTarget -ne 'x86-64-v3') { throw 'Wrong CI CPU target' }
"$hash  $exe" | Set-Content staging/SHA256SUMS.txt -Encoding ascii
"**$Component $($meta.version)** · SHA-256: $hash" >> $env:GITHUB_STEP_SUMMARY
