# SPDX-License-Identifier: GPL-3.0-or-later
# The engine built with profile-guided optimisation (LLVM PGO), as the 0.7.7 release of the project we follow does.
# PGO changes no picture and no setting: only how the compiler lays out the same code. Three steps, same commit
# (or, with -AncestorProfile, a Use on a later commit of the same line: see the parameter):
#   1. -Mode Train  : an instrumented engine that counts what runs while the owner plays (slower: never a measurement).
#                     The engine leaves by TerminateProcess, so atexit never writes the counts: the `bogdy` app's
#                     flusher writes them every 30 s. It is turned on by `--cfg suspect_pgo_flush`, not by the Cargo
#                     feature `pgo-flush`: a feature changes the crate's hash, so every function of the app would have
#                     another name in step 3 and get no profile (checked on 2026-12-19 with toolchain 1.98.1; rustc
#                     flags leave the hash alone). The .profraw files go to build\pgo\<Label>\raw.
#   2. -Mode Merge  : llvm-profdata (rustup component llvm-tools) joins them into build\pgo\<Label>\merged.profdata.
#   3. -Mode Use    : the release engine built with that profile. Package it with package-engine.ps1 as usual.
# The training engine holds the folder of the raw files (this PC's): it is for this PC only, never packaged for players.
param(
    [Parameter(Mandatory)][ValidateSet('Train', 'Merge', 'Use')][string]$Mode,
    # One word for this profile, e.g. v1.1beta: the folder build\pgo\<Label>.
    [Parameter(Mandatory)][ValidatePattern('^[A-Za-z0-9._-]+$')][string]$Label,
    [ValidateSet('generic', 'x86-64-v3')][string]$CpuTarget = 'x86-64-v3',
    [switch]$AllowDirty,
    # Use only: accept a profile trained on an older commit of this same line (train.commit must be an ancestor of
    # HEAD). LLVM checks each function's control-flow hash: a function changed since the training keeps its old
    # profile out and is built as without PGO; the rest keep theirs. The build then warns once per such function and
    # the count is printed (MISMATCHED_FUNCTIONS), so the share of the engine left without profile is known.
    [switch]$AncestorProfile,
    # Train only, when the training engine is built on another PC than the one it is played on: the folder the
    # .profraw files will go to on the playing PC (the profile runtime makes it). Merge reads them from -Mode Merge's
    # own build\pgo\<Label>\raw, so copy them there if this folder is elsewhere.
    [string]$RawDir = ''
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$pgo = Join-Path $repo "build\pgo\$Label"
$raw = Join-Path $pgo 'raw'
$merged = Join-Path $pgo 'merged.profdata'
$commit = (& git -C $repo rev-parse --short=8 HEAD).Trim()

function Find-Profdata {
    $sysroot = (& rustc --print sysroot).Trim()
    $tool = Get-ChildItem -LiteralPath (Join-Path $sysroot 'lib\rustlib') -Recurse -Filter 'llvm-profdata.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$tool) { throw 'llvm-profdata not found: rustup component add llvm-tools-preview' }
    $tool.FullName
}

function Write-Stamp([string]$step) {
    # Which commit each step was made from: Use refuses a profile trained on other code.
    [IO.File]::WriteAllText((Join-Path $pgo "$step.commit"), $commit)
}

switch ($Mode) {
    'Train' {
        $flusher = Get-ChildItem -LiteralPath (Join-Path $repo 'engine\apps\bogdy\src') -Recurse -Filter '*.rs' |
            Select-String -SimpleMatch 'suspect_pgo_flush' -List
        if (!$flusher) { throw 'The bogdy app has no flusher under cfg(suspect_pgo_flush): the training run would write nothing.' }
        $to = $raw
        if ($RawDir) {
            $to = $RawDir
        } else {
            New-Item -ItemType Directory -Force $raw | Out-Null
            if (Get-ChildItem -LiteralPath $raw -Filter '*.profraw' -ErrorAction SilentlyContinue) { throw "$raw already holds .profraw files: use another -Label, or move them away." }
        }
        New-Item -ItemType Directory -Force $pgo | Out-Null
        & (Join-Path $PSScriptRoot 'build-engine.ps1') -CpuTarget $CpuTarget -AllowDirty:$AllowDirty -Tag "pgo-train-$Label" `
            -ExtraRustFlags @('-C', "profile-generate=$to", '--cfg', 'suspect_pgo_flush')
        if (!$?) { throw 'build failed' }
        Write-Stamp 'train'
        Write-Output "PROFRAW=$to"
    }
    'Merge' {
        $files = @(Get-ChildItem -LiteralPath $raw -Filter '*.profraw' -ErrorAction SilentlyContinue)
        if (!$files) { throw "No .profraw in ${raw}: play the training engine first (at least a few minutes)." }
        $tool = Find-Profdata
        & $tool merge -o $merged @($files.FullName)
        if ($LASTEXITCODE) { throw "llvm-profdata merge failed ($LASTEXITCODE)" }
        Copy-Item -LiteralPath (Join-Path $pgo 'train.commit') -Destination (Join-Path $pgo 'merge.commit') -ErrorAction SilentlyContinue
        $mb = '{0:N1}' -f ((Get-Item -LiteralPath $merged).Length / 1MB)
        Write-Output "FILES=$($files.Count)"
        Write-Output "PROFDATA=$merged ($mb MB)"
    }
    'Use' {
        if (!(Test-Path -LiteralPath $merged)) { throw "No ${merged}: run -Mode Merge first." }
        $trained = Get-Content -LiteralPath (Join-Path $pgo 'train.commit') -ErrorAction SilentlyContinue
        $mismatch = @('-C', 'llvm-args=-no-pgo-warn-mismatch')
        if ($trained -and $trained.Trim() -ne $commit) {
            if (!$AncestorProfile) { throw "The profile was trained on $trained, HEAD is ${commit}: train again on this code, or pass -AncestorProfile." }
            & git -C $repo merge-base --is-ancestor $trained.Trim() HEAD
            if ($LASTEXITCODE) { throw "-AncestorProfile: the profile's commit $trained is not an ancestor of HEAD ${commit}." }
            Write-Warning "Profile trained on $($trained.Trim()), used on ${commit}: the functions changed since get no profile (counted below)."
            $mismatch = @()
        }
        if (!$trained) { Write-Warning "No train.commit here (trained on another PC): the training engine's build-info.json must say commit $commit." }
        # A changed function keeps its old profile out (mismatch): silently on the training commit, counted with
        # -AncestorProfile. A function the profile has no name for is counted too: thousands of them mean the profile
        # does not fit this build (other crate hashes) and does nothing.
        $built = & (Join-Path $PSScriptRoot 'build-engine.ps1') -CpuTarget $CpuTarget -AllowDirty:$AllowDirty -Tag "pgo-$Label" `
            -ExtraRustFlags (@('-C', "profile-use=$merged") + $mismatch + @('-C', 'llvm-args=-pgo-warn-missing-function'))
        if (!$?) { throw 'build failed' }
        $built | Where-Object { $_ -match '^(BUILT|SHA256)=' }
        $out = (@($built | Where-Object { $_ -match '^BUILT=' })[-1] -replace '^BUILT=', '')
        $log = Join-Path $out 'build.log'
        $missing = @(Select-String -LiteralPath $log -SimpleMatch 'no profile data available for function').Count
        $byCrate = Select-String -LiteralPath $log -Pattern 'warning: ([A-Za-z0-9_]+)\.[0-9a-f]+-cgu\.\d+: no profile data' |
            ForEach-Object { $_.Matches[0].Groups[1].Value } | Group-Object | Sort-Object Count -Descending | Select-Object -First 8
        Write-Output "MISSING_FUNCTIONS=$missing"
        $byCrate | ForEach-Object { Write-Output "  $($_.Name): $($_.Count)" }
        if ($AncestorProfile) {
            $changed = @(Select-String -LiteralPath $log -SimpleMatch 'hash mismatch').Count
            Write-Output "MISMATCHED_FUNCTIONS=$changed"
        }
        Write-Stamp 'use'
    }
}
