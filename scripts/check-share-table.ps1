# SPDX-License-Identifier: GPL-3.0-or-later
# A settings code that a player has copied (F10, or "Share settings" in the launcher) has to mean the same in every later
# version. So the table the codes are made with is closed before the programs of a release are built, a beta for testers
# too: FROZEN in engine\crates\suspect-settings-core\src\share\table.rs. This throws while the one of the commit is open.
param([string]$Commit = 'HEAD')
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$table = 'engine/crates/suspect-settings-core/src/share/table.rs'
$there = & git -C $repo ls-tree --name-only $Commit -- $table
if ($LASTEXITCODE) { throw "The settings codes of $Commit cannot be looked at" }
# A version from before the codes.
if (!$there) { return }
$said = @(& git -C $repo show "${Commit}:$table" | Select-String -CaseSensitive -Pattern '^pub const FROZEN: bool = (true|false);$')
if ($LASTEXITCODE -or $said.Count -ne 1) { throw "$table at $Commit does not say whether it is closed (FROZEN)" }
if ($said[0].Matches[0].Groups[1].Value -ne 'true') {
    throw "The table of the settings codes is still open at $Commit, so codes copied from this version could mean something else in the next one. Once its options are the final ones, run the command at the top of $table, set FROZEN = true there, commit both and build the two programs again"
}
