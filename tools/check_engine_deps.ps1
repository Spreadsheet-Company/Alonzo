<#
check_engine_deps.ps1 - the engine crate depends on the language crate and
nothing else, pinned to one commit or one version, and never on Frazaro's
core.

WHY (ENGINE.1's second slice, 2026-10-09): AD-5's second sentence, "the
engine crate depends on the language crate and nothing else", and AD-1's
"alonzo consumes vla-lang and never frazaro-core", are facts of three files,
the workspace's Cargo.toml, the engine's engine/Cargo.toml and Cargo.lock,
and this check holds them there on every push, as tools/check_host_imports.ps1
holds AD-5's first sentence on the artifact. The slice that wrote the first
dependency wrote this check with it. A second dependency, a build script's,
a test's, or one pulled in by the language crate itself (it has none, its
own contract), shows in the lock and fails here by name.

THE PIN, the owner's route of 2026-10-09 (docs/REARVIEW.md, ENGINE.1's second
slice, decision 1): vla-lang by git at a commit of Frazaro's while the
language's change is unreleased, and the exact registry pin once it is
released. Since 2026-12-30 it is "=0.16.0" from crates.io, Frazaro's release
of KERNEL.77, the language's own sine, power, exponential and logarithms, the
same bits on every target, KERNEL.78, a defined name that names cells read as
its reference, VLA.21 to VLA.24, the words a form binds, a refusal in a
source's own words and word?, and a comparison's exact half sent where
Excel's sends it (its release commit b5c04ef, tagged v0.16.0 on cc3be5a, the
published crate the tag's file for file); before it "=0.15.0" (2026-11-24),
Frazaro's release
of KERNEL.46, the row that empties a cell, KERNEL.55, dynamic arrays whole,
KERNEL.74, a cell alone read in place, VLA.8, functions at expand time, and
VLA.11, hygiene by design, a parameter a door gives among it (its release
commit 4072cd6, tagged v0.15.0, the published crate the tag's file for file);
before it "=0.14.0" (2026-11-17), Frazaro's release
of KERNEL.29, LET, LAMBDA and named functions, KERNEL.73, a held column read
row by row, VLA.16, a loop naming an entry's parts, VLA.17, funcall in the
formula syntax, and VLA.18, the raw string a saved file's drafts are written
in (its release commit 77516bd, tagged v0.14.0); before it "=0.13.0"
(2026-11-15), Frazaro's release
of VLA.9 and VLA.10, named pieces and self, KERNEL.58's looks held, the
information functions, a formula write's frame costing its reach and a
row's word dynamic (KERNEL.68 to KERNEL.70), ADDRESS, BITAND and the save's
shape (its release commit 78a6dc1, tagged v0.13.0); before that "=0.12.0"
(2026-10-30), Frazaro's release
of VLA.5, VLA.6 and VLA.15, the expander's loops and names (its release
commit 30c4522, tagged v0.12.0 on bc6dd77); before that "=0.11.0"
(2026-10-23), Frazaro's release
of KERNEL.8's library (criteria, lookups, texts, dates, aggregates, arrays
within a formula), KERNEL.49's grid as written and its draft read by methods,
KERNEL.50's looks, KERNEL.53's ISFORMULA and FORMULATEXT, KERNEL.54 and
KERNEL.56 (its release commits 406010b and ab82006, tagged v0.11.0 on
aa3c630); before that "=0.10.1" (2026-10-18), Frazaro's release of KERNEL.48, a
frame's changed cells counted (its commit f10e532, released as 0d87447,
tagged v0.10.1 on f123c23), which CART.12's settle reads; before that
"=0.10.0" (2026-10-17),
Frazaro's release of KERNEL.43, KERNEL.44, KERNEL.31, KERNEL.47 and VLA.4 (its
release commit 1cc86c9, tagged v0.10.0, 0.9.5 folded into it); before that "=0.9.4"
(2026-10-15), the release of KERNEL.42, a window's changes (fb64e3a, released
as e8911f6); before that "=0.9.3" (2026-10-14), the release of KERNEL.34, KERNEL.35, KERNEL.36 and
KERNEL.37 (its release commit 17f9f3e, tagged v0.9.3 on 8993a7e, which
added the licence files to the packages); before that "=0.9.2" (2026-10-12), the release of KERNEL.30,
KERNEL.33 and VLA.2 (its release commit e738cbb); before that
"=0.9.1" (the same day), the release of KERNEL.28 (its release commit
cb3cd12); before that "=0.9.0" (2026-10-11),
the release of KERNEL.20's first four slices, KERNEL.26 and KERNEL.27, VLA.1
and VLA.3 (its release commit 2eb54b7); before that "=0.8.1" (2026-10-10),
the release that decision expected as 0.9.0, whose source is KERNEL.25's
(f5dc344) byte for byte, and before that, git at f5dc344 (CART.1's second
slice), at KERNEL.24's c0686a9 (ENGINE.2's second slice) and at KERNEL.22's
6cca2e1. The moves from 0.8.1 to 0.9.0, 0.9.1, 0.9.2, 0.9.3, 0.9.4, 0.10.0, 0.10.1,
0.11.0, 0.12.0, 0.13.0, 0.14.0, 0.15.0 and 0.16.0 took no git rev between
them. The pin is either kind, and the baseline below says which: a git pin is a rev, never a branch or a tag,
since a branch moves, resolved in the lock to the full commit with no
checksum; a registry pin is one exact version, never a range, since a range
moves too, resolved in the lock to the registry with the crate's checksum.
A move of the pin is the baseline's three lines, which the control's mutants
are read off, raised in the same commit as Cargo.toml's line and the lock.

WHAT IT READS, line by line, no TOML library (none ships with PowerShell):
  1. Cargo.toml: the [workspace.dependencies] table holds one entry, vla-lang,
     whose value is the baseline's text, spaces aside.
  2. engine/Cargo.toml: the [dependencies] table holds one line,
     `vla-lang.workspace = true`, and the file has no other table of
     dependencies ([dev-dependencies], [build-dependencies], a target's).
  3. Cargo.lock: exactly two [[package]] entries, alonzo with no source (the
     workspace's own) and vla-lang at the baseline's source and checksum, at
     the pin's version when the pin is a registry's; alonzo depends on
     vla-lang alone.
  0. Before the files, the baseline itself: a rev with its full commit and no
     checksum, or one exact version with the registry and a checksum, so the
     check cannot be satisfied by moving its own baseline to a branch or a
     range.
  4. frazaro-core named by no table line of the two manifests and by no
     locked package (AD-1), told in its own line; the manifests' comments
     name it to say why, and are not read.

-Control proves the reading on a scratch copy of the three files: the copy
passes, then its mutants each fail for their own reason, each asserting its
anchor once and proving it applied before the check is asked: a second
dependency in the engine's table, a [dev-dependencies] table, the pin moved
to a branch, a range pin, frazaro-core in the lock, a second entry in the
workspace's table, and by the pin's kind, the lock at another commit (git),
or at another version and with another checksum (registry); seven for a git
pin, eight for a registry pin. Then the baseline's own reading: a git
baseline (f5dc344's, the pin before the registry's) and a registry baseline
pass, and a baseline moved to a range, to a branch, or to a registry with no
checksum each fail.

House style (tools/check_*.ps1): PowerShell 5.1 and pwsh alike, host-free, a
hardcoded and reviewable baseline; no cargo needed. Exit 0 clean; exit 1 with
every problem named.

Usage:  powershell -File tools\check_engine_deps.ps1
        powershell -File tools\check_engine_deps.ps1 -Control
#>
param(
    [string]$Root = '',
    [switch]$Control
)

$ErrorActionPreference = 'Stop'
if ($Root -eq '') { $Root = Split-Path -Parent $PSScriptRoot }

# --- The baseline: the language crate's pin, as Cargo.toml writes it and as
#     Cargo.lock resolves it, with the crate's checksum when the pin is a
#     registry's and '' when it is git's. The three lines are one fact,
#     raised together. The git pin before this one, for the day one returns:
#     '{ git = "https://github.com/Spreadsheet-Company/Frazaro", rev = "f5dc344" }',
#     'git+https://github.com/Spreadsheet-Company/Frazaro?rev=f5dc344#f5dc344aeae5e3efdad03b6a7dbf7b1783e313fe', ''. ---
# The registry pins before this one, "=0.15.0", checksum
# a08a78a50fd1b5e8ef1ab6f80da994fc69d1cafce960bd8751d1e57a435dd085 (2026-11-24),
# "=0.14.0", checksum
# 21af335ea8503bc3c7a9c3cb96848ef3db208cf61a89307b3c69d5bda47eebe2 (2026-11-17),
# "=0.13.0", checksum
# 6096b0f98c82bba10ace1ab57a576ccd689d3f84399d51a68f9df258a42c4d26 (2026-11-15),
# "=0.12.0", checksum
# 7e83f2f148db88db662a568c46f304559195fb5b79684d964d62252e8c2868af (2026-10-30),
# "=0.11.0", checksum
# a5181874dd21808e447213de2482e40572cb5c63f6b385fa92bc12099c3d6256 (2026-10-23),
# "=0.10.1", checksum
# 568c1fd639328cb87be9aab675cec2ae222e378c7675720fa4c49c241f65492b (2026-10-18),
# "=0.10.0", checksum
# 9697b765524b484786331e05d4191e8368622c2e74efb689f7fa28f0888ea750 (2026-10-17),
# "=0.9.4", checksum
# c94867ca8e60b046913d60307ce7626f6c6e043217219ac7be158ae2389c97b8 (2026-10-15),
# "=0.9.3", checksum
# 0321b8a463c0d22a1b642dac3cea9a34ffad3eeec8e44140210979c85fbd0541 (2026-10-14),
# "=0.9.2", checksum
# 587237a27c42276eb08d095ec8bbb68024c919dcd218e2f9222fd6c58d66cf15 (2026-10-12),
# "=0.9.1", checksum
# 712a4ef4d13ff8bd067e984b714739f726db75c146a488281468ee29337426c3 (2026-10-12),
# "=0.9.0", checksum
# 248b3ecf10365f9acbf2da3a481e53642d90d028ef7155b02e582da480d2d68d (2026-10-11),
# and "=0.8.1", checksum
# 3c44ebaf0d769b193a2d31ca0e04abe2332dc743ac50d5c9ef5fb2e0318cd202 (2026-10-10).
$langSpec = '"=0.16.0"'
$langSource = 'registry+https://github.com/rust-lang/crates.io-index'
$langChecksum = '07c67157417ef6019b71b129cccdc0d5949a3fd0d4397f0b7d5237cb45140571'

function Get-Lines([string]$path) {
    $text = [System.IO.File]::ReadAllText($path)
    return ,($text -split "`r?`n")
}

# The key = value lines of each table, keyed by the table's header, comments
# and blank lines dropped; a header seen twice keeps both tables' lines.
function Get-Tables([string]$path) {
    $tables = [ordered]@{}
    $current = ''
    $tables[$current] = New-Object System.Collections.Generic.List[string]
    foreach ($raw in (Get-Lines $path)) {
        $line = $raw.Trim()
        if ($line -eq '' -or $line.StartsWith('#')) { continue }
        if ($line -match '^\[\[?([^\]]+)\]\]?$') {
            $current = $Matches[1].Trim()
            if (-not $tables.Contains($current)) { $tables[$current] = New-Object System.Collections.Generic.List[string] }
            continue
        }
        $tables[$current].Add($line)
    }
    return $tables
}

function Squeeze([string]$s) { return ($s -replace '\s+', '') }

# The [[package]] entries of a lock file: name, version, source, checksum and
# dependencies, one record each.
function Get-Packages([string]$path) {
    $packages = New-Object System.Collections.Generic.List[object]
    $p = $null; $inDeps = $false
    foreach ($raw in (Get-Lines $path)) {
        $line = $raw.Trim()
        if ($line -eq '[[package]]') {
            $p = [pscustomobject]@{ Name = ''; Version = ''; Source = ''; Checksum = ''; Deps = (New-Object System.Collections.Generic.List[string]) }
            $packages.Add($p); $inDeps = $false; continue
        }
        if ($null -eq $p) { continue }
        if ($inDeps) {
            if ($line -eq ']') { $inDeps = $false; continue }
            $d = $line.Trim(',').Trim().Trim('"')
            if ($d -ne '') { $p.Deps.Add($d) }
            continue
        }
        if ($line -match '^name\s*=\s*"([^"]*)"$') { $p.Name = $Matches[1] }
        elseif ($line -match '^version\s*=\s*"([^"]*)"$') { $p.Version = $Matches[1] }
        elseif ($line -match '^source\s*=\s*"([^"]*)"$') { $p.Source = $Matches[1] }
        elseif ($line -match '^checksum\s*=\s*"([^"]*)"$') { $p.Checksum = $Matches[1] }
        elseif ($line -match '^dependencies\s*=\s*\[\s*$') { $inDeps = $true }
        elseif ($line -match '^dependencies\s*=\s*\[(.*)\]$') {
            foreach ($d in ($Matches[1] -split ',')) { $d = $d.Trim().Trim('"'); if ($d -ne '') { $p.Deps.Add($d) } }
        }
    }
    return ,$packages
}

# A baseline's own reading: a git pin is a rev, locked to its full commit with
# no checksum; a registry pin is one exact version, locked to a registry with
# the crate's checksum. Anything else is a pin that moves.
function Get-PinProblems([string]$spec, [string]$source, [string]$checksum) {
    $out = New-Object System.Collections.Generic.List[string]
    $git = [regex]::Match($spec, '^\{\s*git\s*=\s*"[^"]+"\s*,\s*rev\s*=\s*"([0-9a-f]{7,40})"\s*\}$')
    $exact = [regex]::Match($spec, '^"=([0-9]+\.[0-9]+\.[0-9]+)"$')
    if ($git.Success) {
        $rev = $git.Groups[1].Value
        if ($source -notmatch ('^git\+[^?]+\?rev=' + $rev + '#' + $rev + '[0-9a-f]{' + (40 - $rev.Length) + '}$')) { $out.Add("the baseline's git pin, rev $rev, is not locked to that commit in full: $source") }
        if ($checksum -ne '') { $out.Add("the baseline's git pin carries a checksum, which a git source never has: $checksum") }
    } elseif ($exact.Success) {
        if (-not $source.StartsWith('registry+')) { $out.Add("the baseline's registry pin, =$($exact.Groups[1].Value), is not locked to a registry: $source") }
        if ($checksum -notmatch '^[0-9a-f]{64}$') { $out.Add("the baseline's registry pin has no checksum of the crate, 64 hex digits: '$checksum'") }
    } else {
        $out.Add("the baseline pins vla-lang as $spec, neither a git rev nor one exact version: a branch, a tag or a range moves")
    }
    return ,$out
}

# Every problem of the tree at $dir, one line each.
function Get-Problems([string]$dir) {
    $out = New-Object System.Collections.Generic.List[string]
    # 0. The baseline itself, before the files are held to it.
    foreach ($p in (Get-PinProblems $langSpec $langSource $langChecksum)) { $out.Add($p) }
    $ws = Join-Path $dir 'Cargo.toml'
    $eng = Join-Path (Join-Path $dir 'engine') 'Cargo.toml'
    $lock = Join-Path $dir 'Cargo.lock'
    foreach ($f in @($ws, $eng, $lock)) {
        if (-not (Test-Path -LiteralPath $f)) { $out.Add("missing file: $f"); return ,$out }
    }

    # 1. The workspace's table.
    $wsTables = Get-Tables $ws
    # @() around the if: a list of one returned through an expression is
    # unrolled to its string, and [0] would then read a character.
    $wsDeps = @(if ($wsTables.Contains('workspace.dependencies')) { $wsTables['workspace.dependencies'] })
    if ($wsDeps.Count -ne 1) {
        $out.Add("Cargo.toml: [workspace.dependencies] holds $($wsDeps.Count) entr$(if ($wsDeps.Count -eq 1) { 'y' } else { 'ies' }); AD-5 allows one, vla-lang: $($wsDeps -join ' | ')")
    }
    $lang = @($wsDeps | Where-Object { $_ -match '^vla-lang\s*=' })
    if ($lang.Count -ne 1) {
        $out.Add('Cargo.toml: [workspace.dependencies] does not pin vla-lang once')
    } else {
        $spec = ($lang[0] -replace '^vla-lang\s*=\s*', '')
        if ((Squeeze $spec) -cne (Squeeze $langSpec)) {
            $shape = if ($spec -match 'branch\s*=') { 'a branch, which moves' } elseif ($spec -match 'tag\s*=') { 'a tag, which can be moved' } elseif ($spec -match '^"[^=]') { 'a range of versions, which moves' } else { 'another pin' }
            $out.Add("Cargo.toml: vla-lang is pinned as $spec, $shape; the baseline is $langSpec")
        }
    }

    # 2. The engine's tables.
    $engTables = Get-Tables $eng
    $engDeps = @(if ($engTables.Contains('dependencies')) { $engTables['dependencies'] })
    if ($engDeps.Count -ne 1 -or (Squeeze $engDeps[0]) -cne 'vla-lang.workspace=true') {
        $out.Add("engine/Cargo.toml: [dependencies] holds $($engDeps.Count) line(s), where AD-5 allows one, vla-lang.workspace = true: $($engDeps -join ' | ')")
    }
    foreach ($t in $engTables.Keys) {
        if ($t -ne 'dependencies' -and $t -match 'dependencies') { $out.Add("engine/Cargo.toml: a [$t] table; the engine depends on the language crate and nothing else, its tests and its build included") }
    }

    # 3. The lock.
    $packages = Get-Packages $lock
    $names = @($packages | ForEach-Object { $_.Name })
    if ($packages.Count -ne 2) { $out.Add("Cargo.lock: $($packages.Count) package(s), $($names -join ', '); AD-5 allows two, alonzo and vla-lang") }
    $alonzo = @($packages | Where-Object { $_.Name -ceq 'alonzo' })
    if ($alonzo.Count -ne 1) { $out.Add('Cargo.lock: no single alonzo package') }
    else {
        if ($alonzo[0].Source -ne '') { $out.Add("Cargo.lock: alonzo has a source, $($alonzo[0].Source); it is the workspace's own") }
        if (($alonzo[0].Deps -join ',') -cne 'vla-lang') { $out.Add("Cargo.lock: alonzo depends on $($alonzo[0].Deps -join ', '); AD-5 allows vla-lang alone") }
    }
    $vla = @($packages | Where-Object { $_.Name -ceq 'vla-lang' })
    if ($vla.Count -ne 1) { $out.Add('Cargo.lock: no single vla-lang package') }
    else {
        if ($vla[0].Source -cne $langSource) { $out.Add("Cargo.lock: vla-lang resolves to $($vla[0].Source); the baseline is $langSource") }
        if ($vla[0].Checksum -cne $langChecksum) { $out.Add("Cargo.lock: vla-lang's checksum is '$($vla[0].Checksum)'; the baseline is '$langChecksum'") }
        $exact = [regex]::Match($langSpec, '^"=([0-9]+\.[0-9]+\.[0-9]+)"$')
        if ($exact.Success -and $vla[0].Version -cne $exact.Groups[1].Value) { $out.Add("Cargo.lock: vla-lang is locked at version $($vla[0].Version), where the pin is exactly $($exact.Groups[1].Value)") }
        if ($vla[0].Deps.Count -gt 0) { $out.Add("Cargo.lock: vla-lang depends on $($vla[0].Deps -join ', '); the language crate has no dependency") }
        if ($vla[0].Source.StartsWith('registry+') -and $vla[0].Checksum -eq '') { $out.Add('Cargo.lock: vla-lang comes from a registry with no checksum') }
    }

    # 4. AD-1, told in its own line: a table's line or a locked package, never
    #    a comment, since the manifests' comments name the core to say why.
    foreach ($pair in @(@('Cargo.toml', $wsTables), @('engine/Cargo.toml', $engTables))) {
        foreach ($t in $pair[1].Keys) {
            foreach ($l in $pair[1][$t]) {
                if ($l -match 'frazaro-core') { $out.Add("$($pair[0]): [$t] names frazaro-core, $l; the engine consumes vla-lang and never Frazaro's core (AD-1)") }
            }
        }
    }
    if ($names -contains 'frazaro-core') { $out.Add("Cargo.lock: locks frazaro-core; the engine consumes vla-lang and never Frazaro's core (AD-1)") }
    return ,$out
}

if ($Control) {
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ('alonzo_deps_' + [System.IO.Path]::GetRandomFileName())
    New-Item -ItemType Directory -Path (Join-Path $tmp 'engine') -Force | Out-Null
    $verdicts = New-Object System.Collections.Generic.List[string]
    $ok = $true
    try {
        $files = @{ 'Cargo.toml' = 'Cargo.toml'; 'engine/Cargo.toml' = 'engine/Cargo.toml'; 'Cargo.lock' = 'Cargo.lock' }
        $texts = @{}
        foreach ($k in $files.Keys) { $texts[$k] = [System.IO.File]::ReadAllText((Join-Path $Root $files[$k])) }
        function Write-Copy($t) {
            foreach ($k in $t.Keys) { [System.IO.File]::WriteAllText((Join-Path $tmp $k), $t[$k], (New-Object System.Text.UTF8Encoding($false))) }
        }
        Write-Copy $texts
        $clean = Get-Problems $tmp
        if ($clean.Count -eq 0) { $verdicts.Add('the copy as it stands: passes, as it should') }
        else { $ok = $false; $verdicts.Add("the copy as it stands: FAILED but should pass: $($clean -join ' | ')") }

        $branchSpec = '{ git = "https://github.com/Spreadsheet-Company/Frazaro", branch = "main" }'
        $mutants = @(
            @{ Name = 'a second dependency in the engine';  File = 'engine/Cargo.toml'; From = 'vla-lang.workspace = true'; To = "vla-lang.workspace = true`nserde = `"1`""; Want = 'engine/Cargo.toml: [dependencies] holds 2 line(s)' },
            @{ Name = 'a [dev-dependencies] table';         File = 'engine/Cargo.toml'; From = 'vla-lang.workspace = true'; To = "vla-lang.workspace = true`n`n[dev-dependencies]`nproptest = `"1`""; Want = 'a [dev-dependencies] table' },
            @{ Name = 'the pin moved to a branch';          File = 'Cargo.toml';        From = "vla-lang = $langSpec";     To = "vla-lang = $branchSpec"; Want = 'a branch, which moves' },
            @{ Name = 'a range pin';                        File = 'Cargo.toml';        From = "vla-lang = $langSpec";     To = 'vla-lang = "0.8"'; Want = 'a range of versions, which moves' },
            @{ Name = 'frazaro-core in the lock';           File = 'Cargo.lock';        From = '[[package]]';              To = "[[package]]`nname = `"frazaro-core`"`nversion = `"0.8.0`"`n`n[[package]]"; Want = "Cargo.lock: locks frazaro-core; the engine consumes vla-lang and never Frazaro's core (AD-1)" },
            @{ Name = 'a second entry in the workspace''s table'; File = 'Cargo.toml';   From = "vla-lang = $langSpec";     To = "vla-lang = $langSpec`nfrazaro-core = `"=0.8.0`""; Want = 'Cargo.toml: [workspace.dependencies] holds 2 entries' }
        )
        # The lock's mutants by the pin's kind, read off the baseline: a git
        # pin's commit, or a registry pin's version and checksum.
        $exactVersion = ([regex]::Match($langSpec, '^"=([0-9]+\.[0-9]+\.[0-9]+)"$')).Groups[1].Value
        if ($exactVersion -ne '') {
            $mutants += @{ Name = 'the lock at another version';    File = 'Cargo.lock'; From = "version = `"$exactVersion`""; To = 'version = "0.8.99"'; Want = 'Cargo.lock: vla-lang is locked at version 0.8.99' }
            $mutants += @{ Name = 'the lock with another checksum'; File = 'Cargo.lock'; From = $langChecksum; To = ('0' * 64); Want = "Cargo.lock: vla-lang's checksum is" }
        } else {
            $commit = ([regex]::Match($langSource, '#([0-9a-f]{40})$')).Groups[1].Value
            $mutants += @{ Name = 'the lock at another commit';     File = 'Cargo.lock'; From = $commit; To = ('0' * 40); Want = 'Cargo.lock: vla-lang resolves to' }
        }
        foreach ($m in $mutants) {
            $t = @{}
            foreach ($k in $texts.Keys) { $t[$k] = $texts[$k] }
            $hits = ([regex]::Matches($t[$m.File], [regex]::Escape($m.From))).Count
            if ($hits -lt 1) { $ok = $false; $verdicts.Add("$($m.Name): the anchor is not in $($m.File)"); continue }
            $idx = $t[$m.File].IndexOf($m.From)
            $t[$m.File] = $t[$m.File].Substring(0, $idx) + $m.To + $t[$m.File].Substring($idx + $m.From.Length)
            if ($t[$m.File] -ceq $texts[$m.File]) { $ok = $false; $verdicts.Add("$($m.Name): the mutant did not apply"); continue }
            Write-Copy $t
            $problems = Get-Problems $tmp
            $hit = @($problems | Where-Object { $_.Contains($m.Want) }).Count -gt 0
            if ($problems.Count -gt 0 -and $hit) { $verdicts.Add("$($m.Name): fails, as it should ($($problems.Count): $($problems -join ' | '))") }
            elseif ($problems.Count -eq 0) { $ok = $false; $verdicts.Add("$($m.Name): PASSED but should fail") }
            else { $ok = $false; $verdicts.Add("$($m.Name): fails, but without '$($m.Want)': $($problems -join ' | ')") }
        }

        # The baseline's own reading, asked of baselines written here: both
        # kinds pass, and a baseline that moves fails.
        $registry = 'registry+https://github.com/rust-lang/crates.io-index'
        $baselines = @(
            @{ Name = 'a git baseline, f5dc344''s'; Pin = @('{ git = "https://github.com/Spreadsheet-Company/Frazaro", rev = "f5dc344" }', 'git+https://github.com/Spreadsheet-Company/Frazaro?rev=f5dc344#f5dc344aeae5e3efdad03b6a7dbf7b1783e313fe', ''); Want = '' },
            @{ Name = 'a registry baseline';               Pin = @('"=0.8.1"', $registry, ('ab' * 32)); Want = '' },
            @{ Name = 'a baseline moved to a range';       Pin = @('"0.8"', $registry, ('ab' * 32)); Want = 'neither a git rev nor one exact version' },
            @{ Name = 'a baseline moved to a branch';      Pin = @($branchSpec, ('git+https://github.com/Spreadsheet-Company/Frazaro?branch=main#' + ('ab' * 20)), ''); Want = 'neither a git rev nor one exact version' },
            @{ Name = 'a registry baseline with no checksum'; Pin = @('"=0.8.1"', $registry, ''); Want = 'no checksum of the crate' }
        )
        foreach ($b in $baselines) {
            $problems = Get-PinProblems $b.Pin[0] $b.Pin[1] $b.Pin[2]
            $hit = @($problems | Where-Object { $_.Contains($b.Want) }).Count -gt 0
            if ($b.Want -eq '') {
                if ($problems.Count -eq 0) { $verdicts.Add("$($b.Name): passes, as it should") }
                else { $ok = $false; $verdicts.Add("$($b.Name): FAILED but should pass: $($problems -join ' | ')") }
            } elseif ($problems.Count -gt 0 -and $hit) { $verdicts.Add("$($b.Name): fails, as it should ($($problems -join ' | '))") }
            elseif ($problems.Count -eq 0) { $ok = $false; $verdicts.Add("$($b.Name): PASSED but should fail") }
            else { $ok = $false; $verdicts.Add("$($b.Name): fails, but without '$($b.Want)': $($problems -join ' | ')") }
        }
    } finally {
        Remove-Item -Recurse -Force -LiteralPath $tmp -ErrorAction SilentlyContinue
    }
    foreach ($v in $verdicts) { Write-Host ('control: ' + $v) }
    if ($ok) {
        Write-Host "OK: control: the copy passes and $($mutants.Count) mutants fail, each for its own reason; of $($baselines.Count) baselines, the git one and the registry one pass and $($baselines.Count - 2) fail"
        exit 0
    }
    Write-Host 'FAIL: control: the reading did not behave as the header says'
    exit 1
}

$problems = Get-Problems $Root
if ($problems.Count -gt 0) {
    Write-Host "FAIL: the engine's dependencies are not AD-5's; $($problems.Count) problem(s)"
    foreach ($p in $problems) { Write-Host "  ! $p" }
    exit 1
}
$checksumText = if ($langChecksum -ne '') { ", checksum $langChecksum" } else { '' }
Write-Host "OK: the engine depends on vla-lang alone, pinned at $langSpec and locked at $langSource$checksumText; frazaro-core named nowhere (AD-1, AD-5)"
exit 0
