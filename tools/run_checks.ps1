<#
run_checks.ps1 - runs every tools\check_*.ps1 and reports one total.

WHY: in Frazaro's shape, where there are fifty-two of them. Running checks one
at a time is a page of scrollback in which a single red line is easy to walk
past, and "they all seemed to pass" is not a result anybody can quote in a
commit message. This prints one line per check and one total, and its own
exit code is the answer. CONTRIBUTING.md names it as what to run before a
pull request, and .github/workflows/checks.yml runs it on every push, once
under Windows PowerShell 5.1 and once under pwsh beside the wasm it builds;
.github/workflows/controls.yml runs it with -WithExtras the same two ways,
nightly and by hand.

IT IS NOT NAMED check_*.ps1, deliberately: this file would otherwise match
its own glob and run itself forever. It also skips itself by name as a belt
to that brace, in case it is ever copied under a different name.

THE FLOOR IS A CHECK OF ITS OWN. A check that is deleted, renamed out of the
glob, or moved to another folder does not fail - it simply stops running, and
nothing notices. So the count discovered is compared against a hardcoded
floor below, in the same hand-maintained, reviewable shape every other scan
in this folder uses. Lowering it is a deliberate, reviewed act.

THE SHELL. Each check runs in its own process under Windows PowerShell 5.1
(powershell.exe) where that exists, the house's floor for every check, and
under pwsh where it does not, which is the ubuntu job; the shell is named in
the header, so a run under each is the oracle's "under both" (REPO.2,
decision 6).

-WithExtras runs the hardcoded list below of the verifiers that take
arguments, today the thirteen controls, each proving its check on mutants, and
says so separately: pretending a control is interchangeable with a plain
pass/fail scan would hide what each one asserts.

THE PHASES (REPO.8, 2026-10-24). The checks run side by side, each in its own
process, and then the loop check alone, since its sound case renders in real
time and a starved processor fails it; with -WithExtras the controls the same
way after them, the loop control last and alone. A check's verdict and output
are what they were, its output its standard output and then its standard
error, and its line prints in the list's order once it and every check before
it have ended.

THE LIMIT AND THE BEAT (2026-12-26). A line prints in the list's order, so one
check that never ended held back every line after it: on two nights of
twenty-four a control that takes three minutes on GitHub's Windows runner had
not ended in eighty-seven, the step was ended by its limit, and the log named
nothing. So a check run side by side is ended after -Limit minutes, thirty by
default, some six times the longest of them on the slowest runner: it fails,
its output so far is its output, and after it stand the limit's own lines, the
memory free and the processes that have used the most processor time and hold
the most memory, since what starved it is as likely another's as its own. The
loop check, alone, is under no limit of the runner's: it ends its own runs.
And when nothing has been printed for -Beat minutes, five by default, a line
that begins with four dots says what still runs and for how long. The beat is
the runner's own line and no check's.

Usage:
  powershell -File tools\run_checks.ps1
  powershell -File tools\run_checks.ps1 -Filter spdx         # only matching names
  powershell -File tools\run_checks.ps1 -ShowAll             # print passing output too
  powershell -File tools\run_checks.ps1 -WithExtras          # also the controls
  powershell -File tools\run_checks.ps1 -Limit 0 -Beat 0     # no limit and no beat

Exit code: 0 if every check passed AND at least the floor were found;
1 otherwise.
#>

param(
    [string]$Filter = '',
    [switch]$ShowAll,
    [switch]$WithExtras,
    [int]$Floor = 0,
    # A folder to scan instead of this script's own. Its only purpose is to
    # make THIS script testable: a runner that cannot be pointed at a broken
    # tree cannot be shown to go red, and an unverified runner reporting
    # "ALL GREEN" is worse than no runner.
    [string]$ToolsDir = '',
    # The minutes a check run side by side is let run (THE LIMIT AND THE BEAT,
    # above); 0 is no limit.
    [double]$Limit = 30,
    # The minutes of silence after which the runner says what still runs; 0 is
    # never.
    [double]$Beat = 5
)

$ErrorActionPreference = 'Stop'

$toolsDir = if ($ToolsDir -ne '') { $ToolsDir } else { $PSScriptRoot }
$selfName = Split-Path -Leaf $PSCommandPath

# --- The floor, hand-maintained. ---
# 2026-10-08, REPO.2: 2 - check_host_imports.ps1 (the engine imports exactly
# its allowlist, read off the wasm artifact; the forbidden names first, fetch
# first among them) and check_spdx.ps1 (every tracked file resolves to one
# license through REUSE.toml, every license has its text, every cartridge
# carries its 0BSD header).
# 2026-10-08, KERNEL.5 (laid here): 6 - check_web_offline.ps1 (the page and
# the viewport's source load nothing and link nowhere, the placeholders in
# their places), check_view_fixtures.ps1 (the fixtures are the door's
# records, pinned by hash, never shorter, in oracle 11's order, the
# 10,000-line record the rule's), check_render_oracle.ps1 (the viewport draws
# every cell where the record puts it, under a headless browser at two
# ratios; SKIPPED without a built page or a browser) and
# check_render_floors.ps1 (the owner's measured baseline held to the bars).
# 2026-10-08, ENGINE.1's first slice: 9 - check_cartridge.ps1 (every
# cartridge under cartridges/ holds to docs/SPEC.md section 7, read without an
# engine; the count and each one's rows pinned), check_host_loop.ps1 (the
# host's loop over a fixed log against the fake module, under a headless
# browser at two ratios; SKIPPED without a built page or a browser) and
# check_blit_floors.ps1 (the owner's measured baseline of the blit, the
# engine's second number, held to its bars; empty, and so failing, until the
# owner's first fullscreen run is pasted in).
# 2026-10-09, ENGINE.1's second slice: 11 - check_host_exports.ps1 (the
# engine exports exactly docs/SPEC.md section 8.1's eleven names, read off the
# wasm artifact, the twin of the import check; SKIPPED without one) and
# check_engine_deps.ps1 (AD-5's second sentence on the manifests and the
# lock: the language crate and nothing else, pinned to one commit, never
# frazaro-core).
# 2026-10-09, ENGINE.2: 11 still, no check added - check_host_loop.ps1 holds
# a tenth case, the plane held to the record of the same window, and
# check_blit_floors.ps1 a third case, the frame path over the engine's module,
# failing until the owner's next fullscreen run is pasted in.
# 2026-10-09, CART.1's first slice: 12 - check_frame_floors.ps1 (the owner's
# measured baseline of Life's frames, the soup and the glider gun, natively
# and in the browser, held to floors that never go down, the pin and the
# fixtures the measured ones; empty, and so failing, until the owner's run of
# tools/bench_frames.ps1 is pasted in; and with a built runner, every frame
# held to a hand-written Life and the allocations to their ceilings).
# 2026-10-10, SPEC.3's first slice: 12 still, no check added -
# check_cartridge.ps1 tells a cartridge from its source and a library and
# holds each source to its cartridge's banner, and check_frame_floors.ps1
# carries a fixture rebuilt with the measured rows; the golden, every
# cartridge the pass's expansion of its source, is cargo test's.
# 2026-10-10, SPEC.3's second slice: 12 still, no check added -
# check_host_exports.ps1 holds twelve names, alonzo_expand the twelfth;
# check_web_offline.ps1 holds the sources' and the library's places; and
# check_host_loop.ps1's eleventh case, pass, holds the page's pass to the
# command line's bytes.
# 2026-10-10, ENGINE.3's first slice: 12 still, no check added -
# check_host_loop.ps1's twelfth case, input, holds the Input and Clock
# devices over the input card on the engine's module, its control fifteen
# mutant pages; check_cartridge.ps1 pins four cartridges and four sources.
# 2026-10-10, ENGINE.3's second slice: 12 still, no check added -
# check_host_loop.ps1's thirteenth case, replay, holds the host's recorder and
# player, its control eighteen mutant pages; check_cartridge.ps1 reads a
# cartridge's replay and its golden, its control twenty-nine mutants; and
# check_web_offline.ps1 holds their places, its control thirteen.
# 2026-10-10, ENGINE.4's first slice: 12 still, no check added -
# check_host_loop.ps1's fourteenth case, audio, holds the host's schedule of
# the Audio sheet's four voices to the page's own arithmetic over a double of
# the Web Audio graph, its control twenty-three mutant pages;
# check_cartridge.ps1 pins five cartridges and five sources and judges the
# Audio sheet's value cells, its control thirty-two mutants; and
# check_web_offline.ps1 holds the host to the graph's oscillators and gains,
# its control twenty-one.
# 2026-10-10, ENGINE.4's second slice: 12 still, no check added -
# check_host_loop.ps1's fifteenth case, sound, renders the host's voices into
# an OfflineAudioContext and measures each frame's pitch, loudness, rest and
# onset, its control twenty-four mutant pages, the time constant written in
# milliseconds in the host and the page alike the one only the render hears;
# its replay case and check_cartridge.ps1 hold two replays and two goldens,
# the sound card's beside the input card's; and cargo test plays every
# committed replay to its golden.
# 2026-10-10, CART.1's frame timer, after ENGINE.4's close: 12 still, no check
# added - check_frame_floors.ps1 refuses a row whose rates are no finite
# number above 0, its control fifteen mutants, since the page now times a
# frame quicker than its clock in runs.
# 2026-10-10, ENGINE.1's panel, after ENGINE.4's close: 12 still, no check
# added - the host says when a running loop stops, the replay case holds it,
# and check_host_loop.ps1's control is twenty-five mutant pages.
# 2026-10-11, the pin at vla-lang 0.9.0: 12 still, no check added -
# check_engine_deps.ps1's baseline names 0.9.0 and its checksum;
# check_frame_floors.ps1's allocation ceilings fall to 80 and 5 a frame, and
# its floors are the owner's run over 0.9.0.
# 2026-10-11, CART.2's first slice: 12 still, no check added -
# check_cartridge.ps1 pins six cartridges and six sources, Sand beside them;
# check_frame_floors.ps1 holds six rows, Sand's opening natively and in the
# browser, a row entering the history at the first entry holding it, Sand's
# frames held to a sand by hand and its grains kept, its control seventeen
# mutants of the table and six fake runners; and check_host_loop.ps1's pass
# case holds six sources.
# 2026-10-12, CART.2's third slice and its playtest pass: 12 still, no check
# added - check_host_loop.ps1 holds seventeen cases, slice and pace among
# them, and its control is twenty-seven mutant pages, Z the slice at a half
# and AA the tick on no grid.
# 2026-10-12, CART.2's second slice: 12 still, no check added -
# check_cartridge.ps1 pins three replays and three goldens, Sand's beside the
# cards'; check_host_loop.ps1's replay case plays Sand's to its golden, every
# frame held to the page's sand, and its control is twenty-eight mutant pages,
# AB the brush without its rim.
# 2026-10-12, ENGINE.8's first slice: 12 still, no check added -
# check_host_loop.ps1 holds eighteen cases, grid among them, the grid a grid
# cartridge's Screen draws through the host's viewport held to the record of
# the same window, and its control is thirty-four mutant pages, AC to AH;
# check_cartridge.ps1 pins seven cartridges and seven sources, the grid card's.
# 2026-10-12, CART.4's first slice: 12 still, no check added -
# check_cartridge.ps1 pins eight cartridges and eight sources, Kairos's, and
# check_host_loop.ps1's pass case holds eight sources to the command line.
# 2026-10-12, CART.4's second slice: 12 still, no check added -
# check_cartridge.ps1 pins four replays and four goldens, Kairos's beside
# Sand's and the cards'; check_host_loop.ps1's replay case plays Kairos's to
# its golden, every frame held to the page's Kairos, and its control is
# thirty-five mutant pages, AI the turn a column early.
# 2026-10-14, ENGINE.9, the size ladder: 12 still, no check added -
# check_frame_floors.ps1 holds fourteen rows, the ladder's eight beside the
# six, every row's memory, each rung's cartridge by its digest and every
# fixture's heap bytes under a ceiling, its control twenty mutants of the
# table and nine fake runners.
# 2026-10-14, REPO.4, the first release: 13 - check_crate_package.ps1 (the
# engine crate's package carries the root's LICENSE and NOTICE byte for byte,
# every build-time include of engine/src/ and engine/examples/ stays inside
# the crate, so the package's own tests build, and the manifest names what
# crates.io shows a visitor, with no publish = false); and the pin at
# vla-lang 0.9.3 moves check_engine_deps.ps1's baseline and
# check_frame_floors.ps1's tenth.
# 2026-10-18, CART.12: 13 still, no check added - check_frame_floors.ps1 holds
# twenty rows, Superposition's six beside the fourteen, the act's at its p95
# and the cascade's by its deal, its control twenty-five mutants of the table
# and eleven fake runners; check_blit_floors.ps1 a sixth case, the act's, its
# control twenty mutants; check_cartridge.ps1 five replays and five goldens;
# and check_host_loop.ps1's control one hundred and forty-two mutant pages,
# EG the release kept from Superposition's hand, EH a sheet shown with its
# columns never read whole, EI a resize unsaid, EJ the bound ignored, EK a tab
# chosen leaving the keys and EL the hand's box kept sealed.
# 2026-10-20, CART.9's first slice: 13 still, no check added -
# check_frame_floors.ps1 holds twenty-four rows, naught's four beside the
# twenty, each with its idle frame, a switch's cone and its census, the
# halves' census alike and each placement by its digest, its control
# twenty-eight mutants of the table and thirteen fake runners;
# check_cartridge.ps1 eleven cartridges and sources and seven replays and
# goldens; and check_host_loop.ps1's control one hundred and fifty-six
# mutant pages, EZ naught's hand reading aut as vel.
# 2026-10-20, CART.9's second slice: 13 still, no check added -
# check_host_loop.ps1's palette case holds a cell's edit, and its control
# is one hundred and fifty-nine mutant pages, FA to FC.
# 2026-10-20, CART.9's hand test of the second slice: 13 still, no check added -
# its control is one hundred and sixty-four mutant pages, FA to FH: Delete and
# Backspace, the window's blur, a press read and a replay's sheet shown.
# 2026-10-20, SPEC.5: 13 still, no check added - check_host_loop.ps1's
# thirtieth case, modes, holds the keyboard's sheets, its control one hundred
# and seventy-six mutant pages, FI to FV, Enter and Tab the hand test's; and
# check_cartridge.ps1 reads version 6's game, work and read, its control
# fifty-three mutants.
# 2026-10-24, REPO.8: 13 still, no check added - the checks run side by side
# and the loop check alone after them, the controls the same way; the loop
# check's sound case first and alone, its other runs side by side, and its
# control in two passes over a pool of browsers; the cartridge control keeps
# each file's verdict by its bytes. Since 2026-12-26 the loop control's pooled
# runs are tabs of one browser (its -Runner, ALONZO_LOOP_RUNNER), a quarter of
# the time; the pool of browsers is its fallback. Since 2026-12-27 a verifier's
# row may name the lines of its output this runner says under its result,
# Say, the loop control's pool line: its time, the runs made a second way and
# a page's build started again.
# 2026-10-30, ENGINE.36: 13 still, no check added - the loop check's changes case holds line feeds, its control twelve
# mutant pages more, LF to LQ; the render oracle a case of its own, line_feeds, its control fourteen; and
# check_cartridge.ps1's grid card 270 rows.
# 2026-11-15, ENGINE.37: 13 still, no check added - the render oracle five cases more and its control twenty-five
# mutant pages, six of them a rule's or a family's in its first slice and five a font's lines in its second; the loop
# check's control two hundred and forty-six, LR to LX; check_cartridge.ps1 reads a rule's rows, its control fifty-five,
# and its grid card 318 rows.
# 2026-11-15, CART.14.1's third slice: 13 still, no check added - the loop check's control two hundred and forty-nine,
# LY, LZ and MA, Seiyaku's light in its hand; check_cartridge.ps1's Seiyaku 4,111 rows.
# 2026-11-16, ENGINE.5: 13 still, no check added - the loop check's thirty-first case, save, a page of its own at the
# first ratio, its control two hundred and fifty-one, MB and MC; the offline check's person's file, its control thirty.
# And at its hand test MD, a kept keymap offered nothing: two hundred and fifty-two.
# 2026-11-16, ENGINE.38: 13 still, no check added - the loop check's thirty-second case, keep, a page of its own at the
# first ratio, its control two hundred and fifty-seven, ME to MI; the offline check's work's store and its locks named
# once, in workStore(), its control thirty-two.
# 2026-11-16, ENGINE.40's first slice: 13 still, no check added - the keep case's drafts, its control two hundred and sixty,
# MJ to ML.
# 2026-11-17, ENGINE.40's second slice: 13 still, no check added - a file's drafts in the keep case, its control two
# hundred and sixty-eight, MS and MT.
# 2026-11-17 and 2026-11-18, CART.3's third slice: 13 still, no check added - the loop check's thirty-third case, pane,
# its control two hundred and eighty-two, MU to NH.
# 2026-11-18, ENGINE.42: 13 still, no check added - an act's answer said again in the modes case, its control two
# hundred and eighty-six, NI to NL.
# 2026-11-18, CART.3's third slice (c): 13 still, no check added - Brickwork's replay held to its hand in the loop check's
# replay case, its control two hundred and ninety, NM to NP over the engine's module.
# 2026-11-18, ENGINE.43: 13 still, no check added - an unbound sheet moved in the grid case, the region what the
# scroller shows, its control two hundred and ninety-one, NQ over the engine's module.
# 2026-11-18, ENGINE.39's first slice: 13 still, no check added - version 8's repeat in the commands case, its control two
# hundred and ninety-six, NR to NV, four of them over the engine's module.
# 2026-11-19, ENGINE.39's second slice: 13 still, no check added - the grid's copy, cut and paste in a clipboard case of
# its own, its control three hundred and one, NW to OA, three of them over the engine's module.
# 2026-11-19, ENGINE.39's third slice: 13 still, no check added - a formula's references moved by the module's thirteenth
# export, which check_host_exports names; the loop control three hundred and five, OB to OE over the engine's module, OE
# at the owner's word at its hand test.
# 2026-11-19, after ENGINE.39's close, a cut tiled again: 13 still, no check added - the loop control three hundred and
# six, OD inverted and OF, a cut's one formula filling a range, needing no module; and at the owner's pick at its hand
# test, the selection filled exactly, three hundred and eight, OG and OH needing no module; and at its second, each
# dimension its own, three hundred and nine, OI needing no module.
# 2026-11-24, ENGINE.30's decision 13: 13 still, no check added - the loop control three hundred and twenty-two, OV over
# the engine's module, its words below brought up from the three hundred and nine they said since ENGINE.39 (CART.16's
# second slice took the control to three hundred and fifteen and ENGINE.49 to three hundred and twenty-one); one hundred
# and sixty-eight need the module by the control's own line, which says one hundred and fifty-four apply without it.
# 2026-11-24, ENGINE.30's pin to vla-lang 0.15.0: 13 still, no check added - check_host_exports.ps1 holds sixteen names,
# alonzo_expand_given the sixteenth, the pass with a door's values, its control twelve modules (its words said ten since
# CART.16's second slice made eleven); check_engine_deps.ps1's baseline 0.15.0; and check_frame_floors.ps1's
# twenty-first baseline, its heap ceilings raised by the bytes 0.15.0's grid holds more at a load.
# 2026-11-24, ENGINE.30's first slice: 13 still, no check added - the loop control three hundred and thirty-two, OW to
# PD over the engine's module and PE and PF without it; one hundred and seventy-six need the module, one hundred and
# fifty-six apply without it. 2026-11-26, at the owner's word at its hand test: three hundred and thirty-three, PL
# without the module, one hundred and fifty-seven applying without it.
# 2026-11-26, ENGINE.30's second slice: 13 still, no check added - the loop control three hundred and thirty-nine, PM
# to PQ over the engine's module and PR without it; one hundred and eighty-one need the module, one hundred and
# fifty-eight apply without it. After its hand test: three hundred and forty, PS over the module, one hundred and
# eighty-two needing it, the words below moved from the one hundred and sixty-eight they said at three hundred and
# twenty-two.
# 2026-11-26, CART.17's second look, the keypad's Enter: 13 still, no check added - the loop control three hundred and
# forty-two, PT and PU over the engine's module, one hundred and eighty-four needing it.
# 2026-11-26, ENGINE.30's third slice: 13 still, no check added - the loop control three hundred and forty-eight, QA to
# QE over the engine's module and QF without it; one hundred and eighty-nine need the module, one hundred and
# fifty-nine apply without it.
# 2026-11-27, ENGINE.50 to ENGINE.53, committed over ENGINE.30's close: 13 still, no check added - the loop control
# three hundred and fifty-three, PG to PK over the engine's module, the words below brought up from the three
# hundred and forty-eight they said; one hundred and ninety-four need the module, one hundred and fifty-nine apply
# without it. And check_cartridge.ps1 reads version 10's (autosave watched), its control sixty mutants, the words
# below brought up from the fifty-five they said.
# 2026-11-27, ENGINE.55, a cell kept in view: 13 still, no check added - the loop check's thirty-ninth case, follow, on
# both pages, and its control three hundred and sixty-one, QG to QN over the engine's module, the words below brought
# up from the three hundred and forty-eight they said (ENGINE.50 and ENGINE.53 took the control to three hundred and
# fifty-three with PG to PK); two hundred and two need the module, one hundred and fifty-nine apply without it. And
# check_cartridge.ps1 reads (spec 11), the Camera's fourth and fifth rows inside its layout at 11 alone, its control
# sixty-two mutants, the words below brought up from the fifty-five they said.
# 2026-12-22, CART.5's second slice, Fragments' replay: 13 still, no check added - the loop control three hundred and
# sixty-three, QO and QP over the engine's module, Fragments' hand; two hundred and four need the module, one hundred and
# fifty-nine apply without it. And check_cartridge.ps1 pins nine replays and nine goldens.
# 2026-12-22, CART.5's third slice, the patch as a sheet: 13 still, no check added - the loop check's fortieth case, graph,
# on both pages, and its control three hundred and seventy, QQ to QV over the engine's module and QW over the double; two
# hundred and ten need the module, one hundred and sixty apply without it. And check_cartridge.ps1 reads (spec 12), the
# Nodes and Cables sheets inside their layouts at 12 alone, its control sixty-four mutants.
# 2026-12-23, IDE.1's first slice, the editor and the beat: 13 still, no check added - the loop check's forty-first
# case, editor, on both pages, and its control three hundred and eighty-nine, QX to RG the editor case's and RH and RI the
# keys case's, needing no module, and RJ to RP the editor case's over the engine's module; two hundred and seventeen need
# the module, one hundred and seventy-two apply without it. And check_cartridge.ps1 reads (spec 13), the Clock's fourth
# row inside its layout at 13 alone, its control sixty-six mutants.
# 2026-12-23, IDE.1's first slice, the owner's hand test, a place found shown: 13 still - the loop control three hundred
# and ninety-six, RQ to RW the editor case's, needing no module; two hundred and seventeen need the module, one hundred
# and seventy-nine apply without it.
# 2026-12-25, CART.5's fifth slice, the MIDI port: 13 still, no check added - the loop check's forty-second case, midi,
# on both pages, and its control four hundred and forty-two: SW to TO the midi case's, each over the engine's module but
# TL, the page's button's, and TP and TQ Fragments' hand's two modules of the port; two hundred and fifty-three need the
# module, one hundred and eighty-nine apply without it. The words below are brought up from the three hundred and
# ninety-six they said, IDE.1's later mutants, RX to SV, having taken the control to four hundred and twenty-one. And
# check_cartridge.ps1 reads (spec 14), the MidiIn and MidiOut sheets inside their layouts at 14 alone and the MidiIn
# sheet's values the host's, its control sixty-nine mutants; and check_web_offline.ps1 holds the browser's call for its
# MIDI ports to the template's one midiPort() and the word of its exclusive messages to nowhere, its control thirty-six.
# 2026-12-25, IDE.1's third slice, the pane: 13 still, no check added - the loop check's palette and keys cases hold
# the line docked at the pane's foot, the editor's libraries as lines, a buffer by its name and Alt+F11, and its
# control four hundred and fifty-four, TR to UC, each needing no module; two hundred and fifty-three need the module,
# two hundred and one apply without it.
# 2026-12-26, the third slice's three Found items: 13 still - the loop check's editor case holds the caret's first
# place and its palette case the palette's sentences, its control four hundred and fifty-eight, UD to UG, each
# needing no module; two hundred and fifty-three need the module, two hundred and five apply without it.
# 2026-12-26, IDE.1's fourth slice, the text's keys: 13 still, no check added - the loop check's editor case holds
# Enter's indent, Tab, Shift+Tab, Ctrl+/ and a parenthesis typed and shown with its pair, and its keys case the three
# keys in the editor's buffers, its control four hundred and ninety, UH to VM, each needing no module; two hundred
# and fifty-three need the module, two hundred and thirty-seven apply without it.
# 2026-12-27, IDE.1's fifth slice: 13 still, no check added - the loop check's editor case holds a text's own stop,
# the place Enter begins a line in a list, Backspace among a line's first spaces, a quote typed with its pair, the
# find bar's keys and the table the reader and the page's walk are both held to, and its keys case a place's binding
# before one for anywhere and a kept keymap's later keys, its control five hundred and eighteen, VN to WO, each
# needing no module; two hundred and fifty-three need the module, two hundred and sixty-five apply without it.
# 2026-12-27, the owner's notes at that slice's hand test: 13 still - the editor case holds the find's marks let go
# at Escape and once the selection is no longer the place found, and the parentheses of the list a caret stands in,
# its control five hundred and twenty, WP and WQ, each needing no module; two hundred and sixty-seven apply without it.
# 2026-12-27, IDE.4: 13 still - the pane case holds the editor's place, the keymap's line read and written, what its
# commands ask, a drag's size, the player laid out at the side and at the bottom, and where the keys go, its control
# five hundred and forty-two, WR to XM, each needing no module; two hundred and eighty-nine apply without it.
# 2026-12-27, IDE.4's second slice: 13 still - the pane case holds a press on the Screen, the line's new words, the
# columns and the least editor, and the keys case the editor's four keys and the lines a kept keymap sets aside, its
# control five hundred and sixty-four, XN to YI, each needing no module; three hundred and eleven apply without it.
# 2026-12-27, the second slice's hand test: 13 still - the pane case holds a shut editor drawn nowhere and the
# editor case a caret at a line's start shown from it, its control five hundred and sixty-eight, YJ to YM, each
# needing no module; three hundred and fifteen apply without it.
# 2026-12-27, ENGINE.32's first slice: 13 still - the keys case holds a command of a person's own that takes values, its
# calls, its refusals and a binding that gives them, and the palette case a call run and a call refused, its control
# five hundred and seventy-seven, YN to YV, each needing no module; three hundred and twenty-four apply without it.
# 2026-12-27, ENGINE.32's hand test: 13 still - the palette case holds a command's name alone that needs values asked
# for them, its control five hundred and seventy-nine, YW and YX, each needing no module; three hundred and twenty-six
# apply without it.
# 2026-12-27, the editor: 13 still - the drawer renamed the editor and its case the pane case, and the palette case
# holds the sacristy, an egg, its control five hundred and eighty, YY, needing no module; three hundred and
# twenty-seven apply without it.
# 2026-12-27, ENGINE.32's second slice: 13 still - the palette case holds the Transcript, its control five hundred and
# eighty-six, YZ to ZE, each needing no module; three hundred and thirty-three apply without it.
# 2026-12-28, ENGINE.32's note: 13 still - the palette and keys cases hold the pieces of a command a refusal sets
# apart, ZF and ZG, each needing no module; its control five hundred and eighty-eight, three hundred and thirty-five
# without it.
# 2026-12-28, the note's own hand test: 13 still - the palette case holds the palette's lines setting the same pieces
# apart, ZH and ZI, each needing no module; its control five hundred and ninety, three hundred and thirty-seven
# without it.
# 2026-12-30, IDE.2's first slice: 13 still - the editor case holds the language's colors, ZJ to ZZ, AAA and AAB,
# each needing no module; its control six hundred and nine, three hundred and fifty-six without it.
# 2026-12-30, that slice after its hand test: 13 still - a word white, a constant hot pink and a comment gray, AAC to
# AAL; its control six hundred and nineteen, three hundred and sixty-six without it.
# 2026-12-30, the owner's two notes at that hand test: 13 still - a refusal's line brought into view, AAM to AAQ, and
# a button that says its key, AAR to AAY, each needing no module; its control six hundred and thirty-two, three
# hundred and seventy-nine without it.
# 2026-12-30, that build's own hand test: 13 still - a key between parentheses, Shift whole, and every act over a
# buffer saying its key, AAZ; its control six hundred and thirty-three, three hundred and eighty without it.
# 2026-12-30, the pin to vla-lang 0.16.0: 13 still, no check added - check_engine_deps.ps1's baseline 0.16.0;
# check_frame_floors.ps1's twenty-second baseline, its heap ceilings raised by the 27 bytes 0.16.0's grid holds more
# at a load; and Fragments' describe golden, a jack read by its name planned as its address (Frazaro's KERNEL.78).
$expectedAtLeast = 13
if ($Floor -gt 0) { $expectedAtLeast = $Floor }

# --- The other verifiers, each with the arguments it needs. ---
# Hand-maintained for the same reason: a list that discovers itself would
# quietly stop covering something the day a file was renamed.
$extras = @(
    @{ Script = 'check_host_imports.ps1';  Args = @('-Control'); What = 'REPO.2 import reader and judgment: twelve modules built in memory, an unknown kind, a non-module' },
    @{ Script = 'check_spdx.ps1';          Args = @('-Control'); What = 'REPO.2 license map: a clean scratch tree passes, four mutants fail' },
    @{ Script = 'check_web_offline.ps1';   Args = @('-Control'); What = 'KERNEL.5, ENGINE.1, SPEC.3, ENGINE.3, ENGINE.4, ENGINE.15, ENGINE.16, ENGINE.23, ENGINE.5, ENGINE.38 and CART.5 offline doctrine: the template, the three scripts, the hands and a page built from them pass, thirty-six mutants fail, two of them a person''s file named outside personFile(), two the work''s store and its locks named outside workStore(), eight a Web Audio name planted in the host, six a place or a block, three a hand''s, four a store named and four the browser''s call for its MIDI ports named a second time or its exclusive messages named at all' },
    @{ Script = 'check_view_fixtures.ps1'; Args = @('-Control'); What = 'KERNEL.5 fixtures: a clean scratch folder passes, four mutants fail each for its own reason' },
    @{ Script = 'check_render_oracle.ps1'; Args = @('-Control'); What = 'KERNEL.5, ENGINE.14, ENGINE.26, ENGINE.28, ENGINE.36 and ENGINE.37 render oracle: the real page passes, twenty-five mutant pages fail under the browser, five of them an edge''s or a fill''s, two a line feed''s, six a rule''s or a family''s and five a font''s lines (SKIPPED without one)' },
    @{ Script = 'check_render_floors.ps1'; Args = @('-Control'); What = 'KERNEL.5 render floors: a clean table passes, seven mutants fail' },
    @{ Script = 'check_cartridge.ps1';     Args = @('-Control'); What = 'ENGINE.1, SPEC.3, ENGINE.3, ENGINE.4, CART.2, ENGINE.8, CART.4, ENGINE.18, ENGINE.25, CART.12, CART.14, CART.9, SPEC.5, ENGINE.37, ENGINE.39, CART.16, ENGINE.53, ENGINE.55, CART.5 and IDE.1 cartridges: a clean scratch copy of fifteen cartridges, Life written to (spec 3), to (spec 4) with its Camera''s third row, to (spec 5) with its Commands sheet, to (spec 4) with a sheet named Commands of its own, to (spec 6) at rate 0, settling, to (spec 6) with its Screen bound and to (spec 6) with its Screen read, and the grid card to (spec 6) with its sheets by mode, and Life to (spec 8), (spec 9), (spec 10), (spec 11) and (spec 12) with each version''s column, sheet, directive, rows and sheets, to (spec 11) with a sheet named Nodes of its own, to (spec 13) with a beat of its own, to (spec 14) with a MIDI port of its own and to (spec 13) with a sheet named MidiIn of its own, pass, sixty-nine mutants fail, version 4''s rows a (spec 4) cartridge''s alone, version 5''s sheet and row a (spec 5) cartridge''s and version 6''s settle a (spec 6) cartridge''s at rate 0 and its bound and its keyboard''s sheets a (spec 6) cartridge''s naming sheets it holds, game and work a grid''s, the cartridge, its source, its replay and golden, and the library told apart, version 11''s rows a (spec 11) cartridge''s alone, version 12''s sheets a (spec 12) cartridge''s, version 13''s row a (spec 13) cartridge''s, version 14''s sheets a (spec 14) cartridge''s, the Audio sheet''s values judged, nine replays and nine goldens' },
    @{ Script = 'check_host_loop.ps1';     Args = @('-Control'); What = 'ENGINE.1, ENGINE.2, SPEC.3, ENGINE.3, ENGINE.4, CART.2, ENGINE.8, CART.4, ENGINE.14, ENGINE.15, ENGINE.16, ENGINE.17, ENGINE.18, ENGINE.19, ENGINE.20, ENGINE.7, ENGINE.23, ENGINE.24, ENGINE.25, CART.12, ENGINE.26, CART.14, CART.9, SPEC.5, ENGINE.28, REPO.11, ENGINE.36, ENGINE.37, CART.14.1, ENGINE.5, ENGINE.38, ENGINE.40, ENGINE.41, CART.3, ENGINE.42, ENGINE.43, ENGINE.39, CART.16, ENGINE.49, ENGINE.30, CART.17, ENGINE.50, ENGINE.53, ENGINE.55, CART.5 and IDE.1 host loop: the real page and a game''s page pass, six hundred and nineteen mutant pages fail under the browser, two hundred and fifty-three of them only over the engine''s module, and the time constant''s only by the sound case''s render (SKIPPED without a browser)'; Say = '^(pool: |control: the browser of the tabs did not answer)' },
    @{ Script = 'check_blit_floors.ps1';   Args = @('-Control'); What = 'ENGINE.1, ENGINE.2, ENGINE.8, ENGINE.17 and CART.12 blit floors: a clean table of six cases passes, twenty mutants fail, four of them the act case''s' },
    @{ Script = 'check_host_exports.ps1';  Args = @('-Control'); What = 'ENGINE.1, SPEC.3, ENGINE.39, CART.16 and ENGINE.30 export reader and judgment: twelve modules built in memory, a non-module' },
    @{ Script = 'check_engine_deps.ps1';   Args = @('-Control'); What = 'ENGINE.1 dependencies: a scratch copy of the three files passes, its mutants fail (seven for a git pin, eight for a registry pin); of five baselines, a git one and a registry one pass and three fail' },
    @{ Script = 'check_frame_floors.ps1';  Args = @('-Control'); What = 'CART.1, SPEC.3, CART.2, ENGINE.9, CART.12 and CART.9 frame floors: a clean table, a reasoned lowering, a row entering the history, a machine of one kind of core, a release of the measured source and a fixture rebuilt with the measured rows pass, twenty-eight mutants fail, a frame read as 0 ms, a row dropped from the history, a rung with no digest, an act row without its p95, two halves'' cascades apart, a naught row without its idle frame and two halves'' census apart among them; an entry added passes, an entry pasted over and one edited fail; thirteen fake runners, the clean one passes and twelve fail, a heap past its ceiling, a rung of another cartridge, a cascade of another deal and a census of another netlist among them' },
    @{ Script = 'check_crate_package.ps1'; Args = @('-Control'); What = 'REPO.4 the crate''s package: a scratch copy passes, seven mutants fail, a license copy drifted or missing, an include of cartridges/ in a test, a #[path] out of the crate, a manifest without its description or its own readme, and publish = false put back' }
)

# --- The shell each check runs under. ---
$shell = if (Get-Command powershell.exe -ErrorAction SilentlyContinue) { 'powershell.exe' } else { 'pwsh' }
$onWindows = $env:OS -eq 'Windows_NT'

# --- The phases (REPO.8). ---
# The checks whose browser renders sound in real time, run after the rest and
# one at a time: a starved processor fails the sound case.
$alone = @('check_host_loop.ps1')
$runDir = Join-Path ([System.IO.Path]::GetTempPath()) ('alonzo_checks_' + [System.IO.Path]::GetRandomFileName())

# One check started in its own process, its standard output and standard
# error each written to a file of the run's folder. A check writing to stderr
# is this script's ordinary business, not an error in it: the files take it
# whole, where `2>&1` on a native executable in Windows PowerShell 5.1 wraps
# each line in a NativeCommandError that under 'Stop' terminates the runner
# (found in Frazaro by trying to make its runner go red).
function Start-OneScript([string]$Path, [string[]]$Arguments) {
    $base = Join-Path $runDir ([System.IO.Path]::GetRandomFileName())
    $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $Path + '"')) + @($Arguments | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } })
    $start = @{ FilePath = $shell; ArgumentList = $argList; PassThru = $true; RedirectStandardOutput = ($base + '.out'); RedirectStandardError = ($base + '.err') }
    if ($onWindows) { $start['NoNewWindow'] = $true }
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process @start
    if ($onWindows) { $null = $proc.Handle }   # held, so that Windows PowerShell reads its exit code after it exits
    return @{ Proc = $proc; Base = $base; Watch = $watch }
}
# A started check's answer: its exit code, its output's lines read as the
# console would have decoded them, and its seconds. $Over, the lines of a
# check ended by the limit, stand after its output, and it fails.
function Complete-OneScript($run, [string[]]$Over = @()) {
    if ($Over.Count -gt 0) { $null = $run.Proc.WaitForExit(30000) } else { $run.Proc.WaitForExit() }
    $seconds = $run.Watch.Elapsed.TotalSeconds
    $lines = New-Object System.Collections.Generic.List[string]
    foreach ($f in @(($run.Base + '.out'), ($run.Base + '.err'))) {
        if (-not (Test-Path -LiteralPath $f)) { continue }
        $text = ''
        $fs = $null
        try {
            # read beside whoever still holds the file: a check ended by the limit may leave a child that does
            $fs = New-Object System.IO.FileStream($f, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
            $text = ((New-Object System.IO.StreamReader($fs, [Console]::OutputEncoding)).ReadToEnd() -replace "`r`n", "`n").TrimEnd("`n")
        } finally { if ($fs) { $fs.Dispose() } }
        if ($text -ne '') { foreach ($l in ($text -split "`n")) { $lines.Add($l) } }
    }
    foreach ($l in $Over) { $lines.Add($l) }
    $code = $(if ($Over.Count -gt 0) { 1 } else { $run.Proc.ExitCode })
    return [pscustomobject]@{ Code = $code; Output = $lines.ToArray(); Seconds = $seconds; Missing = $false }
}
# The memory free, in words, for the beat and the limit's lines.
function Get-FreeMemoryNote {
    try {
        if ($onWindows) {
            $os = Get-CimInstance Win32_OperatingSystem -ErrorAction Stop
            return ('{0:N1} of {1:N1} GB of memory free' -f ($os.FreePhysicalMemory / 1MB), ($os.TotalVisibleMemorySize / 1MB))
        }
        $info = [System.IO.File]::ReadAllText('/proc/meminfo')
        $free = [regex]::Match($info, 'MemAvailable:\s+(\d+) kB')
        $all = [regex]::Match($info, 'MemTotal:\s+(\d+) kB')
        if ($free.Success -and $all.Success) { return ('{0:N1} of {1:N1} GB of memory free' -f ([double]$free.Groups[1].Value / 1MB), ([double]$all.Groups[1].Value / 1MB)) }
    } catch { }
    return 'the memory free unread'
}
# The machine as it stands, for the lines of a check ended by the limit: the
# memory free, and the processes that have used the most processor time and
# that hold the most memory, each by its name, its id and its figure.
function Get-MachineNote {
    $out = New-Object System.Collections.Generic.List[string]
    $out.Add('the machine then: ' + (Get-FreeMemoryNote) + '; its processes by the processor time each has used, then by the memory each holds:')
    try {
        $all = @(Get-Process -ErrorAction SilentlyContinue)
        $timed = New-Object System.Collections.Generic.List[object]
        foreach ($p in $all) {
            $cpu = $null
            try { $cpu = $p.TotalProcessorTime.TotalSeconds } catch { }
            if ($null -ne $cpu) { $timed.Add([pscustomobject]@{ Name = $p.ProcessName; Id = $p.Id; Cpu = [double]$cpu }) }
        }
        $byTime = @($timed | Sort-Object -Property Cpu -Descending | Select-Object -First 6 | ForEach-Object { '{0} {1} {2:N0} s' -f $_.Name, $_.Id, $_.Cpu })
        $byMemory = @($all | Sort-Object -Property WorkingSet64 -Descending | Select-Object -First 6 | ForEach-Object { '{0} {1} {2:N0} MB' -f $_.ProcessName, $_.Id, ($_.WorkingSet64 / 1MB) })
        $out.Add('  ' + ($byTime -join ', '))
        $out.Add('  ' + ($byMemory -join ', '))
    } catch { $out.Add('  its processes unread: ' + $_.Exception.Message) }
    return $out.ToArray()
}
# A check ended with every process it started: taskkill's /T on Windows, where
# Windows PowerShell's Kill ends one process alone, and .NET's own elsewhere.
function Stop-OneScript($run) {
    try {
        if ($onWindows) {
            $null = Start-Process -FilePath 'taskkill.exe' -ArgumentList @('/PID', [string]$run.Proc.Id, '/T', '/F') -NoNewWindow -Wait -PassThru -RedirectStandardOutput ($run.Base + '.kill') -RedirectStandardError ($run.Base + '.kill2')
        } else { $run.Proc.Kill($true) }
    } catch { }
    try { if (-not $run.Proc.HasExited) { $run.Proc.Kill() } } catch { }
}
# A list's checks, each @{ Name; Path; Args; Alone; Missing }: side by side,
# at most one a logical processor, but those alone, which run after the rest,
# one at a time; each answered into $script:ListResults by its place and
# printed by $Print in the list's order once it and every one before it have
# ended. One run side by side past the limit is ended and fails, and a silence
# of a beat is broken by what still runs (THE LIMIT AND THE BEAT, above).
$sideBySide = [Math]::Max(1, [Environment]::ProcessorCount)
$script:Quiet = [System.Diagnostics.Stopwatch]::StartNew()
function Invoke-List($items, [scriptblock]$Print) {
    $script:ListResults = New-Object 'object[]' $items.Count
    $running = New-Object System.Collections.Generic.List[object]
    $waiting = New-Object System.Collections.Generic.Queue[int]
    $last = New-Object System.Collections.Generic.Queue[int]
    for ($i = 0; $i -lt $items.Count; $i++) {
        if ($items[$i].Missing) { $script:ListResults[$i] = [pscustomobject]@{ Code = 1; Output = @("not found at $($items[$i].Path)"); Seconds = 0; Missing = $true } }
        elseif ($items[$i].Alone) { $last.Enqueue($i) }
        else { $waiting.Enqueue($i) }
    }
    $next = 0
    while ($true) {
        while ($waiting.Count -gt 0 -and $running.Count -lt $sideBySide) {
            $i = $waiting.Dequeue()
            $running.Add(@{ Index = $i; Alone = $false; Run = (Start-OneScript $items[$i].Path $items[$i].Args) })
        }
        for ($k = $running.Count - 1; $k -ge 0; $k--) {
            $e = $running[$k]
            if ($e.Run.Proc.HasExited) { $script:ListResults[$e.Index] = Complete-OneScript $e.Run }
            elseif (-not $e.Alone -and $Limit -gt 0 -and $e.Run.Watch.Elapsed.TotalMinutes -ge $Limit) {
                $over = @(("ended by the runner's limit, {0:N1} minutes for a check run side by side; the lines above are what it had written" -f $Limit)) + @(Get-MachineNote)
                Stop-OneScript $e.Run
                $script:ListResults[$e.Index] = Complete-OneScript $e.Run $over
            }
            else { continue }
            $running.RemoveAt($k)
        }
        while ($next -lt $items.Count -and $null -ne $script:ListResults[$next]) { & $Print $items[$next] $script:ListResults[$next]; $next++; $script:Quiet.Restart() }
        if ($running.Count -gt 0) {
            if ($Beat -gt 0 -and $script:Quiet.Elapsed.TotalMinutes -ge $Beat) {
                $still = @($running | Sort-Object -Property @{ Expression = { $_.Index } } | ForEach-Object { '{0} for {1:N1} min' -f $items[$_.Index].Name, $_.Run.Watch.Elapsed.TotalMinutes })
                '  ....  still running: {0}; {1}' -f ($still -join ', '), (Get-FreeMemoryNote) | Write-Output
                $script:Quiet.Restart()
            }
            Start-Sleep -Milliseconds 50
            continue
        }
        if ($waiting.Count -gt 0) { continue }
        if ($last.Count -eq 0) { break }
        $i = $last.Dequeue()
        $running.Add(@{ Index = $i; Alone = $true; Run = (Start-OneScript $items[$i].Path $items[$i].Args) })
    }
}

$scripts = @(Get-ChildItem -Path (Join-Path $toolsDir 'check_*.ps1') -File |
             Where-Object { $_.Name -ne $selfName } |
             Sort-Object Name)

if ($Filter -ne '') {
    $scripts = @($scripts | Where-Object { $_.Name -like "*$Filter*" })
}

Write-Output "=== ALL STATIC CHECKS (each under $shell) ==="
Write-Output ''

New-Item -ItemType Directory -Path $runDir | Out-Null
$results = New-Object System.Collections.Generic.List[object]
$extraResults = New-Object System.Collections.Generic.List[object]
try {
    $items = @($scripts | ForEach-Object { @{ Name = $_.Name; Path = $_.FullName; Args = @(); Alone = ($alone -contains $_.Name); Missing = $false } })
    Invoke-List $items {
        param($item, $r)
        $tag = if ($r.Code -eq 0) { 'ok  ' } else { 'FAIL' }
        '  {0}  {1,-44} {2,6:N1}s' -f $tag, $item.Name, $r.Seconds | Write-Output
    }
    for ($i = 0; $i -lt $items.Count; $i++) {
        $r = $script:ListResults[$i]
        $results.Add([pscustomobject]@{ Name = $items[$i].Name; Code = $r.Code; Output = $r.Output; Seconds = $r.Seconds })
    }

    if ($WithExtras) {
        Write-Output ''
        Write-Output '=== THE OTHER VERIFIERS ==='
        Write-Output ''
        $extraItems = @($extras | ForEach-Object {
            $path = Join-Path $toolsDir $_.Script
            @{ Name = ($_.Script + ' ' + ($_.Args -join ' ')).Trim(); Path = $path; Args = $_.Args; What = $_.What; Say = $_.Say; Alone = ($alone -contains $_.Script); Missing = -not (Test-Path -LiteralPath $path) }
        })
        Invoke-List $extraItems {
            param($item, $r)
            if ($r.Missing) { '  {0}  {1,-44} {2}' -f 'FAIL', $item.Name, 'NOT FOUND' | Write-Output; return }
            $tag = if ($r.Code -eq 0) { 'ok  ' } else { 'FAIL' }
            '  {0}  {1,-44} {2,6:N1}s   {3}' -f $tag, $item.Name, $r.Seconds, $item.What | Write-Output
            # the lines of its output a verifier's row asks to be said, passing or not: the loop control's pool line,
            # what its runs took and what was made a second way, which a green night otherwise never shows
            if ($item.Say) { foreach ($ln in @($r.Output)) { if ([string]$ln -match $item.Say) { Write-Output ('        ' + $ln) } } }
        }
        for ($i = 0; $i -lt $extraItems.Count; $i++) {
            $r = $script:ListResults[$i]
            $extraResults.Add([pscustomobject]@{ Name = $extraItems[$i].Name; Code = $r.Code; Output = $r.Output; Seconds = $r.Seconds })
        }
    }
} finally {
    Remove-Item -Recurse -Force $runDir -ErrorAction SilentlyContinue
}

$passed = @($results | Where-Object { $_.Code -eq 0 })
$failed = @($results | Where-Object { $_.Code -ne 0 })

$extraFailed = @($extraResults | Where-Object { $_.Code -ne 0 })

# Anything that failed prints its own tail, so the answer does not need a
# second run to be actionable.
foreach ($f in ($failed + $extraFailed)) {
    Write-Output ''
    Write-Output ("--- $($f.Name) ---")
    $tail = @($f.Output) | Select-Object -Last 20
    foreach ($ln in $tail) { Write-Output "  $ln" }
}

if ($ShowAll) {
    foreach ($p in $passed) {
        Write-Output ''
        Write-Output ("--- $($p.Name) ---")
        foreach ($ln in @($p.Output)) { Write-Output "  $ln" }
    }
}

Write-Output ''
$total = $results.Count
$short = ($Filter -eq '') -and ($total -lt $expectedAtLeast)

if ($Filter -ne '') {
    Write-Output ("=== {0} check(s) matching '{1}': {2} passed, {3} failed ===" -f $total, $Filter, $passed.Count, $failed.Count)
    Write-Output '    (a filtered run does not test the floor - run it unfiltered for that)'
} else {
    Write-Output ("=== {0} checks: {1} passed, {2} failed ===" -f $total, $passed.Count, $failed.Count)
}
if ($WithExtras) {
    Write-Output ("=== {0} other verifier(s): {1} passed, {2} failed ===" -f $extraResults.Count, ($extraResults.Count - $extraFailed.Count), $extraFailed.Count)
}

if ($short) {
    Write-Output ''
    Write-Output ("FLOOR: {0} check(s) found, but {1} were expected. A check has been deleted," -f $total, $expectedAtLeast)
    Write-Output '  renamed out of the check_*.ps1 glob, or moved. That is not a failure any of'
    Write-Output '  them can report, which is why this floor exists. If the reduction is'
    Write-Output '  deliberate, lower $expectedAtLeast in this file and say why.'
}

if ($failed.Count -gt 0 -or $extraFailed.Count -gt 0 -or $short) { exit 1 }
Write-Output ''
Write-Output 'ALL GREEN.'
exit 0
