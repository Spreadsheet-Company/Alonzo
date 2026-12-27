# Alonzo, the browser's Lisp machine

*Abstract: A self-aware game engine in WebAssembly (whose extension language is
VLA (Visual Lisp [for] Applications), whose scene is a grid of cells, 
whose devices are sheets, and whose telos is Frazaro, a spreadsheet generator).*

---

Demo: [https://spreadsheet-company.github.io/Alonzo/index.html](https://spreadsheet-company.github.io/Alonzo/index.html)

## What is Alonzo?

> Preamble: A Lisp machine was a computer whose language went all the way down:
> the machine understood the language's data, and the microcode was written to
> it. Alonzo is that idea in the one machine everyone already has, the
> browser, with the honesty the browser imposes. A WebAssembly module sees
> only its own memory and the functions its host hands it, so it cannot draw
> a pixel or hear a key except through one of those, and the stack stops at
> the draw call, which is rented. "All the way down" means down to the draw call.

Three things, with three names:

- **Alonzo** proper is the runtime (devices + clock): a Screen, an Audio, an Input, a Clock, a File, a Camera, and a Write sheet mapped into VLA's grid, as uxn's Varvara maps its devices into memory, and a loop that writes the input and clock cells, asks the language to step, reads the Screen sheet and the effect cells, and draws. Every input is a cell the engine writes. Every effect is a cell it reads. The engine's whole contract is four calls into the language: load a cartridge, write cells, step, view.

- **VLA** is the machine: a Lisp whose heap is a grid, in its own crate, `vla-lang`, cut out of Frazaro's core.

- **Frazaro** is the set of natural language bridges into and out of it: from English and the other phrasebooks to VLA, with a proof per sentence, and from VLA to the
spreadsheet hosts and back.

> Thesis: "A spreadsheet is a member of class game." A sheet (of colored cells) is a framebuffer, a cell that is a formula of its neighbors is a fragment shader, and a recalculation is a frame. A spreadsheet is therefore a game whose frame rate is one, and an engine that can draw sixty can draw one.

To a game programmer: Alonzo is a data-oriented entity-component
system [ECS] where the systems are formulas, the scheduler is the
dependency graph, every component is inspectable live, and rollback is
free. A sheet is an archetype table, a row is an entity, a column is a
component, and one formula filled down a column is a system, run every
frame over every row. The order of the systems is read off their
references and never declared; a cell has one formula, so no two systems
race for it; and since the state is nothing but cells and every step is
deterministic, rolling back is restoring cells and stepping again. The
reading in full, with where it does not fit, is `docs/ALGEBRA.md` §10.6.

## What exists today

The first commits: the constitution, the work and the record, an empty
crate that builds for the browser with an import section of zero entries,
and the checks that hold it there; then the first brick, the viewport, the
Screen device in grid mode over the view record (`KERNEL.5`, a Frazaro item
laid here), with its page and the checks that hold it; then the host half
of the loop (`ENGINE.1`'s first slice), run against a fake module of the
engine's exports, with the Life cartridge as its fixture; then the engine's
own module (`ENGINE.1`'s second slice), the `alonzo` crate over the language
crate's machine, so that the same host runs Life as the language computes it,
every cell of every frame, and the fake module stays the double its oracle
drives; then the frame path's oracle (`ENGINE.2`), the plane the host draws
held to the view record of the same window, byte for value, through the
Camera's window and into the canvas's pixels, over a test card that holds
every kind of value a Screen cell can; and the frame path itself over the
engine's module, the language keeping the Screen's plane at each frame's
end, so that a view is a copy, held to the blit's floors; then the Input and
Clock devices (`ENGINE.3`), the Clock's three cells held at a person's
write, the host choosing a seed at the load and stepping at the rate the
Clock holds, the pointer written in the Screen's own cells, and an input
card that draws every cell the host writes before a step; and the replay,
every write a run makes kept by the host and played back to the same
frames, the card's own replay committed beside it with the sheet it ends
in. And the Audio device (`ENGINE.4`), the Audio sheet's
four voices sounded by the Web Audio graph's own oscillators and gains,
scheduled on the audio clock and never the animation clock, heard after a
person presses Sound on, with a sound card that plays every feature of a
voice, the schedule held to the cells by the loop's oracle and the sound
itself measured by an offline render, pitch, loudness, rests and onsets,
and the card's own replay committed beside it with the Log it ends in.
And the first game, Sand (`CART.2`, closed 2026-10-12): a falling-sand toy
on the 320 by 200 Screen, sand, water and walls painted with the mouse,
whose rule is a chain two hundred rows deep, each row reading the row
beneath it in this frame. Water falls as sand does and then moves sideways,
so it spreads and never settles. Every frame is held to a sand written by
hand, and its opening, sand and water raining together, is measured into
the floors beside Life's. A person's painting session is its replay, every
frame held, its end the golden. And the second game, Kairos (`CART.4`,
closed 2026-10-12): the stacking game in the shape of the arcade cabinet of
2004, the first with a win and a loss. Stop each row of lights over the row
beneath; the lights not over a light fall, and a row with none ends the
game; take the minor prize at level 11 or go on for the major at 15. Its
Levels sheet is the cabinet's operator menu in the open, every level's speed
and the window in which a press stops a row where it stands, so a rigged
cabinet is an edit anyone can read. It is the first game written in the
kit's words, and every frame is held to the game written twice more by
hand, in Rust and in the page. The owner's two games are its replay, every
frame held, its end the golden.

| File | What it is |
|---|---|
| `docs/CHARTER.md` | the thesis, the honest bottom, the seven rules and the frame, the lineage, the social hypothesis stated so that it can fail, the first numbers, what is not built, the license |
| `docs/ROADMAP.md` | the open items, in the order each makes the next cheap, with the standing decisions `AD-1` to `AD-7` |
| `docs/REARVIEW.md` | the closed ledger, the sittings, and each item's full scoping before it is built |
| `docs/RELEASES.md` | the release notes, newest first, each written before its tag: what a release holds and measures, its items by ID, and what it does not hold |
| `docs/SPEC.md` | the specification, version 8: a held key's repeat since 2026-11-18, a `(spec 8)` cartridge's Commands sheet's fifth column, `repeats`, saying which commands a held key runs again, a repeat taken only when it is fresh; a command's key with modifiers since 2026-11-17, `Ctrl+ArrowRight` in a `(spec 7)` cartridge's Commands sheet, matched as the page's keymap matches a binding; the keyboard's sheets since 2026-10-20, `(game ...)`, `(work ...)` and `(read ...)` a `(spec 6)` cartridge's, the sheets whose keys are the game's, the sheets a person types into and the read-only sheets; an act settled at rate 0 since 2026-10-18, `(settle K)` a `(spec 6)` cartridge's, and an act's place and a press over a cell at rate 0; a cartridge's own commands since 2026-10-17, its Commands sheet and the Input sheet's twentieth row a `(spec 5)` cartridge's alone, and a grid cartridge's views on its own sheets since 2026-10-15, version 4's two rows a `(spec 4)` cartridge's; the cell as the unit with two renderers of one model, the device sheets cell by cell with the Camera and the Write sheet among them, the four calls and their records, the frame's order and rate zero, the determinism rules, the cartridge's one file and its source, VLA with template macros, which the pass expands into the rows the engine loads, an act of its own at the command line or in the page, the host's duties, reflection and the rule that the step computes values and never formulas |
| `docs/ALGEBRA.md` | the horizon: design theory marked per idea and never a source of items; four readers of the engine, the course corrections a later specification might take, the crowds, and linear algebra as a first-class paradigm of the formula language, with its ladder; then a later sitting, the literature of computer science read for the engine's speed, monotonicity, extensibility and elegance, the engine read as an entity-component system among it |
| `docs/2030.md` | the algebra's sibling, the three sittings of 2026-10-25: the stack measured beside Excel and read as what a pocket calculator lacks, a source, a history, a proof and a frame rate; the IDE, the CLI and the arcade mapped onto the grid, with the order recommended and the items minted that day by ID; what the finished roadmaps unlock by 2028; twelve moonshots for 2030 with the small ones in nanoseconds and kilobytes; and VLA in 2030, the four notations, what the lines teach and the seventeen gaps the author of 2030 would send back, marked per idea and never a source of items |
| `engine/` | the `alonzo` crate: the engine's sixteen exports over `vla-lang`'s machine, the pass and the pass with a door's values, the language's mover and a file's lines read and written (`src/abi.rs`), the reader of the templates a cartridge says a file's lines by (`src/lines.rs`), what the engine adds to it, the manifest, the device sheets' checks, its own sheets and the Clock's frame (`src/cartridge.rs`), and its own refusals (`data/messages.vla`); the pass, a cartridge's source expanded by the language's expander into the rows a load takes (`src/pass.rs`); the language crate its one dependency; a sand written by hand, `src/sand.rs`, which the tests and the runner hold Sand to, and a lattice written by hand, `src/superposition.rs`, which the tests, the runner and the session hold Superposition to, with the floors' scripted player and the deepest deal of a world; and a board written by hand, `src/seiyaku.rs`, which the tests hold Seiyaku to, with two solvers, backtracking over bits and exact cover, the grader of three techniques and the generator of its book; and a netlist written by hand, `src/naught.rs`, which the tests and the runner hold Naught to, with the bench's two circuits, its two placements, by fill and shuffled with every gate its own shape, and the census each plans; each cartridge's `describe`, its census of the plan among its rows, held to a golden in `testdata/describe/`; and five examples, `examples/frames.rs`, the native runner of the frame floors, `cargo run --release --example frames`, `examples/expand.rs`, the pass at the command line, `cargo run --release --example expand`, `examples/seiyaku.rs`, Seiyaku's book written into its source, `cargo run --release --example seiyaku`, `examples/naught.rs`, Naught's bench written into its source, `cargo run --release --example naught`, and `examples/play.rs`, a playtest's session of Sand played as the host plays it, every frame held to the sand by hand, `cargo run --release --example play`, and of Superposition played by the floors' scripted player through four worlds, `cargo run --release --example play -- cartridges/superposition/superposition.vla` |
| `web/` | the host shim, `host.js`, the loop of the specification's section 5; the fake module, `fake.js`, a double of the eleven exports the loop calls; the viewport, `viewport.js`, one plain script the first game takes as a file, which since `ENGINE.8` draws a grid cartridge's Screen for the host, a formula's value, the look map, the rows' heights and, since `ENGINE.28`, a format's font, alignment and edges read from the record, and since `ENGINE.37` a sheet's conditional formats, the rules a cell's lit row names folded over what it draws, and a font's underline and strike as Excel draws them, and since `ENGINE.5` Save and Open, a running game written to a file of the person's as a cartridge that opens at its frame, and since `ENGINE.38` a person's unsaved work kept in the browser and offered back after a tab closed or crashed, a keyframe and the frames since, every frame's record replacing the last with the person's scroll and selection kept; and the page, built from `index.template.html` with the eleven cartridges, their sources and the library they include, and thirteen records the door and the language printed, each text a block its builder writes, so that a game vendors the template unchanged (`ENGINE.15`). Opened plainly it is a full-screen player (`ENGINE.14`), opening on an empty sheet with the cartridges after it in the picker: the window the game's under a slim bar, a grid at its cells' own sizes with its sheet tabs answered by the host, and a drawer headed by the editor (`IDE.1`'s first slice), the source, each library it includes, the cartridge, the replay and the keymap a tab each, the lines numbered, a refusal marked at its line and a find bar, the source applied to the game that runs by one key, and holding the log, any sheet live, the source built into the cartridge by the pass and loaded as two presses, and the replay played or copied; the Audio sheet sounds after Sound on. Its other modes are the bench: the loop's oracle, the render oracle, the viewport over the fixtures, and the blit's, the frame floors' and the render floors' instruments; `web/README.md` is the page and the APIs |
| `cartridges/` | the cartridges this repository ships, 0BSD so that one may be copied: `life/life.vla`, Conway's Life on a 320 by 200 plane, its first frame a seeded soup, and `gun/gun.vla`, Gosper's glider gun on the same plane, its pattern a Seed sheet: the two fixtures of the engine's frame floors; and `testcard/testcard.vla`, the plane's test card, every kind of value a Screen cell can hold under a Camera that pans a column a frame, the fixture of the frame path's oracle; and `inputcard/inputcard.vla`, the input card, every cell the host writes before a step drawn on a plane, the buttons of four players, the mouse, the wheel, the keys, the Clock and the dice, the fixture of the Input and Clock devices' oracle, with its replay beside it, `inputcard.replay.vla`, and the replay's golden, `inputcard.golden.vla`, the Tally sheet it ends in; and `soundcard/soundcard.vla`, the sound card, the Audio sheet's four voices playing the four waves, a scale, two chords and a slide under a swell, an eight-second loop, with a tick on every press, a Knobs sheet a person turns, a Log of the voices and a waterfall of the notes on the Screen, the fixture of the Audio device's oracle, with its replay beside it, `soundcard.replay.vla`, and the replay's golden, `soundcard.golden.vla`, the Log of the last 32 frames' voices it ends in; and `sand/sand.vla`, Sand, the first game, a falling-sand toy that opens raining Life's soup from its top third as grains of sand and water, painted with the mouse, sand, water, wall or empty picked with the keys, its rule a Stay sheet, a Side sheet and the Screen, each one fill, and a Tally of every row, the third fixture of the frame floors, with its replay beside it, `sand.replay.vla`, a person's painting session of 2,085 frames, and the replay's golden, `sand.golden.vla`, the Tally it ends in; and `gridcard/gridcard.vla`, the grid card, the first grid cartridge, every kind of value, format and look a grid cell can hold, drawn by the viewport through a Camera an edit moves, the fixture of the grid's oracle (`ENGINE.8`); and `kairos/kairos.vla`, Kairos, the stacking game in the shape of the arcade cabinet of 2004, the first game with a win and a loss: stop each row of lights over the row beneath, the minor prize at level 11 taken or refused, the major at 15, its board lying on its side on a plane in Lovelace Lavender, its Levels sheet the cabinet's operator menu in the open, every level's speed and window, with its replay beside it, `kairos.replay.vla`, the owner's two games of 3,469 frames, and the replay's golden, `kairos.golden.vla`, the Tally it ends in (`CART.4`); and `superposition/superposition.vla`, Superposition, the large board, a mine-clearing game on a lattice of 512 by 512 sites at rate zero, every site safe and decayed at once until it is observed: Space observes the site the selection stands on, B boxes it, C collapses a reading its boxes equal, N branches to another world, a decay observed counted and the experiment going on, a box beside a reading of nothing opened by the cascade that reaches it, each act's cascade settled inside it, `(settle 4096)`, its Field the grid itself, its sites from A1 and nothing past them, `(bound "Field")`, its Field and Observer the game's and read-only and its Constants a person's to type into, `(game ...)`, `(read ...)` and `(work ...)`, all the page's version 6, its lattice three layers of 262,144 formula cells, the Decays, the Readings and the Field, in Lovelace Lavender, each site edged in the gridlines' gray by its look (`CART.12`; `ENGINE.28`), the fourth fixture of the frame floors, its idle frame, an act's latency over a scripted session and its deepest cascade, with its hand beside it, `superposition.hand.js`, its replay, `superposition.replay.vla`, the owner's session at its hand test, 18 acts over 118 frames in one world, carried onto the lattice at A1, and the replay's golden, `superposition.golden.vla`, the Tally's row sums it ends in; and `seiyaku/seiyaku.vla`, Seiyaku (制約, "constraints"), the owner's number-placement puzzle at rate zero, eighty-one variables in nine rows, nine columns and nine boxes, each a constraint holding each value from 1 to 9 once: 1 to 9 assign a value to the variable the selection stands on, Backspace retracts it, Q W E, A S D and Z X C mark a value in its domain, each key where its mark stands in the cell, F fills every unassigned domain with the values its constraints allow, R retracts every assignment, N deals a new instance and G moves the next one's grade, I says the next inference of three techniques and, pressed again, applies it, P propagates to the fixed point and says where it stopped, U retracts what inference assigned and M draws only the marks the constraints still allow; its boxes drawn by their edges and the Board framed on every side, standing from B2 behind a margin, a given in black and an assignment in the family's deep lavender, both bold at twice the marks' size, the marks each in its third of the cell, a violated variable drawn red, the satisfied board in Lovelace Lavender with every digit white, and, while I or P has lit the words, the inference they say lit, its place in Lovelace Lavender and what it is read by on a pale lavender, a domain left empty drawn as ∅ on the red, each variable holding its own digit and six conditional formats lighting it (`CART.14.1`), the Board and the Constraints boards a person plays and never writes by hand, and its keys listed beside it, bold, which stands on the canvas's gray; its constraints counted by `COUNTIF` over overlapping ranges no other cartridge holds, its rows, columns and boxes; its book 128 puzzles, 32 a grade, each with one solution, written into its source by `engine/examples/seiyaku.rs`, and every instance a symmetry of one of them (`CART.14`), with its hand beside it, `seiyaku.hand.js`, its replay, `seiyaku.replay.vla`, the owner's session at its hand test, and the replay's golden, `seiyaku.golden.vla`, the Constraints sheet it ends in; and `naught/naught.vla`, Naught: *Vel et Aut*, a bench of logic gates named in Latin at rate zero, NON, ET, VEL, AUT, NON-ET (Sheffer's stroke) and NEC (Peirce's arrow), each a macro of its source writing one formula of arithmetic over 0 and 1, VEL the greater of two and AUT the parity of their sum: a 16-bit ripple adder from A1 and an 8 by 8 array multiplier from I1, 400 gates laid by fill, every 1 in Lovelace Lavender, its switches values a person types on their cells, the palette writing each, and every gate they reach computed in the edit's frame, row 1 naming each column, the switches' letters and the gates' Latin names, the cartridge opening on its Lesson, a sheet of its own that teaches the bench, read-only, `(read "Lesson")`, the Bench a sheet a person types into, `(work "Bench")` (`SPEC.5`), and between them the game, fifteen levels, a sheet each, from I NON, NOT from NON-ET alone, to XV MACHINA, a toy CPU that runs a program typed on its `ROM` sheet, `(work "ROM" "Bench")`, the game's sheets, `(game ...)`, where T tests every input a settle step, N and P move, R resets, Space, a click, 1 and 0 set a switch, C ticks the clock of the flip-flops the last six keep and G runs it until they stand still or have spent every state, and stars count the gates against a budget and the least known (`CART.9`'s third and fourth slices), the bench settling, `(settle 65536)`, so that the page opens it on its values, its bench a block of its source written by `engine/examples/naught.rs` (`CART.9`'s first slice, the instrument): the fifth fixture of the frame floors, the same bench at a 4,096-bit adder and a 64 by 64 multiplier, laid by fill and shuffled with every gate its own shape, whose difference is the regularity premium; with its hand beside it, `naught.hand.js`, the netlist and its writer in the page, its replay, `naught.replay.vla`, the owner's session through its first two levels and a stand-in after it, the other levels, 38 switches of the bench written and a switch written over, and the replay's golden, `naught.golden.vla`, the Bench it ends in; and `brickwork/brickwork.vla`, Brickwork, the falling-block game on a spreadsheet's grid at 60 frames a second, its wall a range of 14 columns by 24 courses with the column letters and row numbers kept, nine bricks of one to eight cells, none with a left and a right hand, white on a midnight plum wall, each landing place shown by a Lovelace Lavender shadow, each course cleared a level and the score, quickening the fall, and its pace and each brick's count in a bag a Pace sheet in the open; and since its second slice, the page's version 7, Ctrl+← and Ctrl+→ sliding a brick to the edge of its region, Ctrl+↓ sending it to its shadow unlaid, and Ctrl+X cutting it to a Clipboard beside the next three, whose brick comes back at the next cut (`CART.3`, its first two slices); and `afterlife/afterlife.vla`, Afterlife's sheet, a tool at rate 0 and no game, a reel's Prolog facts, one person's recorded answers and the lines that lead from one to the next, in eight tabs, a tab a relation, a column an argument and a row a line of the file, which the page's Open reads from a reel's file, a `.prolog`, and its Save writes back into that file, byte for byte, by the lines its Format tab says, its golden `walter.prolog`, the reel of Walter Alder, who is invented (`CART.16`; `ENGINE.49`); and `cycles/cycles.vla`, Cycles, one person against the house on one sheet at rate 60, the arcade's first opponent: two cursors that each write the cell they enter with the step's number, the first to enter a written cell the loser, and the house a Mind sheet, a row a door of its cursor and a column a sentence of the genre's guide, its words at the column's head and its weight under it, every count and the choice a cell anyone reads; its sheet 40 cells a side; the room through a door counted by a wave spread nine sheets a frame; and a Layout sheet where any cell a person fills is a wall from the next round, gray beside your white (`CART.17`, its first slice); and `fragments/fragments.vla`, Fragments, a generative ambient piece at 60 frames a second for the Audio device's four voices, patched from a rack of modules, a tab each, Tempo, Steps, Random, Chaos, LFOs, Harmony, Envelopes and Voices, whose knobs are cells a person types into while it plays, a number, or a formula naming another module's jack, which is a cable, `=0.45*env_3`; its circuits a read-only Patch sheet, every knob as its circuit reads it and every jack's value as it moves, and its Roll the four voices drawn as a piano roll flowing from right to left past now, a bar at its right edge, every panel at one zoom of the patch, 125%; and since its third slice, the page's version 12, the patch as a sheet, its modules of sound, Filters, Mixer, Echo and Space, each voice through a filter and a channel of a mixer into the speakers, an echo answering from side to side and a space of six delays, the Web Audio graph's own nodes as rows of a Nodes sheet and the cables between them as rows of a Cables sheet, both read-only and the host following them at every frame; and since its fourth slice a form, a Scenes tab of sections, each its length in bars and where it takes four macros, density, brightness, echo and space, which the patch cables into the tracker, the filters, the echo and the space, the sections turning in order at the downbeat and the macros gliding there; and since `IDE.1`'s first slice, the page's version 13, a beat, the last frame of each bar, so that its patch changed in the editor while it plays is written on the downbeat; and since its fifth slice, the page's version 14, a MIDI port, a Keyboard tab whose key transposes the piece and whose wheel opens its filters, and an Instruments tab that plays its four voices out to instruments on channels 1 to 4, through a MidiIn sheet the host writes and a MidiOut sheet it sends once a person presses MIDI on, the piece as it was with nothing plugged in; with its hand beside it, `fragments.hand.js`, which reads a cable's formula itself, its replay, `fragments.replay.vla`, the owner's performance, twenty knobs turned over four and a half minutes, and the replay's golden, `fragments.golden.vla`, the Patch sheet it ends in (`CART.5`, its first five slices). Each is written as a source beside it, `<name>.source.vla`, the file to read and copy, which the pass expands into the cartridge; `common.vla` is the library of template macros the sources include, a sheet named once over a run of its rows, a palette, a palette with a name, the Keys sheet's labels and keys and the Audio sheet's header, to copy, change and outgrow; and, since `KIT.1`, the kit's first verbs, each one formula row named for what it means: the first frame, a press on its rising edge, a count, a hold and the dice, with a cartridge's sheets, its labels and headers, and the Keys sheet as the specification tabulates it; and, since `KIT.2`, the picture, a string a row of cells and a character a cell through a legend, PICO-8's hex digits or a cartridge's own, in which the gun's Seed is drawn; and, since `CART.4`, the verbs `every` and `since`, the look map, a still Camera and the Write sheet's row, which Kairos is written in; and `modular.vla`, since `CART.5`, the second library, a rack of modules a patch includes after `common.vla`, each module a tab of knobs and a block of the Patch sheet, its jacks Excel's defined names, and since its third slice four modules of sound, each writing its nodes and cables into the Nodes and Cables sheets |
| `tools/` | the checks: the import allowlist and the sixteen exports read off the wasm, the one dependency held on the manifests and the lock, the license map verified against the tree, the page's offline doctrine and the host held to the Web Audio graph's own nodes, the fixtures' pins, the render oracle and the host loop's oracle under a headless browser, the cartridges held to the specification's section 7, the render and blit floors, the frame floors with their allocation ceilings, and the crate's package, the License and the NOTICE in it and no build-time include outside it; the builder of the page; the frame floors' instrument, `bench_frames.ps1`, which measures Life, Sand, Superposition and Naught natively and in the browser with Windows' power throttling opted out; and the runner that reports one total |
| `.github/workflows/` | `checks.yml`, the checks, the crate's build, lint and tests, its package built and its own tests run from it, and the page's build and oracle on every push and pull request, in three jobs side by side; `controls.yml`, the controls that prove each check on its mutants, nightly and by hand; `publish.yml`, the crate published to crates.io by hand from a release tag, a rehearsal unless asked to upload, with no stored token; and `pages.yml`, the page built from the engine's module and deployed to GitHub Pages at each release |

What the first release, 0.1.0, shows (`REPO.4`, `docs/RELEASES.md`): Conway's
Life on a 320 by 200 sheet, every cell the same formula of its eight
neighbors, stepping in 2.9 ms natively and 4.2 ms in the browser, 342 and
235 frames a second, where the bar the first release was to clear was
thirty. Counted as the floors count, that is 21.5 and 14.8 million cells a
second, against the charter's line of two million (`CART.1`; the floors'
tenth baseline, over `vla-lang` 0.9.3). A board of a million formula cells
steps at about 17 frames a second natively and 14 in the browser
(`ENGINE.9`). The first game after Life is a falling-sand toy (`CART.2`),
and the next a stacking game (`CART.4`), both built here. Where the games
after them live, one repository for them all or one each, is `REPO.5`'s to
decide; the first of them, Buffet, has its own. The engine is the crate
`alonzo` on crates.io, and its page is deployed at each release to
https://spreadsheet-company.github.io/Alonzo/.

## Building

A Rust toolchain with the `wasm32-unknown-unknown` target; the repository's
`rust-toolchain.toml` picks it for you. Then:

```text
cargo build --workspace
cargo build --release -p alonzo --target wasm32-unknown-unknown
```

The first fetches the language crate, `vla-lang`, from crates.io at the one
version `Cargo.toml` pins, or from Frazaro's repository at a commit while the
engine waits on a change the language has not yet released. The second writes
`target/wasm32-unknown-unknown/release/alonzo.wasm`, the module a page
loads. Its import section is read on every push and held to a list of the
host's functions and nothing else (`REPO.2`), the count zero today; its
export section to the specification's sixteen names; and the engine's
dependencies, in the manifests and the lock, to the language crate alone.
`tools/build_web.ps1` then builds the page with the module in it.

## The rules

1. **VLA's seams are the interface, and Frazaro is a door.** The engine
   consumes `vla-lang` and never `frazaro-core`; a game's dependency tree
   holds the language crate and the engine crate and nothing of Frazaro's.
2. **Every early brick is also a Frazaro item, laid where it is first
   needed.** The item's ID stays Frazaro's; the code lands here when it is
   the clock's.
3. **Nothing the browser rents is rebuilt until a measurement says the rent
   is the bottleneck.** The rasterizer, the shaping engine and the fonts
   stay the browser's.
4. **Frazaro has no clock; Alonzo is the clock.** What can be a golden is
   the language's or Frazaro's; what can only be measured is the engine's.
5. **The engine's imports are the host's functions, named by hand and held
   to a list; the engine crate depends on the language crate and nothing
   else.** No generated glue, and no outbound network call, ever. The first
   specification needs no import at all: every device is a sheet read or
   written through the module's exports.
6. **Everything the engine holds is a cell of a named sheet, viewable and
   writable through the two calls.** The key map, the palette, the clock
   and the previous frame are sheets a person can open and change;
   `docs/SPEC.md` is the page that lays them out.
7. **The step computes values and never formulas.** A formula enters the
   grid by `load` or by a `write` made on a person's act; the engine's own
   effects write values. The grid writes the grid in data, through the
   Write sheet, and never in code, and a test holds it: the formula cells
   are equal before and after a step.

## Contributing, security, the name

A contribution enters by a device or a cartridge, and an accelerator enters
behind the reference's frames; `CONTRIBUTING.md` says what each needs.
Vulnerabilities go to the address in `SECURITY.md`, never to a public
issue. "Alonzo" is a name held by Spreadsheet Company; a fork is welcome
under the licenses and needs its own name (`TRADEMARK.md`).

## License

Apache-2.0 for the engine; 0BSD for the cartridges, so that one may be
copied to start your own; CC-BY-4.0 for the documents. `REUSE.toml` maps
every file. A game written on Alonzo is its author's.
