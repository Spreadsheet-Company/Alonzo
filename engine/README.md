# alonzo

**The browser's Lisp machine: a game engine in WebAssembly whose language
is VLA, whose scene is a grid of cells, and whose devices are sheets.**

A Lisp machine was a computer whose language went all the way down. Alonzo
is that idea in the one machine everyone already has, the browser, with the
honesty the browser imposes: it stops at the draw call, which is rented.
The language is VLA, the Lisp that Frazaro is written in, held to one
meaning by two implementations and a treaty, and cut into a crate of its
own, `vla-lang`. The scene is VLA's grid, a sheet of cells. The devices are
sheets too: a Screen, an Audio, an Input, a Clock and a File sheet, which
the engine writes before each step and reads after it, so that every input
is a cell the engine writes and every effect is a cell it reads. The first
game on it is Frazaro, the spreadsheet, because a spreadsheet is a game
whose frame rate is one, and an engine that can draw sixty can draw one.

## What this crate holds today

The engine's module. Built for `wasm32-unknown-unknown` it exports sixteen
names and imports none: `alonzo_load` takes a cartridge's bytes and answers
a handle; `alonzo_write` takes rows in the one notation; `alonzo_step` takes
a budget in cells and may yield, so the page never freezes; `alonzo_view`
answers one window of a sheet as the view record or as the plane, a byte a
cell; with `alonzo_describe`, `alonzo_unload`, the memory pair, the ABI
number and the version beside them; `alonzo_expand`, the pass below, and
`alonzo_expand_given`, the same with a door's values, neither taking a
handle; `alonzo_moved`, the language's mover, by which a paste moves a
formula's references; and `alonzo_file_read` and `alonzo_file_write`, a
file's lines read into a cartridge and a grid written as the file. The grid, its rows, the previous
frame's twin sheets, the step in dependency order and the views are the
language crate's, `vla-lang`'s machine; what this crate adds is what an
engine is:

- the cartridge's manifest, read by the language's own reader and refused
  by name when a directive is missing, doubled, unknown or out of range;
- the device sheets, Screen, Palette, Input, Keys, Clock, Audio, File,
  Camera and Write, since the page's version 5 a cartridge's own
  Commands, a row a command (`ENGINE.25`), and since version 9 its Format,
  the lines of a file it reads (`CART.16`), each held to its layout at load
  and at every write, a
  formula refused where the host writes and a derived write refused where
  the host writes, the volatile functions refused with the Clock named;
- the engine's own sheets, made at load: the Clock's frame, rate and seed,
  the File's name and size, and the Input sheet when a cartridge holds none;
- the frame number written into the Clock as the first act of every step,
  the only clock there is;
- since the page's version 6 (`CART.12`), an act settled: a cartridge that
  says `(settle K)` at rate 0 steps again after each act, with no act, while
  the last frame changed a formula cell's value or had a write before it,
  the language's fixed point (`vla-lang`'s `Machine::changed`), at most K
  steps, the step's answer saying `settling` or `unsettled` until it has
  settled; its Clock counts acts, and the act's press and command are
  released before the first settle step, so that a native player steps a
  settle as the page's host does (`Cartridge::settle`, `step_row`);
- since the same version, a sheet bound to its extent, `(bound "<sheet>")`,
  and the keyboard's sheets (`SPEC.5`): `(game ...)`, the sheets whose keys
  are the game's, `(read ...)`, the sheets no person writes, and
  `(work ...)`, the sheets a person types into, each naming the sheets it
  holds once each, read into the manifest (`Manifest`'s `bound`, `game`,
  `read` and `work`) for the host that keeps a person's keys to them;
- since the page's version 7 (`CART.3`'s second slice), nothing new to load:
  a command's key with modifiers, `Ctrl+ArrowRight`, is the host's to read,
  so a `(spec 7)` cartridge loads, is checked and describes as a `(spec 6)`
  one;
- since the page's version 8 (`ENGINE.39`'s first slice), the Commands
  sheet's fifth column, `repeats`, whether a held key's repeat runs a command
  again, the host's to read: a `(spec 8)` cartridge's sheet is held to
  `A1:E101` and an earlier one's to `A1:D101`, as before;
- since 0.4.0, a save read back (`ENGINE.5`): the page's Save writes a
  running game as a cartridge, and the load reads a file one form at a time,
  the language's `each_form`, refusing one over 16 MiB before it reads a
  form (`MAX_CARTRIDGE_BYTES`); opens it at the frame its Clock holds and
  keeps the Clock's rate and seed, so that a rate a person set survives a
  save as a seed the host chose does; and sets aside every `(draft ...)` form, a
  box of the page's drawer that a save carries and the page alone reads back
  (`ENGINE.40`);
- since the page's version 9 (`CART.16`'s second slice), a file's lines: a
  `(spec 9)` cartridge's Format sheet says a file's type and each kind of its
  lines as a template, a hole a column, `follow({A:name},{B:text@23}).`,
  read by `src/lines.rs`, which knows no file's format; a file of that type
  read into the cartridge's text (`Cartridge::opened`) and a grid's sheets
  written as the file (`Cartridge::file_text`, `save_text`), the module's
  fourteenth and fifteenth exports;
- since 0.5.0, the language at 0.15.0: an `(empty ...)` row, a cell given
  back to no value as Excel's ClearContents gives it (Frazaro's
  `KERNEL.46`), held at a write to the places a `cell` row is and refused
  the Clock's three cells; and a source's parameter given a door's value
  (Frazaro's `VLA.11`), `pass::expand_given` and the module's sixteenth
  export, `alonzo_expand_given`, where a door once appended a second
  definition, which the language now refuses;
- `describe`, the manifest, the devices and the budget, and since
  `vla-lang` 0.9.2 the machine's census, the plan as rows, a row for each
  shape with its cells, its levels, its runs and the path each of its reads
  takes, since 0.10.0 a slice of a sheet's numbers (`stride`), a cell's slot
  or an array among them, and a shape whose cells computed alone keep the
  walk marked `unlowered`, so that what a cartridge costs a frame is read before a frame runs
  (Frazaro's `KERNEL.30`, laid here; each cartridge's held to a golden in
  `testdata/describe/`, which `ALONZO_BLESS=1 cargo test describe` writes
  again);
- the engine's own refusals, a catalog of fifteen in `data/messages.vla`:
  the ninth a cartridge's source handed to the load, which never expands;
  the tenth a file over 16 MiB, `cart-too-large` (`ENGINE.5`); the eleventh
  a person's write into the Clock, its frame, or a rate or a seed outside its
  range (`ENGINE.3`), and since 0.5.0 an `empty` row there too; the twelfth a
  value in a version 5 cartridge's Commands sheet that is no command's name,
  or a name written twice (`ENGINE.25`); and version 9's three, a defect of
  the Format sheet by its cell, a line of a file no template reads by its
  number, and a row no line says by its cell (`CART.16`).

Beside the engine, the pass (`src/pass.rs`, `docs/SPEC.md` section 7.8): a
cartridge's source, VLA with template macros and `include`s, expanded by the
language's own expander into the rows a load takes, as an act of its own
that no load calls. It reads no file, so the command line and the page run
the same function to the same bytes: at the command line it is the example
`examples/expand.rs`, which writes each `<name>.vla` beside its
`<name>.source.vla` and loads it after,

```text
cargo run --release --example expand                 # every cartridges/<name>/<name>.source.vla
cargo run --release --example expand -- --check      # the same, compared and written nowhere
```

and in the page it is the module's twelfth export, `alonzo_expand`, which
the Build in the player's drawer calls and the page's loop oracle holds to the
command line's bytes; its sixteenth, `alonzo_expand_given`, is the same pass
with a door's values, by which the frame floors' page builds the size
ladder's rungs. A test holds every cartridge of the repository to its
source's expansion, byte for byte. The pass knows no macro by name: the repository's
library, `cartridges/common.vla`, is a file a cartridge includes, copies or
outgrows like any other. Since `KIT.1` it holds the kit's first verbs, each a
template macro writing one formula row, `first-frame`, `pressed`, `count`,
`hold` and `dice`, and since `KIT.2` the picture, `picture`, a string a row of
cells and a character a cell through a legend, PICO-8's hex digits or a list
of a cartridge's own, a dot writing no cell; and since `CART.4` the verbs
`every` and `since`, `looks`, the grid's twin of the Palette, `camera`, a
still Camera, and `put`, the Write sheet's row; a test holds every macro the
kit added to the rows it names, at its edges.

Kairos, `cartridges/kairos/`, the stacking game (`CART.4`), is held to a game
written by hand, `src/kairos.rs`, compiled for the tests alone as `src/sand.rs`
is: a bot that watches the game by hand plays four games, every frame's board,
State and voices equal, then the rigged window, the stop where the row was
seen, and the cabinet stood up by one word of its source, every frame the
sideways board's transpose. Its replay, the owner's two games of 3,469
frames, holds its board, State, voices and Tally to the game by hand at
every frame, under the buttons the replay's Input rows press (`CART.4`'s
second slice).

Brickwork, `cartridges/brickwork/`, the falling-block game (`CART.3`), is held
to the game written by hand, `src/brickwork.rs`, compiled for the tests alone:
its wall a grid of cells and each brick turned in its box, where the cartridge
keeps a course as a number and reads its turns from the pictures of its Bricks
sheet. A test holds the Turns sheet's masks to the hand's turns; another plays
a session of two games by a bot that lays its bricks by a key, by the soft
fall and the lay's delay, or carried by a held arrow, kicks a turn at the
wall, pauses, and tops the wall out, every frame's wall, Laid wall, serials,
lit rules, panel, State and voices held to the hand, and the Tally at its end.
A third types into the Pace while the wall waits, while it is built and after
it tops out, counts and settings past their bounds and texts among them, the
hand reading each value as the cartridge does, every frame held and every
brick entering one the counts held; a fourth holds that a key held as the
wall loads begins no game. Since its second slice, the page's version 7, the
session's bot slides bricks to their columns and to the wall by the commands
on Ctrl+← and Ctrl+→, sends bricks to the bottom unlaid by Ctrl+↓'s and cuts
them to the Clipboard by Ctrl+X's, into an empty Clipboard and from a full
one, every frame's Clipboard held with the rest; a fifth test
cuts a brick whose Clipboard's brick has no room at the top, the cut refused
and the wall standing; and the hand's own tests hold a slide's stop at a brick
and at the wall, a brick sent to the bottom unlaid, and a cut once a brick
with its swap back. Its replay, the owner's game of 41,129 frames to level
81, holds the State and the Tally to the hand at every frame, and the whole,
the wall, its counts, the panel, the Clipboard and the voices, at every frame
that moves the wall, a lay, a clear, a start or a top-out, at the first and
at every 64th (`CART.3`'s third slice).

Cycles, `cartridges/cycles/`, is one person against the house (`CART.17`),
the first cartridge with an opponent. It is held to the game and the house's
Mind written by hand, `src/cycles.rs`, compiled for the tests alone, which
share no predicate with the cartridge: where its cells count the room through
a door by a wave, a stamp less its steps spread a cell a layer through nine
sheets, the hand searches by a queue and counts the cells within the wave's
reach at that frame. Three sessions hold every frame to it, every cell of the
State, the sheet with the rules lit at each cell, the Mind's three rows with
every count and working, the choice and the Tally: a player who reads room
and fumbles as a person does, the way back pressed, a second turn kept behind
the first, P pressed and pressed again; a round the house loses, which the
hand alone finds first; and walls typed into the Layout that leave both
cursors one cell to enter, nobody's round. The hand's own tests hold the
turns kept, a wave's reach frame by frame, the same game played whether the
room is searched at every frame or where it is read, and the house as an
opponent, sixty rounds against each of two stand-ins.

Fragments, `cartridges/fragments/`, is a generative piece patched from a rack
of modules (`CART.5`), `cartridges/modular.vla`, each a tab of knobs and a
block of the Patch sheet. It is held to the rack written by hand,
`src/fragments.rs`, compiled for the tests alone, which keeps the Patch
sheet's column as the cartridge does and computes every row of it from the
frame before's in the order a signal runs through the modules. Two
performances hold every frame to it, every row of the Patch sheet to the bit,
the Audio sheet's four voices and the Roll: two minutes with a person at the
knobs, a cable typed into a level and into a decay, a number past its bound,
a word in a number's knob and a word that is no wave among them; and a minute
under another seed. The hand's own tests hold the clock, the chords' turn,
every voltage's range over ten minutes, and every voice sounding. Since its
second slice the hand keeps the knobs' cells, reads a cable's formula itself,
and computes a module when a cable first asks for its jack, so the replay law
holds Fragments' replay to it frame by frame, as the page's twin,
`fragments.hand.js`, holds it in the loop oracle's replay case. Since its third
slice the cartridge is written to version 12, whose two devices, the Nodes
and Cables sheets (`Device::Nodes` and `Device::Cables` in
`src/cartridge.rs`, held to `A1:H129` and `A1:C257`), are the Web Audio
graph its modules of sound patch; the hand computes those modules' blocks too,
the filters, the mixer, the echo and the space, the filters' modes held as
the voices' waves are. Since its fourth slice the hand computes the form too,
the Scenes tab's sections turning at the downbeat after their bars and four
macros gliding to their marks; its own test holds a turn, the glide, a glide
retyped while it runs, and a word for a section's bars. Since its fifth slice
the cartridge is written to version 14, whose two devices, the MidiIn and
MidiOut sheets (`Device::MidiIn`, an input, and `Device::MidiOut`, an effect,
each held to `A1:D257`, the MidiIn sheet's `D2:D257` the host's cells), are a
MIDI port's lanes; the hand computes the Keyboard's and the Instruments'
blocks too and the lanes they write, and its own test,
`a_keyboard_moves_the_piece_and_the_instruments_play_it`, types a keyboard's
keys, wheel and bend into the MidiIn sheet's values, as the host writes them,
and holds every frame: the transposition, the gate and the trigger, a note
tied where a gate is held and struck again where one opens, and a controller
sent only where its level holds a number.

Afterlife, `cartridges/afterlife/`, is a tool and no game (`CART.16`): a
reel's Prolog facts in eight tabs, a tab a relation, a column an argument and
a row a line of the file. Since its second slice the cartridge says the
reel's lines itself, thirteen rows of its Format sheet, each a line written
out with a hole for each column, and the engine reads and writes the file by
them: `src/lines.rs`, the reader of templates, which knows no file's format,
behind `Cartridge::opened`, a file read into a cartridge's text, and
`Cartridge::file_text`, a grid's sheets written as the file, the page's Open
and Save (the specification's section 3.11). The first slice's reader and
writer, written by hand, `src/afterlife.rs`, compiled for the tests alone,
are its reference: the templates read the golden, `walter.prolog`, into the
hand's rows and refuse every line the hand refuses. Tests hold the golden
written back byte for byte by the cartridge's tabs, by a save of it and by
the golden opened under the cartridge, which is the cartridge the pass wrote;
a person's edits, each its line of the file, a row no line says refused by
its cell; and a card of another format, a file of settings, opened, edited
and written back, its line ends kept and a column of the sheet's own left
standing beside the file's. `examples/afterlife.rs` is the same two acts at
a command line: a reel made a cartridge, and a save written back as a reel.

Seiyaku, `cartridges/seiyaku/`, the number-placement puzzle (`CART.14`), is
held to a board written by hand, `src/seiyaku.rs`, compiled for the tests
alone, which also holds two solvers written apart, backtracking over bits and
exact cover, the grader of three techniques and the generator of its book. A
test counts every puzzle of the book by both solvers, one solution each,
holds each to its grade and writes the book again from its seed; another
holds the solvers to each other; another holds every instance to a symmetry
of its puzzle, its one solution and its grade kept; and a session holds the
Board, the givens, the marks, the Lab and the Constraints sheet to the hand at
every frame. Since `CART.14.1`'s second slice the hand keeps the ladder too,
the grader's three techniques an inference a frame: a second session holds
its strikes, its assignments and its words at every frame through `I`, `P`,
`U` and `M`, and a test deals every puzzle of the book by name and propagates
it in cells, the three techniques satisfying the first three grades and none
of the fourth. Since its third slice the hand keeps the light, what the Board
lights while the ladder is asked: both sessions hold every variable's light
and the rules its record's `lit` row names at every frame. The book is
written into the source by an example of its own,
which includes the same file by its path:

```text
cargo run --release --example seiyaku              # the book written into the source's block
cargo run --release --example seiyaku -- --check   # the same, compared and written nowhere
```

Naught: *Vel et Aut*, `cartridges/naught/`, the bench of logic gates
(`CART.9`), is held to a netlist written by hand, `src/naught.rs`, compiled for
the tests alone, which builds the bench's two circuits, a ripple-carry adder
and an array multiplier, lays them by fill or shuffles them among the same
cells until every gate is its own shape, writes the block of the source that
states them, and counts the census the language plans of each. A test holds
the committed bench to the block and its every formula to the generator's
text; another holds the six gates to their truth tables; another the bench's
settle, which opens it on its values, an act two frames; another drives the
circuits laid both ways, every gate held to the hand at every frame and
every output to integer + and ×, exhaustively at four bits; another holds
`describe`'s census to the hand's count, shape by shape; another the
stimulus the floors drive the switches with, over the bench as the floors
build it, its settle left out; and another the teacher's rate,
every gate reading the last frame, a gate delay a frame, its deepest ripple
counted. The block is written into the source by an example of its own,
which includes the same file by its path, as the floors' runner does:

```text
cargo run --release --example naught              # the bench written into the source's block
cargo run --release --example naught -- --check   # the same, compared and written nowhere
```

The hand also keeps the game, `Game`: a person's gates read by their
formulas and evaluated, the Lesson and the fifteen levels, I NON to XV
MACHINA, their tests, stars and errors, the flip-flops a tick and a run
step, and XV's machine running the lines of its ROM. A test solves every
level at its least known and passes it by T, and the hand's own test holds
that the test of each level past 15 bits, or with gates enough to err,
catches every gate of its least-known room stuck at 0 or at 1, or another
gate in its place; a session of the stand-in's and the replay, the owner's
session and the stand-in after it, 4,807 frames, hold each frame to the hand
where it could move and one frame in 64 whole (`CART.9`'s third to fifth
slices).

Its tests hold the two projections of a window to one another: the plane of
a window is the view record of the same window, byte for value, the record
read with the language's own reader, every frame of the repository's test
card, a cartridge holding every kind of value a Screen cell can under a
Camera that pans a column a frame, and Life at its corners (`ENGINE.2`).
And one plays every committed replay, the input card's, Kairos's, Sand's, the
sound card's, Superposition's, Seiyaku's, Naught's and Brickwork's, as `docs/SPEC.md` section 7.6 plays one, the derived writes the
Write sheet leaves before each frame's rows, to the golden beside it, byte
for byte, so the host's player and the engine alone end in the same sheet
(`ENGINE.3`, made general over every folder holding a replay by `ENGINE.4`).
Like the host's player, it plays a replay only on the cartridge its header
names: the header's SHA-256 is held to the cartridge's text with LF line
ends, by a SHA-256 the tests hold to FIPS 180-2's vectors (since
2026-10-12).
Sand's, the owner's painting session of 2,085 frames, also holds its Screen to
the sand written by hand at every frame, under the brush the replay's Input
rows make (`CART.2`'s second slice).

The host that drives it is the repository's `web/host.js`, whose frame path
over this module, the plane viewed and blitted, is held to the same floors
as over its double; the language keeps the Screen's plane at each frame's
end, so a view is a copy. The host sounds the Audio sheet too (`ENGINE.4`):
this module holds the sheet's layout and checks it at
load and at a write, and the host reads the four voices after each step and
schedules the Web Audio graph's own oscillators and gains from them; the
module computes no sound. What comes next is `docs/ROADMAP.md`'s; File
(`ENGINE.5`) closed at 0.4.0, Save and Open, and the accelerators
(`ENGINE.6`) at 0.2.0, each landed in the language or ruled out, the twin's
values kept as an array among them (Frazaro's `KERNEL.20`). Since `vla-lang` 0.9.3 a view has a third projection,
`values`, the record without its formulas, which the language answers and
the engine passes through; the host draws a grid's every frame after the
first from it (`ENGINE.8`'s second slice). Since 0.9.4 it has a fourth,
`changes`: the values' rows of the cells of a window the last frame changed,
or `whole` where the language cannot say which (Frazaro's `KERNEL.42`),
passed through the same way. Since 0.10.0 the language reads a fill's
cells as slices of numbers, computes a cell alone by its formula compiled
once and reads a sheet read in the frame being computed as an array, every
answer the same to the bit (Frazaro's `KERNEL.43`, `KERNEL.44` and
`KERNEL.31`), so Life, the gun, Sand and Kairos step faster here; a
format's number code prints its text in the grid record (`KERNEL.47`),
which the engine passes through as it is; and a cartridge's source may
write a formula as an expression, `formula-expand`, which the pass expands
as any other macro (`VLA.4`). Since 0.11.0 the language holds a grid as
written, a formula cell in about 14 to 19 bytes where it took about 400
(Frazaro's `KERNEL.49`); computes the library's second slice, the criteria,
the lookups, the texts, the dates and the aggregates (`KERNEL.8`), with
`ISFORMULA` and `FORMULATEXT` (`KERNEL.53`); and prints a format's looks,
its font, alignment and borders, in the grid record (`KERNEL.50`), which the
engine passes through and the page draws. Since 0.12.0 a cartridge's source
may loop and name at expand time, `each`, `assoc-expand`, `define`, `last`
and their kin (`VLA.5`, `VLA.6` and `VLA.15`). Since 0.13.0 the language
prints a sheet's conditional formats, a `lit` row naming the rules a cell
answers, a format of groups alone, a font's family, underline and strike,
and a merged range (`KERNEL.58`), which the engine passes through and the
page draws; computes `ADDRESS`, the information functions, `ROUND`, `IFS`
and `BITAND` and its kin (`KERNEL.60`, `KERNEL.68` and `KERNEL.71`); writes
a save in the shape a load reads one form at a time (`KERNEL.72`); and a
macro takes named pieces with defaults and `self` (`VLA.9` and `VLA.10`).
Since 0.14.0 it computes `LET`, `LAMBDA` and the helpers `MAP` to
`MAKEARRAY` (`KERNEL.29`); reads a held column row by row (`KERNEL.73`);
names an entry's parts in a loop (`VLA.16`); and reads a raw string,
`#"…"#` (`VLA.18`), in which the page writes a save's drafts.

## The rules that bind every line

- The engine consumes `vla-lang` and never Frazaro's core: a game's
  dependency tree holds the language crate and the engine crate and nothing
  of Frazaro's. A game written in English is translated by Frazaro at build
  time and ships as VLA.
- The engine has a clock, and the language has none. What can be a golden
  is the language's; what can only be measured is the engine's.
- The engine's imports are the host's functions, named by hand as
  `extern "C"` and held to an allowlist read off the artifact on every
  push, its exports to the specification's sixteen names; the crate depends
  on the language crate and nothing else, which a check reads off the
  manifests and the lock. It makes no outbound network call, ever.
- Nothing the browser rents is rebuilt until a measurement says the rent is
  the bottleneck: the rasterizer, the shaping engine and the fonts stay the
  browser's.

## A first step

The crate is the engine as a Rust library, beside the module the browser
loads. Name it and the language it answers in, each pinned exactly:

```toml
[dependencies]
alonzo = "=0.5.0"
vla-lang = "=0.15.0"
```

A cartridge is rows in the one notation. The engine loads it, steps it and
answers a view of any of its sheets; this is the crate's own example, run as
a test:

```rust
use alonzo::cartridge::Cartridge;
use vla_lang::machine::Viewed;

let text = "(cartridge \"hello\"\n  (spec 3)\n  (title \"Hello\")\n  (rate 30)\n  (screen grid 4 2)\n  (seed 1))\n(sheet \"Screen\" visible)\n(formula \"Screen\" \"A1:D2\" \"=Clock!$B$1*COLUMN()\")\n";
let mut cart = Cartridge::load(text, "hello.vla", text.len()).expect("the cartridge loads");
assert!(cart.step(0).done, "the first frame, computed whole");
let Ok(Viewed::Text(record)) = cart.view("values", "Screen", Some("A1:D1")) else {
    panic!("a window of a sheet is a record");
};
assert!(record.contains("(value \"Screen\" \"D1\" 4)"), "{record}");
```

The package carries the License and the NOTICE. Its own tests build and run
from it: those that read the repository's cartridges stand down by name
without them, and run from a clone.

## What the first release shows

`alonzo` 0.1.0, over `vla-lang` 0.9.3 (`REPO.4`; the repository's
`docs/RELEASES.md`). Conway's Life on a 320 by 200 sheet, every cell the same
formula of its eight neighbors, drawn through the canvas, steps in 2.9 ms
natively and 4.2 ms in the browser, 342 and 235 frames a second, where the
bar this release was to clear was thirty. Counted as the floors count, the
frame's 62,964 formula cells over its time, that is 21.5 and 14.8 million
cells a second, against a line of two million (`CART.1`, the floors' tenth
baseline). The cartridge ships in the repository as the engine's demo,
beside the falling-sand toy Sand (`CART.2`) and the stacking game Kairos
(`CART.4`), and the page that plays them is deployed at each release to
https://spreadsheet-company.github.io/Alonzo/.

The benchmark runs from a clone:

```text
cargo run --release --example frames            # Life's soup, Gosper's glider gun, Sand's opening and the size ladder, 31 frames each
cargo run --release --example frames -- --check # 4 frames each, the frames, the allocations and the memory held
```

Each frame is one step, timed alone, and held to a Life written by hand, or
for Sand to a sand written by hand (`src/sand.rs`, which the engine's tests
hold Sand to as well), before any number is printed; the steady frames' median gives the cells
evaluated a second and the frames a second. A frame under 2 ms, the glider
gun's, is timed again in runs of consecutive frames, as the browser's page
times one, since a frame of microseconds timed alone measured the clock
beside it as much as the step: ten runs of 64, back to back, over frames 32
to 671, where the gun holds the same cells on a board of any size. Before a fixture's first frame and after its
steady frames, and never between two frames, where it slowed the frame after
it, the same hand-written Life runs a fixed workload, and a run whose clock
moved more than 10%, as Windows' power throttling moves it in a background
process, is named and prints no baseline. The check mode counts the allocations of a
frame and the heap's bytes, exact numbers the repository's checks hold to ceilings. On the
day the benchmark was first measured, Life stepped at about 218,000 cells a
second natively and 229,000 in the browser, about a ninth of the line, and
the engine's own profile of that step named where the rest went
(`docs/REARVIEW.md`, `CART.1`). The first of it, the evaluator's hot path, was
made cheaper bit for bit in the language (Frazaro's `KERNEL.25`): a step
makes 4.0 allocations a cell where it made 71, and Life steps at about
623,000 cells a second natively and 461,000 in the browser, about a third
and nearly a quarter of the line. The rest came with the language's 0.9.0
(Frazaro's `KERNEL.20`, `KERNEL.26` and `KERNEL.27`): a frame computes only
the cells a change reaches, a formula filled over many cells is computed at
all of them at once, and a frame makes 80 allocations. Life now steps in
2.8 ms natively and 4.3 ms in the browser, about 357 and 235 frames a
second, eleven and nearly eight times its rate of thirty; counted as the
floors count, the frame's 62,964 formula cells over its time, that is 22.5
million and 14.8 million cells a second, past the line, though a frame no
longer computes every cell (the owner's run of 2026-10-11). Sand's opening,
the worst stretch of the toy, three eighths of the board falling at once
through a chain two hundred rows deep, steps in about 12 ms natively and
17 ms in the browser, about 60 frames a second against its rate of thirty
(`CART.2`'s first slice, the owner's run of 2026-10-11, the floors' fourth
baseline). Since the third slice the opening rains water with the sand,
half the soup's grains, through a rule of three sheets where it was two:
about 12.5 ms natively and 18.7 ms in the browser, over half again the
formula cells (the build's run of 2026-10-12 over `vla-lang` 0.9.1; the
floors' fifth baseline is the owner's). Since the playtest pass, the same
day, the toy steps at a rate of sixty, its grains moving a cell a frame, and
reads its brush from the Gate's rows alone, so a press, a release or a key
changes only the rows under the brush where it computed every cell. Its
opening then rains from the board's top third, rows 2 to 67, so that its
first seconds keep sixty frames a second: about 5.7 ms a frame natively and
8.4 ms in the browser, where the whole board falling at once took 15.8 and
22.5 (the build's run; the floors' seventh baseline is the owner's). Over
`vla-lang` 0.9.2, which reads a held column once across a row and finds a
plan's edges once a shape (Frazaro's `KERNEL.33`, the pass's asks), the
opening steps in about 3.7 ms natively and Sand loads in about 160 ms where
it took 500 (the build's run of 2026-10-12, alternated against 0.9.1).

The floors time a game's worst stretch; a person plays the rest of it. A
third example, `examples/play.rs`, plays Sand as the host plays it, the
Input sheet's rows written before every step, through a session of eight
phases: the opening's rain, the board settled, a stroke of sand, the key 3
and a stroke of water, a lake left to shimmer, a stroke erased, and the
frames after each. Every frame's plane is held to `src/sand.rs` before a
phase's median, 95th percentile and longest step are printed, numbers for a
playtest and no floor:

```text
cargo run --release --example play                 # cartridges/sand/sand.vla, 1,100 frames
```

Its first session (`CART.2`'s playtest pass, 2026-10-12) found what the
opening never reaches: every press, release and material key computed all
of Sand's 189,017 formula cells, 17 to 26 ms natively, where a stroke's
frames take 1 to 2 ms. Over `vla-lang` 0.9.2 the session's 1,100 frames step
in about 1.1 s, where they took 1.6 over 0.9.1.

Since `CART.12` (2026-10-18) the same example plays Superposition, the large
board, when the cartridge named is that one: the floors' scripted player,
`src/superposition.rs`'s `Player`, a player who knows the lattice, through
four worlds at rate 0, two at the cartridge's 15%, one at 9%, the
percolation threshold's, where one observation opens most of the lattice,
and one at 15% again. Each act's Input rows are written as the host writes
them and the act is stepped to its settle's end; its time and frames are
printed by move, every act's Tally held to the lattice by hand and the
whole lattice at each world's end:

```text
cargo run --release --example play -- cartridges/superposition/superposition.vla
```

Its first session, over `vla-lang` 0.10.1: 470 acts over 2,486 frames, a
median act of 0.32 ms at 15% and a p95 of 0.39, and the deal at 9% opening
98,070 sites in 713 frames, 82 ms. The frame floors' runner times the same
player's 200 acts as a row of its own, `superposition-act`, beside the idle
frame, `superposition`, and the deepest cascade, `superposition-cascade`.

The same runner climbs a size ladder (`ENGINE.9`): Life's soup and the
glider gun built again on boards of four and sixteen times the window's
area, 640 by 400 and 1280 by 800 cells. Each source states its board once,
as two parameters, `board-width` and `board-height`, handed on by a macro
named `board-size`, and the pass builds it with larger values given as a
door's (`pass::expand_given`, the language's `parameter` since the pin to
`vla-lang` 0.15.0), so the same rule covers the larger board. The window stays the manifest's 320 by
200, placed by a still Camera at the board's top-left, and every frame is
held to the hand-written Life over the whole board. Each rung's row carries
the four numbers the ladder reads: the formula cells, the load, the frame,
and the memory, the heap's high-water mark over a load and four frames,
counted by the runner's own allocator. The browser's page measures the same
rungs, built by the module's own pass, with the module's memory beside them.
The top rung's grid holds 1,019,973 cells, under the language's cap of
1,048,576 cells a grid.

What the owner's run read (2026-10-14, the floors' ninth baseline): Life's
steady frame grows in proportion to the board, 2.8, 14.1 and 57.7 ms
natively and 4.0, 18.0 and 70.1 ms in the browser, so a board of a million
formula cells steps at about 17 frames a second natively and 14 in the
browser. The memory grows in proportion too, about 460 bytes a formula cell
natively and 377 in the module, 469.5 MB and 384.9 MB at the top rung. The
gun's frame, which the ladder predicted would cost the same on every board,
since its work does not grow with the board, costs 27% more natively and 15%
more in the browser at sixteen times the area, 0.026 against 0.033 ms
natively and 0.038 against 0.043 in the browser: a small cost of the
sheet's size in every frame.

Over `vla-lang` 0.9.3, the first release's language, the floors' tenth
baseline (the run of the session that prepared the release, on the same
machine and the same instrument) read Life's frame at 2.9, 14.2 and 58.3 ms
natively and 4.2, 18.2 and 70.0 in the browser. The heap holds about two
bytes a formula cell more, the room the language's frame end now keeps for
every cell a frame may change (Frazaro's `KERNEL.36`). The gun's idle frame
at sixteen times the area costs 1.08 times the window's natively, inside
the floors' margin, and 1.18 times in the browser.

Since `CART.9` (2026-10-20) the runner measures the regularity premium, what a
grid pays when its formulas share no shape. Naught's bench is built at a
4,096-bit adder and a 64 by 64 multiplier, 44,544 gates and 8,321 switches,
every switch a hash of the frame, twice from the committed source with the
generator's block: laid by fill, `naught-f`, 32 shapes, and shuffled among
the same cells until every gate is its own shape, `naught-s`, 44,548. Each
row times the load, the first frame, the steady frame, the idle frame once
the switches are written as values, and a multiplier's switch flipped, its
cone; every gate is held to the netlist by hand at every frame, the census to
the generator's count, and the runner prints each shuffled number over the
filled one's, never gated. The page's `?frames=1` builds the same two
fixtures through the hand's twin in JavaScript, byte for byte, so the two
halves are held to one digest a fixture. The build's run (2026-10-20, the
floors' baseline being the owner's): the shuffled bench costs 14.6 times the
filled one's load natively and 11.8 in the browser, 5.8 and 5.1 times its
memory, 4.9 and 3.7 times its steady frame of 4.9 and 6.5 ms, 3.6 and 4.2
times its idle frame and 4.7 and 3.7 times a switch's cone.

Over `vla-lang` 0.12.0, the 0.3.0 release's language, the floors' eighteenth
baseline (the run of the session that prepared the release, on the same
machine and the same instrument) read Life's frame at 2.2, 8.8 and 36.5 ms
natively and 2.8, 10.6 and 44.5 in the browser, the gun's idle frame at
0.0194 ms natively and 0.0266 in the browser, and Superposition's at a
microsecond natively and 1.4 in the browser, its act a p95 of 0.42 ms
natively. Since 0.11.0's grid as written the heap holds about 40 bytes a
grid cell: Life's soup 2.5 MB natively where 0.10.0's held 30.0, the top
rung 21.0 MB where it held 480.8, and Superposition's lattice of 798,731
formula cells 10.8 MB.

Over `vla-lang` 0.14.0, the 0.4.0 release's language, the floors' twentieth
baseline (the run of the session that moved the pin, 2026-11-17, on the same
machine and the same instrument) read Life's frame at 2.0, 8.6 and 34.4 ms
natively and 2.8, 9.9 and 43.2 in the browser, the gun's idle frame at
0.0215 ms natively and 0.0266 in the browser, and Superposition's at a
microsecond natively and 1.4 in the browser, its act a p95 of 0.32 ms
natively. The heap holds what 0.12.0's held, Superposition's lattice 10.5
MB; and Naught's shuffled bench steps in 15.0 ms natively where 0.12.0's
took 19.3, its heap 92.7 MB where 128.7, the regularity premium's steady
frame 3.1 times where 3.9.

Over `vla-lang` 0.15.0, the 0.5.0 release's language, the floors'
twenty-first baseline (the run of the session that moved the pin,
2026-11-24, on the same machine and the same instrument, alternated with
0.14.0's own build so that the day's spread is told from the language's)
read Life's frame at 2.2, 8.6 and 35.0 ms natively and 2.6, 10.5 and 42.3
in the browser, the gun's idle frame at 0.0199 ms natively and 0.0336 in
the browser, and Superposition's at a microsecond natively and 1.5 in the
browser, its act a p95 of 0.38 ms natively where 0.14.0's own build read
0.40 the same hour. The heap holds 11 bytes more a load than 0.14.0's, 19
for Sand and Naught's benches, a constant whatever the grid's size.

## Where it comes from

The repository is `Spreadsheet-Company/Alonzo`, beside Frazaro, whose
`core/` is the crate the language is cut out of. `docs/CHARTER.md` there holds
the thesis, the rules, the lineage and the social hypothesis stated so that
it can fail; `docs/ROADMAP.md` the open items; `docs/REARVIEW.md` the record.

## License

Apache-2.0. The cartridges in the repository are under 0BSD, so that one
may be copied to start your own; a game written on Alonzo is its author's.
The repository's `REUSE.toml` maps every file to its license.
