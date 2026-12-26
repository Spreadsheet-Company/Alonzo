<#
check_web_offline.ps1 - the viewport's page loads nothing, links nowhere, and
is filled from the viewport's source and the fixtures through placeholders,
each in its place.

WHY: the twin of Frazaro's check of the same name (KERNEL.5, laid here;
docs/SPEC.md section 8.3: the shim draws the record through the viewport and
never calls fetch). The page, web/index.template.html, is one HTML file that
runs from disk, and its whole promise is SD-13 in a browser: it reads nothing
from the network and writes nothing anywhere but a person's keymap, kept when
they apply it, in the browser's storage for pages (ENGINE.23, the owner's
word). The engine it will carry
cannot phone home, since its import section is held to an allowlist read
off the artifact (tools/check_host_imports.ps1); this check holds the page
around it to the same doctrine, on every push, so that a script tag, a
stylesheet, a font, an image, a link or a fetch cannot quietly make the page
need a network the day someone adds one for convenience. Unlike Frazaro's
page, this one has no link at all: there is no allowed anchor, and a bare
address fails as any other reaching out does.

WHAT IT HOLDS, on web/index.template.html (the source) and the three
scripts the builder inlines into the page, so that their text is the page's
code: web/viewport.js, web/fake.js and web/host.js (ENGINE.1): no external
reference of any kind - script, link, img, iframe, form, anchor, @import,
url(), http(s)://, fetch, XMLHttpRequest, WebSocket, EventSource,
sendBeacon, dynamic import, importScripts; a charset declaration;
{{VIEWPORT_JS}}, {{FAKE_JS}}, {{HOST_JS}} and {{ALONZO_WASM}} exactly once
each; and since ENGINE.15 {{BLOCKS}} exactly once and no place naming a
file, {{KIND:name}}: the template names no game's file, and its builder
writes every text the page holds as a block at {{BLOCKS}}, so that any
game's builder fills the same template. When web/index.html exists beside
the template, its markup is held to the same list of tags (a record or a
cartridge cannot spell a tag), no placeholder is left in it, and its blocks
are the folders' files both ways: each cartridge
(cartridges/<name>/<name>.vla), its source, replay and golden beside it
(<name>.source.vla, <name>.replay.vla, <name>.golden.vla), each library
(cartridges/<name>.vla) and each record (web/fixtures/<name>.vla) a block of
its kind and name, and each such block a file, so a built page is whole and
the page and its sources cannot drift apart. Since ENGINE.16 a cartridge's
hand, <name>.hand.js beside it, is a block too, hand-<name>, the one block
that is a script the page runs, so each hand's source is held to the code
tokens the three scripts are held to, and to no eval and no Function, since
the page runs nothing it was handed as text.

SINCE ENGINE.4 (2026-10-10; docs/REARVIEW.md, decision 11): docs/CHARTER.md section 8
builds no sound synthesizer beyond the Web Audio graph's own nodes, and the
Audio device is an oscillator and a gain a voice, scheduled from the cells.
So the host's source, web/host.js, names none of the Web Audio calls that
would make samples of the host's own or reach past those nodes:
createScriptProcessor, AudioWorklet (and audioWorklet), createBuffer (and so
createBufferSource), createPeriodicWave, createMediaElementSource,
createMediaStreamSource, getUserMedia and addModule. The list is held on the
shim alone: the page's oracle reads a render's samples to measure it.

SINCE ENGINE.23's second slice (2026-10-16; docs/REARVIEW.md, decision 8, the
owner's word): the page writes one thing, a person's keymap, through the
browser's storage for pages, localStorage, which the template names once, in
browserStore(), and nothing else names. No source names another store:
sessionStorage, indexedDB, openDatabase, document.cookie, cookieStore, the
Cache API's caches., navigator.storage (its quota and its private file
system), or showSaveFilePicker and showDirectoryPicker, which write a
person's files; and no script and no hand names localStorage. So the amended
promise is held as the old one was: a store added for convenience fails here
by its name.

-Control proves the check on scratch copies of the template and the
scripts: the real set passes; a template with a script tag's src appended,
one with a fetch call, one with the viewport's placeholder removed, one with
an anchor appended, one with an image, a viewport source with a fetch call
appended and a host source with a fetch call appended must each fail; since
ENGINE.4 a host source with each of the eight Web Audio names planted, one a
copy, each failing by its name; and since ENGINE.15 a template with a place
naming a file appended and one with the BLOCKS place removed, and, over a
page tools/build_web.ps1 builds in a scratch folder, which passes, that page
without Life's cartridge block, with a block for a library the folder does
not hold, without the input card's golden block, and the template itself
standing as a built page, its places left; and since ENGINE.16 that page
without Kairos's hand block, a hand whose source calls fetch, and one whose
source calls eval; and since ENGINE.23's second slice a template naming
sessionStorage, one naming localStorage a second time, a host source naming
localStorage, and a hand whose source names indexedDB: twenty-eight mutants;
since ENGINE.5 a template naming showSaveFilePicker a second time and a host
source naming it: thirty; since ENGINE.38 a template naming indexedDB a second
time and a host source naming navigator.locks: thirty-two; since CART.5's
fifth slice a template naming requestMIDIAccess a second time, one naming
sysex, a host source naming requestMIDIAccess and a hand whose source names
it: thirty-six.

SINCE ENGINE.5 (docs/REARVIEW.md, ENGINE.5): the page writes one thing more,
a file the person saves, through the browser's save picker where it has one
and a download elsewhere, by showSaveFilePicker, createObjectURL and
revokeObjectURL, which the template names once each, in personFile(), and
nothing else names; the download's object URL is no address on any network,
so these names are set aside before 'url(' is looked for. The promise the
page states: it writes nothing anywhere but a person's keys, kept in the
browser, and the files a person saves.

SINCE ENGINE.49 (docs/REARVIEW.md, ENGINE.49): a save of a file a cartridge
reads is written into the file a person opened, through the handle the
browser's open picker gave, so that picker is a way to a write too:
showOpenFilePicker is named once, in personFile(), with the three above, and
nothing else names it. The promise stands as it is stated: the file written is
one the person chose, at an open or at a save, and the browser asks before the
page first changes it.

SINCE ENGINE.38 (docs/REARVIEW.md, ENGINE.38; the owner's word of 2026-10-30):
the page writes one thing more, a person's unsaved work, kept in the browser's
database for pages, indexedDB, under Web Locks, navigator.locks, so that a tab
closed or crashed costs nothing: by default where the page is hosted, and from
disk only at the person's word, since any page opened from disk can read what
the browser keeps for files (measured in Chrome and Firefox). The template
names each once, in workStore(), and nothing else names either; every other
store stays named here and banned. The promise the page states: "Nothing you
type leaves this machine. Unsaved work stays in this browser until you save or
discard it."

SINCE CART.5's fifth slice (2026-12-25; docs/REARVIEW.md, CART.5, the MIDI
port; docs/SPEC.md section 3.14): the page reaches one device more, the MIDI
ports the browser lets it use, a local device and not the network (SD-13),
and only after a person's press of MIDI on. The browser's call for them,
requestMIDIAccess, is named once, in the template's midiPort(), and nothing
else names it: the host is handed the call and never names it, so a script
or a hand that reaches for a port fails here by the name. And nothing names
sysex, the option that asks the browser for the system's exclusive messages,
by which a device's settings are read and written: the page asks for notes
and controllers alone.

House style (tools/check_*.ps1): PowerShell 5.1, host-free, no network;
exit 0 clean, exit 1 with every problem named.

Usage:  powershell -File tools\check_web_offline.ps1
        powershell -File tools\check_web_offline.ps1 -Control
#>
param(
    [switch]$Control
)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$templatePath = Join-Path $repoRoot 'web/index.template.html'
$scriptPath = Join-Path $repoRoot 'web/viewport.js'
$fakePath = Join-Path $repoRoot 'web/fake.js'
$hostPath = Join-Path $repoRoot 'web/host.js'
$builtPath = Join-Path $repoRoot 'web/index.html'
$fixturesDir = Join-Path $repoRoot 'web/fixtures'
$cartridgesDir = Join-Path $repoRoot 'cartridges'

# Markup that reaches out: held on the template and on a built page alike.
# There is no allowed anchor on this page, so '<a href' is forbidden outright.
$tagTokens = @('<script src', '<script type="module" src', '<link ', '<img ', '<iframe', '<form', '<a href', '<video', '<audio', '<source', '<object', '<embed', '<meta http-equiv="refresh"')
# Code and style that reach out: held on the template and on the viewport's
# source, which the builder inlines into the page.
$codeTokens = @('fetch(', 'XMLHttpRequest', 'WebSocket', 'EventSource', 'sendBeacon', 'import(', 'importScripts', '@import', 'url(', 'http://', 'https://')
# The Web Audio names the host's source never holds (ENGINE.4; docs/CHARTER.md section 8): a sample of its own
# (a script processor, a worklet, a buffer, a periodic wave) or a reach past the graph's nodes (a media
# element or stream, the microphone, a module fetched by address). Compared without case, as the code tokens are.
$shimAudioTokens = @('createScriptProcessor', 'AudioWorklet', 'createBuffer', 'createPeriodicWave', 'createMediaElementSource', 'createMediaStreamSource', 'getUserMedia', 'addModule')
# The placeholders the builder fills once each: the three scripts, the engine's module and the blocks (ENGINE.15).
$viewportPlaceholder = '{{VIEWPORT_JS}}'
$blocksPlaceholder = '{{BLOCKS}}'
$oncePlaceholders = @($viewportPlaceholder, '{{FAKE_JS}}', '{{HOST_JS}}', '{{ALONZO_WASM}}', $blocksPlaceholder)
# A place naming a file, which the template no longer has (ENGINE.15).
$namedPlace = '\{\{[A-Z]+:[^}]*\}\}'
# A hand's source runs as the page's code (ENGINE.16): the code tokens, and no text made code.
$handEval = '\beval\s*\(|\bFunction\s*\('
# The stores (ENGINE.23's second slice, decision 8): the page writes a person's keymap alone, through localStorage, which
# the template names once and nothing else names; no source names any other store. Compared without case.
$storageTokens = @('sessionStorage', 'openDatabase', 'document.cookie', 'cookieStore', 'caches.', 'navigator.storage', 'showDirectoryPicker')
$keptStore = 'localStorage'
# A person's file (ENGINE.5): the save picker and the download's object URL, each named once, in the template's
# personFile(), and nowhere else; set aside before the code tokens are looked for, an object URL being no address.
# Since ENGINE.49 the open picker with them, its handle a way to a write, a save into the file opened.
$keptFile = @('showSaveFilePicker', 'showOpenFilePicker', 'createObjectURL', 'revokeObjectURL')
# A person's unsaved work (ENGINE.38): the browser's database for pages and its Web Locks, each named once, in the
# template's workStore(), and nowhere else.
$keptWork = @('indexedDB', 'navigator.locks')
# The MIDI port (CART.5's fifth slice): the browser's call for its MIDI ports, named once, in the template's midiPort(),
# and nowhere else; and the option that asks for the system's exclusive messages, named nowhere. Compared without case.
$keptMidi = @('requestMIDIAccess')
$midiTokens = @('sysex')

function Get-FixtureNames([string]$dir) {
    $names = @()
    if (Test-Path -LiteralPath $dir) {
        foreach ($f in (Get-ChildItem -LiteralPath $dir -Filter '*.vla' -File | Sort-Object Name)) { $names += [System.IO.Path]::GetFileNameWithoutExtension($f.Name) }
    }
    return ,$names
}
# A cartridge is a folder holding its file of the same name: cartridges/life/life.vla.
function Get-CartridgeNames([string]$dir) {
    $names = @()
    if (Test-Path -LiteralPath $dir) {
        foreach ($d in (Get-ChildItem -LiteralPath $dir -Directory | Sort-Object Name)) { if (Test-Path -LiteralPath (Join-Path $d.FullName ($d.Name + '.vla'))) { $names += $d.Name } }
    }
    return ,$names
}
# A cartridge's source, replay or golden stands beside it: cartridges/life/life.source.vla (SPEC.3),
# cartridges/inputcard/inputcard.replay.vla and inputcard.golden.vla (ENGINE.3's second slice).
function Get-BesideNames([string]$dir, [string]$suffix) {
    $names = @()
    if (Test-Path -LiteralPath $dir) {
        foreach ($d in (Get-ChildItem -LiteralPath $dir -Directory | Sort-Object Name)) { if (Test-Path -LiteralPath (Join-Path $d.FullName ($d.Name + $suffix))) { $names += $d.Name } }
    }
    return ,$names
}
# A library is a file of cartridges/ itself: cartridges/common.vla (SPEC.3).
function Get-LibraryNames([string]$dir) {
    $names = @()
    if (Test-Path -LiteralPath $dir) {
        foreach ($f in (Get-ChildItem -LiteralPath $dir -Filter '*.vla' -File | Sort-Object Name)) { $names += [System.IO.Path]::GetFileNameWithoutExtension($f.Name) }
    }
    return ,$names
}
# The blocks a page's folders owe it, by kind and name: cartridge-life, source-life, library-common ...
function Get-OwedBlocks([string]$cartridges, [string]$fixtures) {
    $owed = @{}
    foreach ($n in (Get-CartridgeNames $cartridges)) { $owed['cartridge-' + $n] = $cartridges }
    foreach ($n in (Get-BesideNames $cartridges '.source.vla')) { $owed['source-' + $n] = $cartridges }
    foreach ($n in (Get-BesideNames $cartridges '.replay.vla')) { $owed['replay-' + $n] = $cartridges }
    foreach ($n in (Get-BesideNames $cartridges '.golden.vla')) { $owed['golden-' + $n] = $cartridges }
    foreach ($n in (Get-BesideNames $cartridges '.hand.js')) { $owed['hand-' + $n] = $cartridges }
    foreach ($n in (Get-LibraryNames $cartridges)) { $owed['library-' + $n] = $cartridges }
    foreach ($n in (Get-FixtureNames $fixtures)) { $owed['fixture-' + $n] = $fixtures }
    return $owed
}

function Test-Template([string]$path, [string]$script, [string]$fake = $fakePath, [string]$hostjs = $hostPath) {
    $problems = @()
    $text = [System.IO.File]::ReadAllText($path)
    $lower = $text.ToLowerInvariant()
    $scanned = $lower
    foreach ($k in $keptFile) { $scanned = $scanned.Replace($k.ToLowerInvariant(), '') }
    foreach ($t in ($tagTokens + $codeTokens)) {
        if ($scanned.Contains($t.ToLowerInvariant())) { $problems += ("the template reaches out: '{0}'" -f $t) }
    }
    # A person's file, written through each of its names once, in personFile() (ENGINE.5).
    foreach ($k in $keptFile) {
        $nk = ([regex]::Matches($lower, [regex]::Escape($k.ToLowerInvariant()))).Count
        if ($nk -ne 1) { $problems += ("the template names {0} {1} time(s), where the page writes a person's file through it in one place, personFile() (ENGINE.5)" -f $k, $nk) }
    }
    # A person's unsaved work, kept through each of its names once, in workStore() (ENGINE.38).
    foreach ($k in $keptWork) {
        $nk = ([regex]::Matches($lower, [regex]::Escape($k.ToLowerInvariant()))).Count
        if ($nk -ne 1) { $problems += ("the template names {0} {1} time(s), where the page keeps a person's unsaved work through it in one place, workStore() (ENGINE.38)" -f $k, $nk) }
    }
    # The MIDI ports, asked for through the browser's one call once, in midiPort() (CART.5's fifth slice), and never
    # the system's exclusive messages.
    foreach ($k in $keptMidi) {
        $nk = ([regex]::Matches($lower, [regex]::Escape($k.ToLowerInvariant()))).Count
        if ($nk -ne 1) { $problems += ("the template names {0} {1} time(s), where the page asks the browser for its MIDI ports in one place, midiPort(), at a person's press (CART.5's fifth slice)" -f $k, $nk) }
    }
    foreach ($t in $midiTokens) {
        if ($lower.Contains($t.ToLowerInvariant())) { $problems += ("the template names '{0}', the system's exclusive messages, which the page never asks the browser to read or send (CART.5's fifth slice)" -f $t) }
    }
    if (-not $lower.Contains('<meta charset="utf-8">')) { $problems += 'no <meta charset="utf-8">' }
    # The one store, the keymap's, named once (ENGINE.23); no other named.
    foreach ($t in $storageTokens) {
        if ($lower.Contains($t.ToLowerInvariant())) { $problems += ("the template names '{0}', a store the page never writes; it writes a person's keymap alone, through its one {1} (ENGINE.23)" -f $t, $keptStore) }
    }
    $kept = ([regex]::Matches($lower, [regex]::Escape($keptStore.ToLowerInvariant()))).Count
    if ($kept -ne 1) { $problems += ("the template names {0} {1} time(s), where the page writes a person's keymap through it in one place, browserStore() (ENGINE.23)" -f $keptStore, $kept) }
    foreach ($ph in $oncePlaceholders) {
        $n = ([regex]::Matches($text, [regex]::Escape($ph))).Count
        if ($n -ne 1) { $problems += ("placeholder {0} appears {1} time(s), and the template has one place for it" -f $ph, $n) }
    }
    # The template names no file (ENGINE.15): every text the page holds is a block the builder writes.
    foreach ($m in [regex]::Matches($text, $namedPlace)) { $problems += ("the template names a file at {0}; every text the page holds is a block its builder writes at {1}" -f $m.Value, $blocksPlaceholder) }
    # The scripts' sources: the code tokens, since each is the page's code once inlined.
    foreach ($pair in @(@("the viewport's source", $script), @("the fake module's source", $fake), @("the host's source", $hostjs))) {
        if (-not (Test-Path -LiteralPath $pair[1])) { $problems += ("no file for {0} at {1}" -f $pair[0], $pair[1]); continue }
        $js = [System.IO.File]::ReadAllText($pair[1]).ToLowerInvariant()
        foreach ($t in $codeTokens) {
            if ($js.Contains($t.ToLowerInvariant())) { $problems += ("{0} reaches out: '{1}'" -f $pair[0], $t) }
        }
        foreach ($t in ($storageTokens + @($keptStore) + $keptFile + $keptWork)) {
            if ($js.Contains($t.ToLowerInvariant())) { $problems += ("{0} names '{1}', and the page writes nothing but a person's keymap, through the template's one {2} (ENGINE.23), a person's file, through its one personFile() (ENGINE.5), and a person's unsaved work, through its one workStore() (ENGINE.38)" -f $pair[0], $t, $keptStore) }
        }
        foreach ($t in ($keptMidi + $midiTokens)) {
            if ($js.Contains($t.ToLowerInvariant())) { $problems += ("{0} names '{1}', and the page asks the browser for its MIDI ports in one place, the template's midiPort(), and never for the system's exclusive messages (CART.5's fifth slice)" -f $pair[0], $t) }
        }
        if ($pair[1] -ne $hostjs) { continue }
        foreach ($t in $shimAudioTokens) {
            if ($js.Contains($t.ToLowerInvariant())) { $problems += ("{0} names '{1}', a sound of the host's own or a reach past the Web Audio graph's own nodes, its oscillators, gains, filters, delays and panners, which docs/CHARTER.md section 8 builds no part of (ENGINE.4; CART.5's third slice)" -f $pair[0], $t) }
        }
    }
    # Returned without the comma, as Frazaro's twin returns it: the callers wrap the result in @().
    return $problems
}

# The hands' sources (ENGINE.16), cartridges/<name>/<name>.hand.js: each is the page's code once its block runs.
function Test-Hands([string]$cartridges = $cartridgesDir) {
    $problems = @()
    foreach ($n in (Get-BesideNames $cartridges '.hand.js')) {
        $path = Join-Path (Join-Path $cartridges $n) ($n + '.hand.js')
        $js = [System.IO.File]::ReadAllText($path)
        $lower = $js.ToLowerInvariant()
        foreach ($t in $codeTokens) { if ($lower.Contains($t.ToLowerInvariant())) { $problems += ("the hand of {0} reaches out: '{1}'" -f $n, $t) } }
        if ([regex]::IsMatch($js, $handEval)) { $problems += ("the hand of {0} makes code of a text: '{1}'" -f $n, [regex]::Match($js, $handEval).Value) }
        foreach ($t in ($storageTokens + @($keptStore) + $keptFile + $keptWork)) { if ($lower.Contains($t.ToLowerInvariant())) { $problems += ("the hand of {0} names '{1}', and the page writes nothing but a person's keymap, through the template's one {2} (ENGINE.23)" -f $n, $t, $keptStore) } }
        foreach ($t in ($keptMidi + $midiTokens)) { if ($lower.Contains($t.ToLowerInvariant())) { $problems += ("the hand of {0} names '{1}', and the page asks the browser for its MIDI ports in one place, the template's midiPort() (CART.5's fifth slice)" -f $n, $t) } }
    }
    return $problems
}

# A built page: its markup, no placeholder left, and its blocks the folders' files both ways (ENGINE.15).
function Test-Built([string]$path, [string]$cartridges = $cartridgesDir, [string]$fixtures = $fixturesDir) {
    $problems = @()
    $text = [System.IO.File]::ReadAllText($path)
    $lower = $text.ToLowerInvariant()
    foreach ($t in $tagTokens) {
        if ($lower.Contains($t.ToLowerInvariant())) { $problems += ("the built page reaches out: '{0}'" -f $t) }
    }
    foreach ($ph in $oncePlaceholders) {
        if ($text.Contains($ph)) { $problems += ("the built page has {0} left in it" -f $ph) }
    }
    foreach ($m in [regex]::Matches($text, $namedPlace)) { $problems += ("the built page has {0} left in it" -f $m.Value) }
    $held = @{}
    foreach ($m in [regex]::Matches($text, '<script type="text/plain" id="((cartridge|source|replay|golden|library|fixture)-[a-z0-9_-]+)"|<script id="(hand-[a-z0-9_-]+)"')) {
        $id = if ($m.Groups[1].Success) { $m.Groups[1].Value } else { $m.Groups[3].Value }
        if ($held.ContainsKey($id)) { $problems += ("the built page holds the block {0} twice" -f $id) }
        $held[$id] = $true
    }
    $owed = Get-OwedBlocks $cartridges $fixtures
    foreach ($id in @($owed.Keys | Sort-Object)) { if (-not $held.ContainsKey($id)) { $problems += ("{0} holds the file of the block {1}, and the built page holds no such block: build it again (tools/build_web.ps1)" -f $owed[$id], $id) } }
    foreach ($id in @($held.Keys | Sort-Object)) { if (-not $owed.ContainsKey($id)) { $problems += ("the built page holds the block {0}, and no file under {1} or {2} is it" -f $id, $cartridges, $fixtures) } }
    return $problems
}

if ($Control) {
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ('alonzo_weboff_' + [System.IO.Path]::GetRandomFileName())
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
        $utf8 = New-Object System.Text.UTF8Encoding($false)
        $text = [System.IO.File]::ReadAllText($templatePath)
        $js = [System.IO.File]::ReadAllText($scriptPath)
        $real = @(Test-Template $templatePath $scriptPath)
        $a = Join-Path $tmp 'a.html'; [System.IO.File]::WriteAllText($a, ($text + "`n<script src=""x.js""></script>`n"), $utf8)
        $b = Join-Path $tmp 'b.html'; [System.IO.File]::WriteAllText($b, ($text + "`n<script>fetch('x')</script>`n"), $utf8)
        $c = Join-Path $tmp 'c.html'; [System.IO.File]::WriteAllText($c, $text.Replace($viewportPlaceholder, ''), $utf8)
        $d = Join-Path $tmp 'd.html'; [System.IO.File]::WriteAllText($d, ($text + "`n<a href=""x.html"">x</a>`n"), $utf8)
        $e = Join-Path $tmp 'e.html'; [System.IO.File]::WriteAllText($e, ($text + "`n<img src=""data:image/png;base64,AAAA"">`n"), $utf8)
        $f = Join-Path $tmp 'f.html'; [System.IO.File]::WriteAllText($f, ($text + "`n{{CARTRIDGE:life}}`n"), $utf8)
        $gjs = Join-Path $tmp 'g.js'; [System.IO.File]::WriteAllText($gjs, ($js + "`nfetch('x');`n"), $utf8)
        if (([regex]::Matches($text, [regex]::Escape($blocksPlaceholder))).Count -ne 1) { Write-Output "FAIL: the place $blocksPlaceholder is not in the template exactly once"; exit 1 }
        $h = Join-Path $tmp 'h.html'; [System.IO.File]::WriteAllText($h, $text.Replace($blocksPlaceholder, ''), $utf8)
        $ijs = Join-Path $tmp 'i.js'; [System.IO.File]::WriteAllText($ijs, ([System.IO.File]::ReadAllText($hostPath) + "`nfetch('x');`n"), $utf8)
        $ra = @(Test-Template $a $scriptPath); $rb = @(Test-Template $b $scriptPath); $rc = @(Test-Template $c $scriptPath)
        $rd = @(Test-Template $d $scriptPath); $re = @(Test-Template $e $scriptPath)
        $rf = @(Test-Template $f $scriptPath); $rg = @(Test-Template $templatePath $gjs); $rh = @(Test-Template $h $scriptPath)
        $ri = @(Test-Template $templatePath $scriptPath $fakePath $ijs)
        $fHit = @($rf | Where-Object { $_ -like '*names a file at {{CARTRIDGE:life}}*' }).Count
        $hHit = @($rh | Where-Object { $_ -like '*{{BLOCKS}} appears 0 time(s)*' }).Count
        $iHit = @($ri | Where-Object { $_ -like "the host's source reaches out*" }).Count
        # ENGINE.23's second slice: a template naming sessionStorage, one naming localStorage a second time, and a host
        # source naming localStorage, each failing by its words
        $so = Join-Path $tmp 'so.html'; [System.IO.File]::WriteAllText($so, ($text + "`n<script>sessionStorage.setItem('x', '1');</script>`n"), $utf8)
        $sp = Join-Path $tmp 'sp.html'; [System.IO.File]::WriteAllText($sp, ($text + "`n<script>window.localStorage.setItem('x', '1');</script>`n"), $utf8)
        $sqjs = Join-Path $tmp 'sq.js'; [System.IO.File]::WriteAllText($sqjs, ([System.IO.File]::ReadAllText($hostPath) + "`nwindow.localStorage.setItem('x', '1');`n"), $utf8)
        $soHit = @(@(Test-Template $so $scriptPath) | Where-Object { $_ -like "the template names 'sessionStorage'*" }).Count
        $spHit = @(@(Test-Template $sp $scriptPath) | Where-Object { $_ -like 'the template names localStorage 2 time(s)*' }).Count
        $sqHit = @(@(Test-Template $templatePath $scriptPath $fakePath $sqjs) | Where-Object { $_ -like "the host's source names 'localStorage'*" }).Count
        # ENGINE.5: a template naming the save picker a second time, and a host source naming it, each failing by its words
        $fp = Join-Path $tmp 'fp.html'; [System.IO.File]::WriteAllText($fp, ($text + "`n<script>window.showSaveFilePicker();</script>`n"), $utf8)
        $fqjs = Join-Path $tmp 'fq.js'; [System.IO.File]::WriteAllText($fqjs, ([System.IO.File]::ReadAllText($hostPath) + "`nwindow.showSaveFilePicker();`n"), $utf8)
        $fpHit = @(@(Test-Template $fp $scriptPath) | Where-Object { $_ -like 'the template names showSaveFilePicker 2 time(s)*' }).Count
        $fqHit = @(@(Test-Template $templatePath $scriptPath $fakePath $fqjs) | Where-Object { $_ -like "the host's source names 'showSaveFilePicker'*" }).Count
        # ENGINE.38: a template naming the browser's database a second time, and a host source naming Web Locks, each
        # failing by its words
        $wr = Join-Path $tmp 'wr.html'; [System.IO.File]::WriteAllText($wr, ($text + "`n<script>window.indexedDB.open('x');</script>`n"), $utf8)
        $wsjs = Join-Path $tmp 'ws.js'; [System.IO.File]::WriteAllText($wsjs, ([System.IO.File]::ReadAllText($hostPath) + "`nnavigator.locks.request('x', function () {});`n"), $utf8)
        $wrHit = @(@(Test-Template $wr $scriptPath) | Where-Object { $_ -like 'the template names indexedDB 2 time(s)*' }).Count
        $wsHit = @(@(Test-Template $templatePath $scriptPath $fakePath $wsjs) | Where-Object { $_ -like "the host's source names 'navigator.locks'*" }).Count
        # CART.5's fifth slice: a template naming the browser's call for its MIDI ports a second time, one naming the
        # option for the system's exclusive messages, and a host source naming the call, each failing by its words
        $mp = Join-Path $tmp 'mp.html'; [System.IO.File]::WriteAllText($mp, ($text + "`n<script>navigator.requestMIDIAccess();</script>`n"), $utf8)
        $mq = Join-Path $tmp 'mq.html'; [System.IO.File]::WriteAllText($mq, ($text + "`n<script>var asked = { sysex: true };</script>`n"), $utf8)
        $mrjs = Join-Path $tmp 'mr.js'; [System.IO.File]::WriteAllText($mrjs, ([System.IO.File]::ReadAllText($hostPath) + "`nnavigator.requestMIDIAccess();`n"), $utf8)
        $mpHit = @(@(Test-Template $mp $scriptPath) | Where-Object { $_ -like 'the template names requestMIDIAccess 2 time(s)*' }).Count
        $mqHit = @(@(Test-Template $mq $scriptPath) | Where-Object { $_ -like "the template names 'sysex'*" }).Count
        $mrHit = @(@(Test-Template $templatePath $scriptPath $fakePath $mrjs) | Where-Object { $_ -like "the host's source names 'requestMIDIAccess'*" }).Count
        # ENGINE.15: a page built in the scratch folder, which passes, and four built pages that must not.
        $shell = if (Get-Command powershell.exe -ErrorAction SilentlyContinue) { 'powershell.exe' } else { 'pwsh' }
        $page = Join-Path $tmp 'page.html'
        $prev = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try { $null = & $shell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'build_web.ps1') -NoWasm -Out $page 2>&1; $code = $LASTEXITCODE } finally { $ErrorActionPreference = $prev }
        if ($code -ne 0 -or -not (Test-Path -LiteralPath $page)) { Write-Output 'FAIL: tools/build_web.ps1 could not build the control''s page'; exit 1 }
        $built = [System.IO.File]::ReadAllText($page)
        $realBuilt = @(Test-Built $page)
        function Remove-Block([string]$html, [string]$id) { return [regex]::Replace($html, '<script type="text/plain" id="' + [regex]::Escape($id) + '"[^>]*>[\s\S]*?</script>\n?', '') }
        $j = Join-Path $tmp 'j.html'; [System.IO.File]::WriteAllText($j, (Remove-Block $built 'cartridge-life'), $utf8)
        $k = Join-Path $tmp 'k.html'; [System.IO.File]::WriteAllText($k, $built.Replace('<script type="text/plain" id="alonzo-wasm">', '<script type="text/plain" id="library-nowhere" data-path="cartridges/nowhere.vla">x</script>' + "`n" + '<script type="text/plain" id="alonzo-wasm">'), $utf8)
        $l = Join-Path $tmp 'l.html'; [System.IO.File]::WriteAllText($l, $text, $utf8)
        $m = Join-Path $tmp 'm.html'; [System.IO.File]::WriteAllText($m, (Remove-Block $built 'golden-inputcard'), $utf8)
        $jApplied = ([System.IO.File]::ReadAllText($j)).Length -lt $built.Length
        $mApplied = ([System.IO.File]::ReadAllText($m)).Length -lt $built.Length
        $rj = @(Test-Built $j); $rk = @(Test-Built $k); $rl = @(Test-Built $l); $rm = @(Test-Built $m)
        $jHit = @($rj | Where-Object { $_ -like '*block cartridge-life, and the built page holds no such block*' }).Count
        $kHit = @($rk | Where-Object { $_ -like '*holds the block library-nowhere, and no file*' }).Count
        $lHit = @($rl | Where-Object { $_ -like '*has {{BLOCKS}} left in it*' }).Count
        $mHit = @($rm | Where-Object { $_ -like '*block golden-inputcard, and the built page holds no such block*' }).Count
        # ENGINE.16: the page without Kairos's hand block; a scratch copy of cartridges/ whose hand of Kairos calls
        # fetch, and one whose hand calls eval; the real hands pass first.
        $realHands = @(Test-Hands)
        $n2 = Join-Path $tmp 'n.html'; [System.IO.File]::WriteAllText($n2, [regex]::Replace($built, '<script id="hand-kairos"[^>]*>[\s\S]*?</script>\n?', ''), $utf8)
        $nApplied = ([System.IO.File]::ReadAllText($n2)).Length -lt $built.Length
        $nHit = @(@(Test-Built $n2) | Where-Object { $_ -like '*block hand-kairos, and the built page holds no such block*' }).Count
        $handPath = Join-Path $cartridgesDir 'kairos/kairos.hand.js'
        $handText = [System.IO.File]::ReadAllText($handPath)
        $handHits = New-Object System.Collections.Generic.List[string]
        $handsOk = $true
        foreach ($pl in @(@('fetch', "`n  fetch('x');", "the hand of kairos reaches out: 'fetch('"), @('eval', "`n  eval('1');", "the hand of kairos makes code of a text: 'eval('"), @('indexedDB', "`n  indexedDB.open('x');", "the hand of kairos names 'indexedDB'"), @('requestMIDIAccess', "`n  navigator.requestMIDIAccess();", "the hand of kairos names 'requestMIDIAccess'"))) {
            $copy = Join-Path $tmp ('cartridges_' + $pl[0])
            Copy-Item -Recurse -LiteralPath $cartridgesDir -Destination $copy
            [System.IO.File]::WriteAllText((Join-Path $copy 'kairos/kairos.hand.js'), ($handText + $pl[1] + "`n"), $utf8)
            $hApplied = ([System.IO.File]::ReadAllText((Join-Path $copy 'kairos/kairos.hand.js'))).Contains($pl[1].Trim())
            $hHit2 = @(@(Test-Hands $copy) | Where-Object { $_ -like ($pl[2] + '*') }).Count
            $handHits.Add(("{0} {1}" -f $pl[0], $(if ($hApplied -and $hHit2 -ge 1) { 'failed' } else { 'NOT failed' })))
            if (-not ($hApplied -and $hHit2 -ge 1)) { $handsOk = $false }
        }
        # ENGINE.4: each Web Audio name planted in a copy of the host's source, each failing by its own name
        $hostText = [System.IO.File]::ReadAllText($hostPath)
        $audioHits = New-Object System.Collections.Generic.List[string]
        $audioOk = $true
        for ($n = 0; $n -lt $shimAudioTokens.Count; $n++) {
            $tok = $shimAudioTokens[$n]
            $planted = $hostText + "`nvar planted = window.planted && window.planted." + $tok + ";`n"
            $pjs = Join-Path $tmp ('audio' + $n + '.js'); [System.IO.File]::WriteAllText($pjs, $planted, $utf8)
            $applied = ([System.IO.File]::ReadAllText($pjs)).Contains('.' + $tok + ';')
            $rp = @(Test-Template $templatePath $scriptPath $fakePath $pjs)
            $hit = @($rp | Where-Object { $_ -like ("the host's source names '" + $tok + "'*") }).Count
            $audioHits.Add(("{0} {1}" -f $tok, $(if ($applied -and $hit -ge 1) { 'failed' } else { 'NOT failed' })))
            if (-not ($applied -and $hit -ge 1)) { $audioOk = $false }
        }
        Write-Output ("control: the real set has {0} problem(s), its hands {18} and the page built from it {1}; the script src {2}, the fetch {3}, the missing placeholder {4}, the anchor {5}, the image {6}, the place naming a file {7}, the fetch in the viewport {8}, the blocks' place removed {9}, the fetch in the host {10}; built, Life's block cut ({11}) {12}, the stray library block {13}, the template as a page {14}, the golden's block cut ({15}) {16}, Kairos's hand's block cut ({19}) {20}; the stores: sessionStorage in the template {22}, localStorage there a second time {23}, localStorage in the host {24}, the save picker there a second time {25} and in the host {26}, the work's store there a second time {27} and its locks in the host {28}; the MIDI ports' call there a second time {29}, the exclusive messages' option there {30} and the call in the host {31}; the Web Audio names planted in the host: {17}; planted in Kairos's hand: {21}" -f $real.Count, $realBuilt.Count, $ra.Count, $rb.Count, $rc.Count, $rd.Count, $re.Count, $fHit, $rg.Count, $hHit, $iHit, $jApplied, $jHit, $kHit, $lHit, $mApplied, $mHit, ($audioHits -join ', '), $realHands.Count, $nApplied, $nHit, ($handHits -join ', '), $soHit, $spHit, $sqHit, $fpHit, $fqHit, $wrHit, $wsHit, $mpHit, $mqHit, $mrHit)
        if ($real.Count -eq 0 -and $realBuilt.Count -eq 0 -and $realHands.Count -eq 0 -and $ra.Count -ge 1 -and $rb.Count -ge 1 -and $rc.Count -ge 1 -and $rd.Count -ge 1 -and $re.Count -ge 1 -and $fHit -ge 1 -and $rg.Count -ge 1 -and $hHit -ge 1 -and $iHit -ge 1 -and $jApplied -and $jHit -ge 1 -and $kHit -ge 1 -and $lHit -ge 1 -and $mApplied -and $mHit -ge 1 -and $audioOk -and $nApplied -and $nHit -ge 1 -and $handsOk -and $soHit -ge 1 -and $spHit -ge 1 -and $sqHit -ge 1 -and $fpHit -ge 1 -and $fqHit -ge 1 -and $wrHit -ge 1 -and $wsHit -ge 1 -and $mpHit -ge 1 -and $mqHit -ge 1 -and $mrHit -ge 1) {
            Write-Output 'OK: the check passes the template, the three scripts, the hands and a page built from them, and fails each of the thirty-six mutants'
            exit 0
        }
        Write-Output 'FAIL: the control did not behave'
        foreach ($p in $real) { Write-Output ('  real: ' + $p) }
        foreach ($p in $realBuilt) { Write-Output ('  real page: ' + $p) }
        exit 1
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

if (-not (Test-Path -LiteralPath $templatePath)) { Write-Output ("FAIL: no template at {0}" -f $templatePath); exit 1 }
$problems = @(Test-Template $templatePath $scriptPath)
$problems += @(Test-Hands)
$handCount = (Get-BesideNames $cartridgesDir '.hand.js').Count
$builtNote = 'no built page beside it (tools/build_web.ps1 writes one)'
if (Test-Path -LiteralPath $builtPath) {
    $problems += @(Test-Built $builtPath)
    $owedCount = (Get-OwedBlocks $cartridgesDir $fixturesDir).Count
    $builtNote = ("the built page ({0:N0} characters) holds too, its {1} blocks the folders' files both ways" -f (Get-Item -LiteralPath $builtPath).Length, $owedCount)
}
if ($problems.Count -eq 0) {
    Write-Output ("OK: web/index.template.html, web/viewport.js, web/fake.js, web/host.js and the {0} hand(s) load nothing and link nowhere, no hand makes code of a text, nothing names a store but the template's one localStorage, a person's keymap's, and its one workStore(), a person's unsaved work's, nothing names the browser's call for its MIDI ports but the template's one midiPort(), and nothing its exclusive messages, the host names no Web Audio call past the graph's own nodes, the scripts', the module's and the blocks' placeholders each in its one place, and no place naming a file; {1}" -f $handCount, $builtNote)
    exit 0
}
Write-Output ("FAIL: the web page has {0} problem(s):" -f $problems.Count)
foreach ($p in $problems) { Write-Output ('  ' + $p) }
exit 1
