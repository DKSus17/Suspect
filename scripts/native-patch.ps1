# SPDX-License-Identifier: GPL-3.0-or-later
# Writes native\features.patch, what Suspect Native has of its own after native\names.py, and proves that the steps of
# build-native.ps1 give that very tree again, from Darner's tag, in a clone that is thrown away. Run it each time the
# branch of Suspect Native moves. It changes nothing in -Source.
#
# -Source  the checkout of Darner with our commits on it.
# -Named   the commit that native\names.py's result was committed as: the patch is what comes after it.
param(
    [Parameter(Mandatory)][string]$Source,
    [string]$Named = '6005e5c6',
    [string]$Head = 'HEAD',
    [string]$Tag = 'v2026.12.25.01',
    # The address the authors of a patch are published with, for the commits made with the private one.
    [string]$Author = 'DKSuspect',
    [string]$Address = '339978665+DKSus17@users.noreply.github.com'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$native = Join-Path (Split-Path -Parent $PSScriptRoot) 'native'
$patch = Join-Path $native 'features.patch'
$Source = (Resolve-Path -LiteralPath $Source).Path
function Invoke-Git([string]$Repo) { & git -C $Repo @args; if ($LASTEXITCODE) { throw "git $args failed ($LASTEXITCODE)" } }
$Head = (Invoke-Git $Source rev-parse --verify "$Head^{commit}").Trim()
$Named = (Invoke-Git $Source rev-parse --verify "$Named^{commit}").Trim()

$work = Join-Path ([IO.Path]::GetTempPath()) "suspect-native-patch-$([guid]::NewGuid().ToString('n').Substring(0, 8))"
try {
    & git -c core.autocrlf=false clone -q --no-checkout $Source $work
    if ($LASTEXITCODE) { throw "git clone failed ($LASTEXITCODE)" }
    foreach ($pair in @('core.autocrlf=false', 'user.name=check', 'user.email=check@localhost')) { $k, $v = $pair -split '=', 2; Invoke-Git $work config $k $v }
    # The merges of the branch do not apply as a line of patches (their conflicts were solved in the merge), so the line
    # is written anew along the first parents: each step has that commit's tree, and a merge names what it brought and by
    # whom. Nothing of -Source is touched: the commits are made in the clone.
    $utf8 = [Text.UTF8Encoding]::new($false); $console = [Console]::OutputEncoding; [Console]::OutputEncoding = $utf8
    $who = @{ N = $env:GIT_AUTHOR_NAME; E = $env:GIT_AUTHOR_EMAIL; D = $env:GIT_AUTHOR_DATE }
    $note = "$work.msg"
    try {
        $steps = @(Invoke-Git $work rev-list --first-parent --reverse "$Named..$Head")
        if ((Invoke-Git $work rev-parse "$($steps[0])^1") -ne $Named) { throw "$Named is not on the first parents of $Head" }
        $prev = $Named
        # A compiled program that one step adds and a later one takes out is nothing of the end: no step carries it.
        $kept = @(Invoke-Git $work ls-tree '-r' --name-only $Head)
        $gone = @(Invoke-Git $work log --first-parent -m --diff-filter=A --name-only --format= "$Named..$Head" -- '*.dxil' | Where-Object { $_ -and $kept -cnotcontains $_ } | Sort-Object -Unique)
        "LEFT OUT=$($gone.Count) compiled programs that the end does not have"
        foreach ($c in $steps) {
            $tree = Invoke-Git $work rev-parse "$c^{tree}"
            if ($gone.Count) {
                Invoke-Git $work read-tree $tree
                Invoke-Git $work update-index --force-remove -- @gone
                $tree = Invoke-Git $work write-tree
            }
            if ($tree -eq (Invoke-Git $work rev-parse "$prev^{tree}")) { continue }
            $message = (Invoke-Git $work log -1 --format=%B $c) -join "`n"
            if (@((Invoke-Git $work rev-list --parents -n 1 $c) -split ' ').Count -gt 2) {
                $brought = @(Invoke-Git $work log --reverse --no-merges '--format=- %s (%an)' "$c^1..$c^2")
                $others = @(Invoke-Git $work log --reverse --no-merges '--format=Co-authored-by: %an <%ae>' "$c^1..$c^2" | Where-Object { $_ -notlike "Co-authored-by: $Author <*" }) +
                    @(Invoke-Git $work log --no-merges '--format=%(trailers:key=Co-authored-by)' "$c^1..$c^2" | Where-Object { $_ })
                if ($brought.Count) { $message = $message.TrimEnd() + "`n`nBrought by this merge:`n" + ($brought -join "`n") + "`n`n" + (@($others | Sort-Object -Unique) -join "`n") }
            }
            [IO.File]::WriteAllText($note, $message.TrimEnd() + "`n", $utf8)
            $env:GIT_AUTHOR_NAME, $env:GIT_AUTHOR_EMAIL, $env:GIT_AUTHOR_DATE = (Invoke-Git $work log -1 '--format=%an%x09%ae%x09%aI' $c) -split "`t"
            $prev = Invoke-Git $work commit-tree $tree -p $prev -F $note
        }
    } finally {
        [Console]::OutputEncoding = $console
        $env:GIT_AUTHOR_NAME = $who.N; $env:GIT_AUTHOR_EMAIL = $who.E; $env:GIT_AUTHOR_DATE = $who.D
        Remove-Item -LiteralPath $note -EA Ignore
    }
    Invoke-Git $work format-patch --binary --full-index --no-signature --output=$patch "$Named..$prev"
    $latin = [Text.Encoding]::Latin1
    $text = [IO.File]::ReadAllText($patch, $latin) -replace "(?m)^From: $([regex]::Escape($Author)) <[^>]*>$", "From: $Author <$Address>"
    [IO.File]::WriteAllText($patch, $text, $latin)
    Invoke-Git $work checkout -q -f $Tag
    Invoke-Git $work am -q (Join-Path $native 'vibration.patch') (Join-Path $native 'identity.patch')
    & python -I (Join-Path $native 'switches.py') $work | Out-Null
    if ($LASTEXITCODE) { throw 'switches.py failed' }
    Invoke-Git $work commit -q -am 'The switches have our name'
    & python -I (Join-Path $native 'names.py') $work | Out-Null
    if ($LASTEXITCODE) { throw 'names.py failed' }
    foreach ($manifest in 'Cargo.toml', 'native\Cargo.toml') {
        & cargo update --workspace --offline -q --manifest-path (Join-Path $work $manifest)
        if ($LASTEXITCODE) { throw "cargo update failed for $manifest" }
    }
    Invoke-Git $work add -A
    Invoke-Git $work commit -q -m 'What it is made of has our name'
    $named_ = (Invoke-Git $work rev-parse 'HEAD^{tree}').Trim()
    if ($named_ -ne (Invoke-Git $work rev-parse "$Named^{tree}").Trim()) { throw "the tree after names.py is not the one of $Named" }
    # (--keep-cr: a paper of Darner's has Windows' ends of lines, which `git am` takes off otherwise.)
    Invoke-Git $work am -q --keep-cr $patch
    $diff = Invoke-Git $work diff --stat HEAD $Head
    if ($diff) { $diff; throw "the tree with features.patch is not the one of $Head" }
    "TREE=$((Invoke-Git $work rev-parse 'HEAD^{tree}').Trim()) (the same as $($Head.Substring(0, 8)))"
    "COMMITS=$(@(Invoke-Git $work rev-list "HEAD~$(@($text -split "`n" -match '^Subject: \[PATCH').Count)..HEAD").Count)"
} finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
"PATCH=$patch"
