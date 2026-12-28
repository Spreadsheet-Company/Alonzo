//! The cartridge (ENGINE.1's second slice, 2026-10-09): what the engine adds
//! to the language's machine, and nothing else (`docs/SPEC.md` section 4.6): the
//! manifest, the device sheets' layouts and their checks, the engine's own
//! sheets, the Clock's frame at every step, and `describe`. The grid, its
//! rows, its twins, its step, its views and their refusals are the
//! language's, `vla_lang::machine`, called here in Rust.
//!
//! **The load**, in section 4.2's order: a file holding a `defmacro` or an
//! `include` refused as a cartridge's source, which the pass expands and
//! the load never does (`SPEC.3`, `crate::pass`); the manifest read with the
//! language's reader, a later `(spec ...)` refused before anything else in
//! it; the rows after it read into a draft of the grid (`read_rows`); the
//! device checks over the draft; the engine's own sheets made in it before
//! the graph reads them, the Clock and the File always and the Input sheet
//! when the cartridge holds none, so that the host's eighteen rows always
//! land, a write making no sheet; then the machine over the draft, which
//! refuses a cycle, a function it does not compute and a construct it does
//! not read. Nothing is computed: the frame is 0, or a save's frame.
//!
//! **The write**: the engine's checks over every row first, then the
//! machine's write, all or none; checking first is the only order that keeps
//! a write atomic, since the machine holds no undo an engine could call
//! after it. A write while a frame is in progress goes straight to the
//! machine, which refuses it whatever it holds. Since `ENGINE.3` the checks
//! hold the Clock's values too: a person's write of the frame is refused,
//! the step's own write being the frame's only one, and the rate and the
//! seed are held to their ranges.
//!
//! **The step**: the Clock's frame written first when a frame begins, then
//! the machine's step. Since `CART.12`, a cartridge written to version 6
//! that says `(settle K)` settles each act at rate 0 (`docs/SPEC.md` section
//! 5): the engine keeps the settle's state and the host loops on the step's
//! answer, `settling` until a frame changed no formula cell's value with no
//! write before it (the language's fixed point, `Machine::changed`, Frazaro's
//! `KERNEL.48`), at most K settle steps an act. The Clock counts acts and
//! stands while one settles, and the act's press and command are released
//! before the first settle step, so that a step after a `settling` answer is
//! a settle step whoever calls it, the native players and the page's host
//! alike.
//!
//! **The refusals** are the engine's own catalog, `data/messages.vla`, the
//! `cart` family, read by the language's mechanism; every other id is the
//! language's.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use vla_lang::calc::{self, graph::is_formula, library, Env};
use vla_lang::form::Form;
use vla_lang::machine::{read_rows_each, Draft, Drafted, LineRefusal, Machine, Step, Viewed};
use vla_lang::messages::{self, Catalogue, Refusal};
use vla_lang::printer::write_datum;
use vla_lang::reader::{each_form, read_forms};
use vla_lang::sheet::{number_text, parse_a1_range, A1Range, Content, MAX_ROW};

use crate::lines;

/// The engine's half of the catalog, embedded at build time: no file is
/// read when the module runs.
const CATALOG_TEXT: &str = include_str!("../data/messages.vla");

fn catalog() -> &'static Catalogue {
    static CATALOG: OnceLock<Catalogue> = OnceLock::new();
    CATALOG.get_or_init(|| Catalogue::parse(CATALOG_TEXT))
}

/// A refusal from the engine's catalog, or from the language's for an id
/// the engine does not hold.
pub fn raise(id: &str, slots: &[(&str, &str)]) -> Refusal {
    catalog()
        .raise(id, slots)
        .unwrap_or_else(|| messages::raise(id, slots))
}

fn refused(line: u32, id: &str, slots: &[(&str, &str)]) -> LineRefusal {
    LineRefusal {
        line,
        refusal: raise(id, slots),
    }
}

// ---- the manifest (section 7.2) -------------------------------------------

/// The versions of `docs/SPEC.md` this engine reads. Version 3 adds no row and no
/// directive, so a cartridge written to it loads as a version 2 cartridge. Version 4
/// adds a row to two layouts, the Input sheet's nineteenth and the Camera's third,
/// which a cartridge written to it alone has, so that a cartridge written to 1 to 3
/// loads and describes as it did (`ENGINE.18`, decision 1). Version 5 adds a device,
/// the Commands sheet, and the Input sheet's twentieth row, a cartridge's written to
/// it alone, so that a cartridge written to 1 to 4 loads and describes as it did
/// (`ENGINE.25`, decision 6). Version 6 adds two directives, `(settle K)`, a
/// cartridge's written to it alone at rate 0 alone, and `(bound "<sheet>" ...)`, a
/// cartridge's written to it alone (`CART.12`'s hand test), and, amended in place while
/// unreleased, the keyboard's sheets, `(game ...)`, `(work ...)` and `(read ...)`
/// (`SPEC.5`), and no sheet or row, so
/// that a cartridge written to 1 to 5 loads and describes as it did (`CART.12`,
/// decision 66). Version 7 adds no directive, sheet or row: a command's key in the
/// Commands sheet's column D may hold modifiers, the host's to read (`CART.3`'s
/// second slice, decision 14), so a cartridge written to 1 to 6 loads and describes
/// as it did. Version 8 adds a column to a layout, the Commands sheet's fifth,
/// `repeats`, whether a held key's repeat runs its command, the host's to read, which
/// a cartridge written to it alone has (`ENGINE.39`'s first slice), so that a
/// cartridge written to 1 to 7 loads and describes as it did. Version 9 adds a
/// device, the Format sheet, a file's lines said as templates (`CART.16`'s second
/// slice; `crate::lines`), a cartridge's written to it alone, so that a cartridge
/// written to 1 to 8 loads and describes as it did, a sheet it names Format its own.
/// Version 10 adds a directive, `(autosave watched)`, a cartridge's word that a run of
/// it a person only watches is work, which a page's Autosave keeps (`ENGINE.53`), a
/// cartridge's written to it alone at a rate above 0 alone, and no sheet or row, so
/// that a cartridge written to 1 to 9 loads and describes as it did. Version 11 adds
/// two rows to a layout, the Camera's fourth and fifth, the row and the column of a
/// cell the game asks a page to keep in view (`ENGINE.55`), the host's to read, which
/// a cartridge written to it alone has, so that a cartridge written to 1 to 10 loads
/// and describes as it did. Version 12 adds two devices, the Nodes and Cables sheets,
/// the Web Audio graph's own nodes as rows and the cables between them and the
/// voices, the host's to build the graph from at every frame (`CART.5`'s third slice,
/// the patch as a sheet), a cartridge's written to it alone, so that a cartridge
/// written to 1 to 11 loads and describes as it did, a sheet it names Nodes or Cables
/// its own. Version 13 adds a row to a layout, the Clock's fourth, `beat`, a cell the
/// cartridge writes and the host reads: the frame a change of the program waits for,
/// a rebuilt source applied to a running game landing at the frame after it (`IDE.1`'s
/// first slice), which a cartridge written to it alone has, so that a cartridge
/// written to 1 to 12 loads and describes as it did. Version 14 adds two devices, the
/// MidiIn and MidiOut sheets, a MIDI port's lanes as rows: what a keyboard and its
/// controllers say, the host's to write before a step, and what the cartridge plays
/// out, the host's to send after it (`CART.5`'s fifth slice, the MIDI port), a
/// cartridge's written to it alone, so that a cartridge written to 1 to 13 loads and
/// describes as it did, a sheet it names MidiIn or MidiOut its own.
pub const SPECS: [u32; 14] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
/// The most settle steps an act takes, version 6's `(settle K)` (`CART.12`, decision
/// 57): fifty times the deepest cascade the scoping measured, 1,315 frames.
pub const MAX_SETTLE: u32 = 65_536;
/// The highest rate, in frames a second; 0 is a step on every edit.
pub const MAX_RATE: u32 = 120;
/// The highest seed, so that a Park and Miller cell never sticks at 0.
pub const MAX_SEED: u32 = 2_147_483_646;
/// The longest cartridge file, in bytes (section 10): a 32-bit memory's comfort,
/// held at the load since `ENGINE.5`, so that a save a host writes under it loads.
pub const MAX_CARTRIDGE_BYTES: usize = 16 * 1024 * 1024;
/// The largest window each mode draws (section 10): plane, then grid.
pub const PLANE_MAX: (u32, u32) = (320, 200);
pub const GRID_MAX: (u32, u32) = (80, 50);
/// The charter's line, two million formula cells a second, which describe's
/// budget row prints beside the cartridge's own.
pub const LINE: u64 = 2_000_000;

const REQUIRED: [&str; 5] = ["spec", "title", "rate", "screen", "seed"];
const OPTIONAL: [&str; 9] = [
    "author", "license", "notes", "settle", "bound", "game", "work", "read", "autosave",
];

/// The Screen's mode: a byte a cell through the Palette, or the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Plane,
    Grid,
}

impl Mode {
    pub fn word(self) -> &'static str {
        match self {
            Mode::Plane => "plane",
            Mode::Grid => "grid",
        }
    }
}

/// The dice: the manifest's number, or a number the host chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Number(u32),
    Host,
}

/// The manifest as read.
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub name: String,
    pub spec: u32,
    pub title: String,
    pub rate: u32,
    pub mode: Mode,
    pub width: u32,
    pub height: u32,
    pub seed: Seed,
    /// Version 6's `(settle K)`: the most settle steps an act takes, or none
    /// for a cartridge that steps once an act (`CART.12`; section 5).
    pub settle: Option<u32>,
    /// Version 6's `(bound "<sheet>" ...)`: the sheets a viewport draws to their
    /// extent and no further, a board's last row and column the grid's own
    /// (`CART.12`'s hand test; section 7.2); empty when the manifest names none.
    pub bound: Vec<String>,
    /// The line the bound stands on, for the refusal of a sheet the rows hold
    /// not, which only the rows can answer.
    bound_line: u32,
    /// Version 6's keyboard sheets (`SPEC.5`; section 7.2): the sheets whose
    /// keys are the game's, `(game ...)`; the sheets a person types into,
    /// `(work ...)`; and the sheets no person writes, `(read ...)`. Each empty
    /// when the manifest names none. The page judges a key and a person's row
    /// by them; the engine reads, refuses and prints them.
    pub game: Vec<String>,
    pub work: Vec<String>,
    pub read: Vec<String>,
    /// Each sheet the three name, with its directive's line and text, for the
    /// refusal of a sheet the rows hold not.
    keyed: Vec<(String, u32, String)>,
    /// Version 10's `(autosave watched)` (`ENGINE.53`; section 7.9): whether a
    /// run of the cartridge a person only watches, its frames stepped at its
    /// rate, is work a page's Autosave keeps, as a run a person acted in is.
    /// The page reads it; the engine reads, refuses and prints it.
    pub autosave_watched: bool,
    /// Every directive as the manifest spells it, in its order.
    pub directives: Vec<String>,
}

/// A `draft` form, a box of the editor a save carries (ENGINE.40), its head
/// compared without case as a row's head is.
fn is_draft(form: &Form) -> bool {
    matches!(form, Form::List(l) if matches!(l.items.first(), Some(Form::Sym(head)) if head.eq_ignore_ascii_case("draft")))
}

/// A whole number as a row writes it: digits alone.
fn whole(f: &Form) -> Option<u64> {
    match f {
        Form::Sym(s) if !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_digit()) => {
            s.parse().ok()
        }
        _ => None,
    }
}

/// A cartridge's name: lowercase letters, digits and hyphens, as a distro's.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn quoted(text: &str) -> String {
    write_datum(&Form::string(text))
}

impl Manifest {
    /// The manifest form read, or the refusal naming what is wrong, on the
    /// line of the directive it stands on.
    pub fn read(form: &Form) -> Result<Manifest, LineRefusal> {
        let invalid =
            |line: u32, what: &str| refused(line, "cart-manifest-invalid", &[("what", what)]);
        let list = match form {
            Form::List(l) if matches!(l.items.first(), Some(Form::Sym(h)) if h == "cartridge") => l,
            _ => {
                let line = form.as_list().map(|l| l.line).unwrap_or(0);
                return Err(invalid(
                    line,
                    "is not the file's first form, which is (cartridge \"name\" ...)",
                ));
            }
        };
        let line = list.line;
        let name = match list.items.get(1) {
            Some(Form::Str(n)) if name_ok(n) => n.clone(),
            Some(Form::Str(n)) => {
                return Err(invalid(line, &format!("names the cartridge {}", quoted(n))))
            }
            _ => return Err(invalid(line, "gives the cartridge no name")),
        };
        let directives = &list.items[2..];
        // A later page first: its directives are unknown here, and the spec
        // is the answer that names why.
        for item in directives {
            if let Form::List(d) = item {
                if let [Form::Sym(head), arg] = d.items.as_slice() {
                    if head == "spec" {
                        if let Some(n) = whole(arg) {
                            if !SPECS.iter().any(|s| u64::from(*s) == n) {
                                return Err(refused(
                                    d.line.max(line),
                                    "cart-spec-unsupported",
                                    &[("spec", &n.to_string())],
                                ));
                            }
                        }
                    }
                }
            }
        }
        let mut seen: Vec<String> = Vec::new();
        let mut written: Vec<String> = Vec::new();
        let (mut spec, mut title, mut rate) = (0u32, String::new(), 0u32);
        let (mut mode, mut width, mut height) = (Mode::Plane, 0u32, 0u32);
        let mut seed = Seed::Host;
        let mut settle: Option<(u32, u32, String)> = None;
        let mut bound: Option<(Vec<String>, u32, String)> = None;
        // version 10's autosave (ENGINE.53), its line and its text
        let mut autosave: Option<(u32, String)> = None;
        // SPEC.5's three, each its sheets, its line and its text
        let mut keyed: [Option<(Vec<String>, u32, String)>; 3] = [None, None, None];
        for item in directives {
            let text = write_datum(item);
            let (head, args, at) = match item {
                Form::List(d) => match d.items.first() {
                    Some(Form::Sym(h)) => (h.as_str(), &d.items[1..], d.line.max(line)),
                    _ => {
                        return Err(invalid(
                            line,
                            &format!("holds {text}, which is no directive"),
                        ))
                    }
                },
                _ => {
                    return Err(invalid(
                        line,
                        &format!("holds {text}, which is no directive"),
                    ))
                }
            };
            if !REQUIRED.contains(&head) && !OPTIONAL.contains(&head) {
                return Err(invalid(
                    at,
                    &format!("holds {text}, a directive this version does not know"),
                ));
            }
            if seen.iter().any(|s| s == head) {
                return Err(invalid(at, &format!("gives ({head} ...) twice")));
            }
            seen.push(head.to_string());
            let wrong = |shape: &str| invalid(at, &format!("gives {text}, where {shape}"));
            match head {
                "spec" => match args {
                    [n] if whole(n).is_some() => spec = whole(n).unwrap_or(0) as u32,
                    _ => return Err(wrong("(spec ...) holds the page's version, a whole number")),
                },
                "title" => match args {
                    [Form::Str(t)] => title = t.clone(),
                    _ => return Err(wrong("(title ...) holds one text")),
                },
                "rate" => match args {
                    [n] if whole(n).is_some_and(|n| n <= u64::from(MAX_RATE)) => {
                        rate = whole(n).unwrap_or(0) as u32
                    }
                    _ => return Err(wrong("(rate ...) is a whole number from 0 to 120")),
                },
                "screen" => {
                    let read = match args {
                        [Form::Sym(m), w, h] => match (m.as_str(), whole(w), whole(h)) {
                            ("plane", Some(w), Some(h)) => Some((Mode::Plane, w, h, PLANE_MAX)),
                            ("grid", Some(w), Some(h)) => Some((Mode::Grid, w, h, GRID_MAX)),
                            _ => None,
                        },
                        _ => None,
                    };
                    match read {
                        Some((m, w, h, (mw, mh)))
                            if (1..=u64::from(mw)).contains(&w) && (1..=u64::from(mh)).contains(&h) =>
                        {
                            (mode, width, height) = (m, w as u32, h as u32)
                        }
                        _ => {
                            return Err(wrong(
                                "(screen ...) is plane at most 320 by 200 or grid at most 80 by 50, the width then the height",
                            ))
                        }
                    }
                }
                "seed" => match args {
                    [Form::Sym(h)] if h == "host" => seed = Seed::Host,
                    [n] if whole(n).is_some_and(|n| (1..=u64::from(MAX_SEED)).contains(&n)) => {
                        seed = Seed::Number(whole(n).unwrap_or(1) as u32)
                    }
                    _ => {
                        return Err(wrong(
                            "(seed ...) is a whole number from 1 to 2147483646, or host",
                        ))
                    }
                },
                "settle" => match args {
                    [n] if whole(n).is_some_and(|n| (1..=u64::from(MAX_SETTLE)).contains(&n)) => {
                        settle = Some((whole(n).unwrap_or(1) as u32, at, text.clone()))
                    }
                    _ => {
                        return Err(wrong(
                            "(settle ...) is the most steps an act settles in, a whole number from 1 to 65536",
                        ))
                    }
                },
                "bound" => {
                    let mut names: Vec<String> = Vec::new();
                    for n in args {
                        match n {
                            Form::Str(sheet) if !names.iter().any(|b| b.eq_ignore_ascii_case(sheet)) => {
                                names.push(sheet.clone())
                            }
                            Form::Str(_) => return Err(wrong("(bound ...) names each sheet once")),
                            _ => return Err(wrong("(bound ...) names one sheet or more, each a text")),
                        }
                    }
                    if names.is_empty() {
                        return Err(wrong("(bound ...) names one sheet or more, each a text"));
                    }
                    bound = Some((names, at, text.clone()));
                }
                "game" | "work" | "read" => {
                    let mut names: Vec<String> = Vec::new();
                    for n in args {
                        match n {
                            Form::Str(sheet) if !names.iter().any(|b| b.eq_ignore_ascii_case(sheet)) => {
                                names.push(sheet.clone())
                            }
                            Form::Str(_) => return Err(wrong(&format!("({head} ...) names each sheet once"))),
                            _ => {
                                return Err(wrong(&format!(
                                    "({head} ...) names one sheet or more, each a text"
                                )))
                            }
                        }
                    }
                    if names.is_empty() {
                        return Err(wrong(&format!(
                            "({head} ...) names one sheet or more, each a text"
                        )));
                    }
                    let k = ["game", "work", "read"].iter().position(|h| *h == head).unwrap_or(0);
                    keyed[k] = Some((names, at, text.clone()));
                }
                "autosave" => match args {
                    [Form::Sym(w)] if w == "watched" => autosave = Some((at, text.clone())),
                    _ => {
                        return Err(wrong(
                            "(autosave ...) is watched, a run of the cartridge a person only watches kept as work",
                        ))
                    }
                },
                _ => match args {
                    [Form::Str(_)] => {}
                    _ => return Err(wrong(&format!("({head} ...) holds one text"))),
                },
            }
            written.push(text);
        }
        for r in REQUIRED {
            if !seen.iter().any(|s| s == r) {
                return Err(invalid(line, &format!("has no ({r} ...)")));
            }
        }
        // Version 6's settle (CART.12): a (spec 6) cartridge's alone, and at
        // rate 0 alone, where an act steps the grid and no tick does.
        if let Some((_, at, text)) = &settle {
            if spec < 6 {
                return Err(invalid(
                    *at,
                    &format!("gives {text}, a directive of version 6's, where the cartridge says (spec {spec})"),
                ));
            }
            if rate > 0 {
                return Err(invalid(
                    *at,
                    &format!("gives {text} with (rate {rate}): a cartridge settles at (rate 0) alone, where an act steps the grid and no tick does"),
                ));
            }
        }
        // Version 6's bound (CART.12's hand test): a (spec 6) cartridge's alone,
        // at any rate; its sheets are the rows' to answer, at the load.
        if let Some((_, at, text)) = &bound {
            if spec < 6 {
                return Err(invalid(
                    *at,
                    &format!("gives {text}, a directive of version 6's, where the cartridge says (spec {spec})"),
                ));
            }
        }
        let (bound, bound_line) = match bound {
            Some((names, at, _)) => (names, at),
            None => (Vec::new(), 0),
        };
        // Version 10's autosave (ENGINE.53): a (spec 10) cartridge's alone, and at
        // a rate above 0 alone, where frames step with no person's act; at rate 0
        // every frame is an act's, so a run is never only watched.
        if let Some((at, text)) = &autosave {
            if spec < 10 {
                return Err(invalid(
                    *at,
                    &format!("gives {text}, a directive of version 10's, where the cartridge says (spec {spec})"),
                ));
            }
            if rate == 0 {
                return Err(invalid(
                    *at,
                    &format!("gives {text} with (rate 0): at rate 0 a frame steps at a person's act alone, so no run of the cartridge is only watched"),
                ));
            }
        }
        // SPEC.5's three (version 6, amended in place while it was unreleased): a
        // (spec 6) cartridge's alone; game and work name a grid's sheets, a plane's
        // keys being its canvas's; and a work sheet, which a person types into,
        // neither the game's keys' nor one no person writes.
        if spec < 6 {
            if let Some((_, at, text)) = keyed.iter().flatten().next() {
                return Err(invalid(
                    *at,
                    &format!("gives {text}, a directive of version 6's, where the cartridge says (spec {spec})"),
                ));
            }
        }
        if mode == Mode::Plane {
            if let Some((_, at, text)) = keyed[..2].iter().flatten().next() {
                return Err(invalid(
                    *at,
                    &format!("gives {text} in plane mode: a plane cartridge's keys are its canvas's, and (game ...) and (work ...) name a grid's sheets"),
                ));
            }
        }
        if let Some((work, at, text)) = &keyed[1] {
            for (others, _, other) in [&keyed[0], &keyed[2]].into_iter().flatten() {
                if let Some(both) = work
                    .iter()
                    .find(|w| others.iter().any(|o| o.eq_ignore_ascii_case(w)))
                {
                    return Err(invalid(
                        *at,
                        &format!(
                            "names {} in {text} and in {other}: a work sheet's keys are a person's, typed into its cells",
                            quoted(both)
                        ),
                    ));
                }
            }
        }
        let mut keyed_sheets: Vec<(String, u32, String)> = Vec::new();
        let mut lists: [Vec<String>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for (k, d) in keyed.into_iter().enumerate() {
            if let Some((names, at, text)) = d {
                for n in &names {
                    keyed_sheets.push((n.clone(), at, text.clone()));
                }
                lists[k] = names;
            }
        }
        let [game, work, read] = lists;
        Ok(Manifest {
            name,
            spec,
            title,
            rate,
            mode,
            width,
            height,
            seed,
            settle: settle.map(|(k, _, _)| k),
            bound,
            bound_line,
            game,
            work,
            read,
            keyed: keyed_sheets,
            autosave_watched: autosave.is_some(),
            directives: written,
        })
    }

    /// The Screen's window from `A1`, the declared width and height.
    pub fn window(&self) -> String {
        A1Range {
            top: 1,
            left: 1,
            bottom: self.height,
            right: self.width,
        }
        .text()
    }
}

// ---- the device sheets (section 3) ----------------------------------------

/// A rectangle of cells, rows and columns from 1: top, left, bottom, right.
type Rect = (u32, u32, u32, u32);

/// A device sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Screen,
    Palette,
    Input,
    Keys,
    Clock,
    Audio,
    File,
    Camera,
    Write,
    Commands,
    Format,
    Nodes,
    Cables,
    MidiIn,
    MidiOut,
}

/// The devices, in the order describe lists them.
pub const DEVICES: [Device; 15] = [
    Device::Screen,
    Device::Palette,
    Device::Input,
    Device::Keys,
    Device::Clock,
    Device::Audio,
    Device::File,
    Device::Camera,
    Device::Write,
    Device::Commands,
    Device::Format,
    Device::Nodes,
    Device::Cables,
    Device::MidiIn,
    Device::MidiOut,
];

/// The most nodes a Nodes sheet holds, its rows 2 to 129, and the most cables a
/// Cables sheet holds, its rows 2 to 257 (`CART.5`'s third slice; `docs/SPEC.md`
/// section 3.13).
pub const MAX_NODES: u32 = 128;
pub const MAX_CABLES: u32 = 256;
/// The most lanes a MidiIn or a MidiOut sheet holds, its rows 2 to 257 (`CART.5`'s
/// fifth slice; `docs/SPEC.md` section 3.14).
pub const MAX_LANES: u32 = 256;
/// The MidiIn and MidiOut sheets, version 14's: their headers, then a lane a row,
/// its `kind`, its `channel`, its `number` and its `value`.
const LANES_LAYOUT: [Rect; 1] = [(1, 1, MAX_LANES + 1, 4)];
/// The MidiIn sheet's column D below its header, each lane's value, the host's to
/// write: what the port last said of the lane.
const LANES_HEARD: [Rect; 1] = [(2, 4, MAX_LANES + 1, 4)];
/// The Nodes sheet, version 12's: its headers, then a node a row, its name, its
/// kind and six parameters, `frequency`, `q`, `boost`, `time`, `level` and `pan`.
const NODES_LAYOUT: [Rect; 1] = [(1, 1, MAX_NODES + 1, 8)];
/// The Cables sheet, version 12's: its headers, then a cable a row, `from`, `to` and
/// `level`.
const CABLES_LAYOUT: [Rect; 1] = [(1, 1, MAX_CABLES + 1, 3)];

/// The most commands a Commands sheet holds, its rows 2 to 101 (`ENGINE.25`;
/// `docs/SPEC.md` section 3.10).
pub const MAX_COMMANDS: u32 = 100;
const COMMANDS_LAYOUT: [Rect; 1] = [(1, 1, MAX_COMMANDS + 1, 4)];
/// The Commands sheet since version 8, its fifth column `repeats` (`ENGINE.39`).
const COMMANDS_LAYOUT_EIGHT: [Rect; 1] = [(1, 1, MAX_COMMANDS + 1, 5)];
/// The Format sheet, version 9's (`CART.16`'s second slice; section 3.11): its
/// head's four rows and its headers', then a kind of line a row, a hundred at most,
/// each a label or a sheet in column A and a value or a template in column B.
const FORMAT_LAYOUT: [Rect; 1] = [(1, 1, lines::LAST_ROW, 2)];

impl Device {
    pub fn name(self) -> &'static str {
        match self {
            Device::Screen => "Screen",
            Device::Palette => "Palette",
            Device::Input => "Input",
            Device::Keys => "Keys",
            Device::Clock => "Clock",
            Device::Audio => "Audio",
            Device::File => "File",
            Device::Camera => "Camera",
            Device::Write => "Write",
            Device::Commands => "Commands",
            Device::Format => "Format",
            Device::Nodes => "Nodes",
            Device::Cables => "Cables",
            Device::MidiIn => "MidiIn",
            Device::MidiOut => "MidiOut",
        }
    }

    /// The version of the page that made it a device: the Commands sheet version
    /// 5's (`ENGINE.25`), the Format sheet version 9's (`CART.16`), the Nodes and
    /// Cables sheets version 12's and the MidiIn and MidiOut sheets version 14's
    /// (`CART.5`), every other the first's.
    pub fn since(self) -> u32 {
        match self {
            Device::Commands => 5,
            Device::Format => 9,
            Device::Nodes | Device::Cables => 12,
            Device::MidiIn | Device::MidiOut => 14,
            _ => 1,
        }
    }

    /// An input the host writes before a step, or an effect it reads after.
    pub fn direction(self) -> &'static str {
        match self {
            Device::Input | Device::Clock | Device::MidiIn => "input",
            _ => "effect",
        }
    }

    /// The device a sheet's name is, compared without case as the model
    /// compares sheet names.
    pub fn of(name: &str) -> Option<Device> {
        DEVICES
            .iter()
            .copied()
            .find(|d| d.name().eq_ignore_ascii_case(name))
    }

    /// The device a sheet's name is in a cartridge written to `spec`: a sheet
    /// named for a device a later version made is the cartridge's own, so that a
    /// cartridge written to 1 to 4 may hold a sheet named Commands (`ENGINE.25`).
    pub fn of_spec(name: &str, spec: u32) -> Option<Device> {
        Device::of(name).filter(|d| d.since() <= spec)
    }

    /// Where its cells may be, row bands from the top, by the version of the
    /// page the cartridge is written to: from version 4 the Input sheet's
    /// nineteenth row, the sheet shown, and the Camera's third, the sheet the
    /// game shows (`ENGINE.18`); from version 5 the Input sheet's twentieth,
    /// the command that runs, and the Commands sheet (`ENGINE.25`); from
    /// version 8 the Commands sheet's fifth column, `repeats` (`ENGINE.39`); from
    /// version 11 the Camera's fourth and fifth rows, the cell kept in view
    /// (`ENGINE.55`); from version 12 the Nodes and Cables sheets (`CART.5`); from
    /// version 13 the Clock's fourth row, the beat (`IDE.1`); from version 14 the
    /// MidiIn and MidiOut sheets (`CART.5`); the Screen's window is the manifest's.
    fn layout(self, spec: u32) -> &'static [Rect] {
        match self {
            Device::Screen => &[],
            Device::Palette => &[(1, 1, 16, 3)],
            Device::Input if spec >= 5 => &[(1, 1, 10, 5), (11, 1, 20, 2)],
            Device::Input if spec >= 4 => &[(1, 1, 10, 5), (11, 1, 19, 2)],
            Device::Input => &[(1, 1, 10, 5), (11, 1, 18, 2)],
            Device::Keys => &[(1, 1, 10, 5)],
            Device::Clock if spec >= 13 => &[(1, 1, 4, 2)],
            Device::Clock => &[(1, 1, 3, 2)],
            Device::Audio => &[(1, 1, 5, 4)],
            Device::File => &[(1, 1, 3, 2)],
            Device::Camera if spec >= 11 => &[(1, 1, 5, 2)],
            Device::Camera if spec >= 4 => &[(1, 1, 3, 2)],
            Device::Camera => &[(1, 1, 2, 2)],
            Device::Write => &[(1, 1, MAX_ROW, 3)],
            Device::Commands if spec >= 8 => &COMMANDS_LAYOUT_EIGHT,
            Device::Commands => &COMMANDS_LAYOUT,
            Device::Format => &FORMAT_LAYOUT,
            Device::Nodes => &NODES_LAYOUT,
            Device::Cables => &CABLES_LAYOUT,
            Device::MidiIn | Device::MidiOut => &LANES_LAYOUT,
        }
    }

    /// The cells the host writes, which hold values and never formulas: the
    /// MidiIn sheet's are its lanes' values, column D, where its three columns
    /// before, a lane's kind, channel and number, are the cartridge's own.
    fn host_cells(self, spec: u32) -> &'static [Rect] {
        match self {
            Device::Input if spec >= 5 => &[(1, 2, 10, 5), (11, 2, 20, 2)],
            Device::Input if spec >= 4 => &[(1, 2, 10, 5), (11, 2, 19, 2)],
            Device::Input => &[(1, 2, 10, 5), (11, 2, 18, 2)],
            Device::Clock => &[(1, 2, 3, 2)],
            Device::File => &[(1, 2, 2, 2)],
            Device::MidiIn => &LANES_HEARD,
            _ => &[],
        }
    }

    /// The cells no derived write lands in: the Input sheet, the Clock's first
    /// three rows, the File's first two and the MidiIn sheet's values (section
    /// 3.9). Version 13's fourth row of the Clock, the beat, is the cartridge's
    /// own, and takes one.
    fn derived_blocked(self, spec: u32) -> &'static [Rect] {
        match self {
            Device::Input if spec >= 5 => &[(1, 1, 20, 5)],
            Device::Input if spec >= 4 => &[(1, 1, 19, 5)],
            Device::Input => &[(1, 1, 18, 5)],
            Device::Clock => &[(1, 1, 3, 2)],
            Device::File => &[(1, 1, 2, 2)],
            Device::MidiIn => &LANES_HEARD,
            _ => &[],
        }
    }
}

fn spell(r: Rect) -> String {
    A1Range {
        top: r.0,
        left: r.1,
        bottom: r.2,
        right: r.3,
    }
    .text()
}

fn spell_all(sheet: &str, rects: &[Rect]) -> String {
    rects
        .iter()
        .map(|r| format!("{sheet}!{}", spell(*r)))
        .collect::<Vec<_>>()
        .join(" and ")
}

fn intersects(a: Rect, b: Rect) -> bool {
    a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3
}

/// Whether a rectangle lies inside a layout of row bands, sorted from the top.
fn within(r: Rect, bands: &[Rect]) -> bool {
    let mut row = r.0;
    loop {
        let Some(b) = bands.iter().find(|b| b.0 <= row && row <= b.2) else {
            return false;
        };
        if r.1 < b.1 || r.3 > b.3 {
            return false;
        }
        if r.2 <= b.2 {
            return true;
        }
        row = b.2 + 1;
    }
}

/// The cell's address, `B2`.
fn address(row: u32, col: u32) -> String {
    spell((row, col, row, col))
}

/// What a cell holds, as a refusal names it.
fn held(cell: Option<Drafted<'_>>) -> String {
    match cell.map(|c| c.content()) {
        None => "nothing".to_string(),
        Some(Content::Number(n)) => number_text(n).unwrap_or_else(|| n.to_string()),
        Some(Content::Text(t)) => quoted(&t),
        Some(Content::Bool(b)) => b.to_string(),
        Some(Content::Error(e)) => e,
        Some(_) => "a formula".to_string(),
    }
}

/// A color as the Palette spells one: `#` and six hexadecimal digits.
fn is_color(t: &str) -> bool {
    t.len() == 7 && t.starts_with('#') && t[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// The functions whose value is the wall clock's or the dice's.
const VOLATILE: [&str; 4] = ["NOW", "TODAY", "RAND", "RANDBETWEEN"];

/// The device checks of section 4.2 over the rows' grid, before the engine's
/// own sheets are made: the Screen, every device sheet's layout and its host
/// cells, the Palette in plane mode, the Commands sheet's names from version
/// 5, and the volatile functions anywhere.
fn check_devices(draft: &Draft, m: &Manifest, camera: bool) -> Result<(), LineRefusal> {
    let line = |si: usize, row: u32, col: u32| draft.line(si, row, col).unwrap_or(0);
    for si in 0..draft.sheets() {
        let name = draft.sheet_name(si).unwrap_or_default();
        let Some(device) = Device::of_spec(name, m.spec) else {
            continue;
        };
        for ((row, col), cell) in draft.cells(si) {
            let target = format!("{}!{}", name, address(row, col));
            if device == Device::Screen {
                if !camera && (row > m.height || col > m.width) {
                    return Err(refused(
                        line(si, row, col),
                        "cart-screen-outside",
                        &[("target", &target), ("window", &m.window())],
                    ));
                }
                continue;
            }
            let at = (row, col, row, col);
            if !within(at, device.layout(m.spec)) {
                return Err(refused(
                    line(si, row, col),
                    "cart-device-cell-outside",
                    &[
                        ("target", &target),
                        ("sheet", name),
                        ("layout", &spell_all(name, device.layout(m.spec))),
                    ],
                ));
            }
            if cell.is_formula() && device.host_cells(m.spec).iter().any(|h| intersects(*h, at)) {
                return Err(refused(
                    line(si, row, col),
                    "cart-device-cell-formula",
                    &[
                        ("target", &target),
                        ("cells", &spell_all(name, device.host_cells(m.spec))),
                    ],
                ));
            }
        }
    }
    if m.mode == Mode::Plane {
        check_palette(draft)?;
    }
    if Device::Commands.since() <= m.spec {
        check_commands(draft)?;
    }
    check_format(draft, m)?;
    // each formula once, a fill's at its first cell, by sheet and place
    for ((si, row, col), text, at) in draft.formulas() {
        if let Some(f) = calc::calls(text)
            .into_iter()
            .find(|f| VOLATILE.contains(&f.as_str()))
        {
            let name = draft.sheet_name(si).unwrap_or_default();
            return Err(refused(
                at,
                "cart-formula-volatile",
                &[
                    ("cell", &format!("{}!{}", name, address(row, col))),
                    ("function", &f),
                ],
            ));
        }
    }
    Ok(())
}

/// The Palette of a plane cartridge: sixteen rows, the index in order in
/// column A and a color, or a formula, in column B (section 3.2).
fn check_palette(draft: &Draft) -> Result<(), LineRefusal> {
    let Some(si) = draft.find_sheet("Palette") else {
        return Err(refused(
            0,
            "cart-palette-invalid",
            &[(
                "what",
                "The cartridge draws in plane mode and holds no Palette sheet",
            )],
        ));
    };
    let line = |row: u32, col: u32| draft.line(si, row, col).unwrap_or(0);
    for row in 1..=16u32 {
        let index = row - 1;
        let a = draft.content(si, row, 1);
        if !matches!(a.map(|c| c.content()), Some(Content::Number(n)) if n == f64::from(index)) {
            let what = format!(
                "The Palette's A{row} holds {}, where the index {index} belongs",
                held(a)
            );
            return Err(refused(
                line(row, 1),
                "cart-palette-invalid",
                &[("what", &what)],
            ));
        }
        let b = draft.content(si, row, 2);
        let fine = match b.map(|c| c.content()) {
            Some(Content::Text(t)) => is_color(&t),
            Some(c) => is_formula(&c),
            None => false,
        };
        if !fine {
            let what = format!(
                "The Palette's B{row} holds {}, which is no color #RRGGBB",
                held(b)
            );
            return Err(refused(
                line(row, 2),
                "cart-palette-invalid",
                &[("what", &what)],
            ));
        }
    }
    Ok(())
}

/// The Commands sheet's names (version 5, `ENGINE.25`; section 3.10): every
/// value of column A from row 2 a command's name, lowercase letters, digits and
/// hyphens as a cartridge's is, and no name written twice, so that a page lists
/// each by one name and the Input sheet's twentieth row holds one command. An
/// empty text is no command; a formula's name is the host's to judge after each
/// step, since no value is computed at a load; row 1 holds the headers.
fn check_commands(draft: &Draft) -> Result<(), LineRefusal> {
    let Some(si) = draft.find_sheet("Commands") else {
        return Ok(());
    };
    let line = |row: u32| draft.line(si, row, 1).unwrap_or(0);
    let mut seen: Vec<(String, u32)> = Vec::new();
    // The cells in row-major order, so that the name written twice is the lower.
    for ((row, _), cell) in draft
        .cells(si)
        .filter(|&((row, col), _)| col == 1 && row >= 2)
    {
        let what = match &cell.content() {
            Content::Text(t) if t.is_empty() => continue,
            Content::Text(t) if name_ok(t) => match seen.iter().find(|(n, _)| n == t) {
                Some((_, first)) => {
                    format!("The Commands sheet's A{row} names {t}, as its A{first} does")
                }
                None => {
                    seen.push((t.clone(), row));
                    continue;
                }
            },
            c if is_formula(c) => continue,
            _ => format!(
                "The Commands sheet's A{row} holds {}, which is no command's name",
                held(Some(cell))
            ),
        };
        return Err(refused(
            line(row),
            "cart-command-invalid",
            &[("what", &what)],
        ));
    }
    Ok(())
}

/// What a cell of a draft holds, as the reader of a file's lines takes it.
fn held_of(cell: Drafted<'_>) -> lines::Held {
    match cell.content() {
        Content::Text(t) => lines::Held::Text(t),
        Content::Number(n) => lines::Held::Number(number_text(n).unwrap_or_else(|| n.to_string())),
        Content::Bool(b) => lines::Held::Truth(b),
        Content::Error(e) => lines::Held::Error(e),
        _ => lines::Held::Formula,
    }
}

/// What is wrong with the sheet a line of the Format sheet names, or nothing: a
/// file's lines stand on a sheet of the cartridge's own, which is no device.
fn line_sheet_flaw(template: &lines::Template, spec: u32, own: bool) -> Option<String> {
    let (row, sheet) = (template.row, &template.sheet);
    if Device::of_spec(sheet, spec).is_some() {
        Some(format!(
            "The Format sheet's A{row} names {}, a device sheet, and a file's lines stand on a sheet of the cartridge's own",
            quoted(sheet)
        ))
    } else if !own {
        Some(format!(
            "The Format sheet's A{row} names {}, a sheet the cartridge does not hold",
            quoted(sheet)
        ))
    } else {
        None
    }
}

/// The Format sheet (version 9, `CART.16`'s second slice; section 3.11) as a
/// cartridge's rows write it: its head and its lines read by `crate::lines`,
/// every cell a value, and each line's sheet one the rows hold that is no
/// device. `None` for a cartridge written to 1 to 8, whose sheet of that name
/// is its own, and for one that holds none.
fn check_format(draft: &Draft, m: &Manifest) -> Result<Option<lines::Format>, LineRefusal> {
    if Device::Format.since() > m.spec {
        return Ok(None);
    }
    let Some(si) = draft.find_sheet("Format") else {
        return Ok(None);
    };
    let line = |row: u32, col: u32| draft.line(si, row, col).unwrap_or(0);
    let format =
        lines::Format::of(|row, col| draft.content(si, row, col).map(held_of)).map_err(|f| {
            refused(
                line(f.row, f.column),
                "cart-format-invalid",
                &[("what", &f.what)],
            )
        })?;
    for template in &format.templates {
        let own = draft.find_sheet(&template.sheet).is_some();
        if let Some(what) = line_sheet_flaw(template, m.spec, own) {
            return Err(refused(
                line(template.row, 1),
                "cart-format-invalid",
                &[("what", &what)],
            ));
        }
    }
    Ok(Some(format))
}

/// A file's lines laid in the draft in the place of the cells its sheets held
/// (`CART.16`'s second slice): read by the Format sheet's templates, each line
/// a row from the first row the sheet says; a cell the file writes put over
/// what stood there, its format kept; a cell of a line's columns the file
/// leaves empty taken out; every other cell of the sheet left as the rows
/// wrote it, a column beside the file's being the sheet's own. The Format
/// sheet's line end is the file's from then on.
fn lay_file(
    draft: &mut Draft,
    format: Option<&lines::Format>,
    file: &str,
) -> Result<(), LineRefusal> {
    let Some(format) = format else {
        return Err(refused(
            0,
            "cart-format-invalid",
            &[(
                "what",
                "The cartridge says no file's lines, so no file is read into it",
            )],
        ));
    };
    let read = lines::read(format, file)
        .map_err(|u| refused(u.line as u32, "cart-file-unread", &[("what", &u.what)]))?;
    for (tab, rows) in format.tabs.iter().zip(&read.tabs) {
        let Some(si) = draft.find_sheet(&tab.name) else {
            continue;
        };
        let mut laid: BTreeMap<(u32, u32), Content> = BTreeMap::new();
        for (i, row) in rows.iter().enumerate() {
            for (col, cell) in row {
                let content = match cell {
                    lines::Laid::Text(t) if t.is_empty() => continue,
                    lines::Laid::Text(t) => Content::Text(t.clone()),
                    lines::Laid::Number(n) => Content::Number(*n),
                };
                laid.insert((format.first_row + i as u32, *col), content);
            }
        }
        let stood: Vec<(u32, u32)> = draft
            .cells(si)
            .map(|(at, _)| at)
            .filter(|(row, col)| *row >= format.first_row && tab.columns.contains(col))
            .collect();
        for (row, col) in stood {
            if !laid.contains_key(&(row, col)) {
                draft.take(si, row, col);
            }
        }
        for ((row, col), content) in laid {
            draft.put(si, row, col, content);
        }
    }
    if let Some(si) = draft.find_sheet("Format") {
        let end = if read.crlf { "CRLF" } else { "LF" };
        draft.put(si, lines::LINE_END_ROW, 2, Content::Text(end.to_string()));
    }
    Ok(())
}

/// A sheet's cells from its `values` record, by row and column from 1: each
/// `cell` row's value and each formula's `value` row, a range every cell of it.
/// `within` keeps the cells from a row on in the columns named, a line's, and
/// none keeps them all.
fn cells_of_record(
    record: &str,
    sheet: &str,
    within: Option<(u32, &[u32])>,
) -> Result<lines::Cells, String> {
    let forms = read_forms(record).map_err(|r| format!("{sheet}: {}", r.text))?;
    let mut out = lines::Cells::new();
    for form in &forms {
        let Form::List(list) = form else { continue };
        let [Form::Sym(head), Form::Str(name), Form::Str(address), value, ..] =
            list.items.as_slice()
        else {
            continue;
        };
        if !matches!(head.as_str(), "cell" | "value") || !name.eq_ignore_ascii_case(sheet) {
            continue;
        }
        let Some(range) = parse_a1_range(address) else {
            continue;
        };
        let held = match value {
            Form::Str(text) => lines::Held::Text(text.clone()),
            Form::Sym(word) if word == "true" || word == "false" => {
                lines::Held::Truth(word == "true")
            }
            Form::Sym(number) => lines::Held::Number(number.clone()),
            Form::List(error) => lines::Held::Error(match error.items.get(1) {
                Some(Form::Str(name)) => name.clone(),
                _ => "an error".to_string(),
            }),
        };
        let top = within.map_or(range.top, |(first, _)| range.top.max(first));
        for row in top..=range.bottom {
            for col in range.left..=range.right {
                if within.map_or(true, |(_, columns)| columns.contains(&col)) {
                    out.insert((row, col), held.clone());
                }
            }
        }
    }
    Ok(out)
}

/// A text's first form as written: to the parenthesis that closes it, a
/// literal's and a comment's passed over. A save opens on its cartridge's.
fn first_form_text(text: &str) -> &str {
    let (mut depth, mut in_text, mut escaped, mut comment) = (0u32, false, false, false);
    for (i, ch) in text.char_indices() {
        if comment {
            comment = ch != '\n';
        } else if in_text {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_text = false;
            }
        } else if ch == ';' {
            comment = true;
        } else if ch == '"' {
            in_text = true;
        } else if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return &text[..=i];
            }
        }
    }
    text
}

/// The Input sheet's labels, row by row (section 3.3).
pub const INPUT_LABELS: [&str; 18] = [
    "up",
    "down",
    "left",
    "right",
    "a",
    "b",
    "x",
    "y",
    "start",
    "select",
    "mouse-x",
    "mouse-y",
    "mouse-left",
    "mouse-right",
    "mouse-middle",
    "mouse-wheel",
    "key",
    "code",
];

/// The Input sheet's nineteenth label, from version 4: the sheet the host's
/// viewport shows, its name as the record spells it (`ENGINE.18`, decision 4).
pub const INPUT_SHEET_LABEL: &str = "sheet";

/// The Input sheet's twentieth label, from version 5: the cartridge's command
/// that runs at the step, its name as the Commands sheet spells it (`ENGINE.25`,
/// decision 3).
pub const INPUT_COMMAND_LABEL: &str = "command";

/// A count spelled with commas between its thousands, as the engine's words
/// spell a size.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// A cell's value when it is a whole number within a range.
fn whole_in(cell: Option<Drafted<'_>>, low: f64, high: f64) -> Option<f64> {
    match cell.map(|c| c.content()) {
        Some(Content::Number(n)) if n.fract() == 0.0 && n >= low && n <= high => Some(n),
        _ => None,
    }
}

/// A person's value into the Clock's column B, judged cell by cell, the frame
/// first (`ENGINE.3`, section 3.5). The frame is the engine's alone, written as
/// the first act of every step, so a value written there would be undone
/// unseen; the step writes it through the machine and never through this
/// check. The rate is 0 or a whole number of frames a second from 1 to 120,
/// which the host reads after each step and steps at, the teacher of section
/// 9; the seed is a whole number from 1 to 2147483646, so that a Park and
/// Miller cell seeded from it never sticks at 0. A formula or a derived row
/// there is refused before this, as a cell the host writes. A cartridge that
/// settles (version 6, `CART.12`) keeps the rate at 0, where an act steps the
/// grid and no tick does. `value` is `None` for an `empty` row (since
/// `ENGINE.30`'s pin to `vla-lang` 0.15.0, Frazaro's `KERNEL.46`), a cell given
/// back to no value, which none of the three may be, an empty rate or seed
/// being no number in its range.
fn check_clock(
    line: u32,
    sheet: &str,
    range: &A1Range,
    value: Option<&Form>,
    settles: bool,
) -> Result<(), LineRefusal> {
    if range.left > 2 || range.right < 2 {
        return Ok(());
    }
    let said = value.map_or_else(|| "an empty cell".to_string(), write_datum);
    for row in range.top.max(1)..=range.bottom.min(3) {
        let what = match (row, value.and_then(whole)) {
            (1, _) => "is the Clock's frame, which the engine writes as the first act of every step, so a write there would be undone unseen: the frame is the only clock".to_string(),
            (2, Some(n)) if n > 0 && settles => format!(
                "holds the Clock's rate, and the cartridge settles, (settle ...), at rate 0 alone, where an act steps the grid and no tick does, so {said} is not one"
            ),
            (2, Some(n)) if n <= u64::from(MAX_RATE) => continue,
            (2, _) => format!(
                "holds the Clock's rate, 0 or a whole number of frames a second from 1 to {MAX_RATE}, and {said} is not one"
            ),
            (_, Some(n)) if (1..=u64::from(MAX_SEED)).contains(&n) => continue,
            _ => format!(
                "holds the Clock's seed, a whole number from 1 to {MAX_SEED}, so that a Park and Miller cell never sticks at 0, and {said} is not one"
            ),
        };
        let target = format!("{sheet}!{}", address(row, 2));
        return Err(refused(
            line,
            "cart-write-clock",
            &[("target", &target), ("what", &what)],
        ));
    }
    Ok(())
}

/// The engine's own sheets made in the draft (section 4.2): the Clock's
/// three cells, the File's two, and the Input sheet when the cartridge holds
/// none, or since `ENGINE.51` names it and writes no cell there, as a
/// `(sheet "Input" hidden)` row does to hide its tab, as the Clock and the
/// File are filled where a row names them; each cell the draft's own put, its
/// style kept where the rows wrote the cell and counted where it is new. An
/// Input sheet whose rows wrote a cell, a save's among them, is left as they
/// wrote it. Answers a save's frame, the whole number above 0 its rows wrote in
/// `Clock!B1`, or 0; and the rate the grid runs at, the manifest's, or since `ENGINE.5` a save's: the rate
/// its rows wrote in `Clock!B2` where the Clock takes it, as a person's write does (0 alone for a cartridge
/// that settles), so that a rate the person changed survives a save, as a seed the host chose does.
fn make_own_sheets(draft: &mut Draft, m: &Manifest, name: &str, size: usize) -> (u64, u32) {
    let clock = draft.ensure_sheet("Clock");
    let saved = whole_in(draft.content(clock, 1, 2), 1.0, 9_007_199_254_740_991.0).unwrap_or(0.0);
    let kept_rate = whole_in(draft.content(clock, 2, 2), 0.0, f64::from(MAX_RATE))
        .filter(|r| m.settle.is_none() || *r == 0.0)
        .map(|r| r as u32);
    let rate = kept_rate.unwrap_or(m.rate);
    let kept_seed = whole_in(draft.content(clock, 3, 2), 1.0, f64::from(MAX_SEED));
    draft.put(clock, 1, 1, Content::Text("frame".to_string()));
    draft.put(clock, 1, 2, Content::Number(saved));
    draft.put(clock, 2, 1, Content::Text("rate".to_string()));
    draft.put(clock, 2, 2, Content::Number(f64::from(rate)));
    draft.put(clock, 3, 1, Content::Text("seed".to_string()));
    match (m.seed, kept_seed) {
        (Seed::Number(n), _) => draft.put(clock, 3, 2, Content::Number(f64::from(n))),
        // A save of a cartridge whose host chose the seed keeps the choice;
        // otherwise the seed waits for the host.
        (Seed::Host, Some(n)) => draft.put(clock, 3, 2, Content::Number(n)),
        (Seed::Host, None) => {
            draft.take(clock, 3, 2);
        }
    }
    // Version 13's fourth row, the beat (`IDE.1`): its label the engine's, its
    // cell the cartridge's own, a formula or nothing, left as the rows wrote it.
    if m.spec >= 13 {
        draft.put(clock, 4, 1, Content::Text("beat".to_string()));
    }
    let file = draft.ensure_sheet("File");
    let shown = if name.is_empty() {
        "the cartridge"
    } else {
        name
    };
    draft.put(file, 1, 1, Content::Text("name".to_string()));
    draft.put(file, 1, 2, Content::Text(shown.to_string()));
    draft.put(file, 2, 1, Content::Text("size".to_string()));
    draft.put(file, 2, 2, Content::Number(size as f64));
    draft.put(file, 3, 1, Content::Text("save".to_string()));
    if draft
        .find_sheet("Input")
        .map_or(true, |si| draft.cells(si).next().is_none())
    {
        let input = draft.ensure_sheet("Input");
        // Version 4's nineteenth row, the sheet shown, and version 5's twentieth,
        // the command that runs, empty until the host's first write names one, as
        // the key's rows are.
        let sheet_row = (m.spec >= 4).then_some(INPUT_SHEET_LABEL);
        let command_row = (m.spec >= 5).then_some(INPUT_COMMAND_LABEL);
        let labels = INPUT_LABELS
            .iter()
            .copied()
            .chain(sheet_row)
            .chain(command_row);
        for (i, label) in labels.enumerate() {
            let row = i as u32 + 1;
            draft.put(input, row, 1, Content::Text(label.to_string()));
            let last = if row <= 10 { 5 } else { 2 };
            let fill = if row >= 17 {
                Content::Text(String::new())
            } else {
                Content::Number(0.0)
            };
            for col in 2..=last {
                draft.put(input, row, col, fill.clone());
            }
        }
    }
    (saved as u64, rate)
}

// ---- the cartridge ---------------------------------------------------------

/// Where a settling cartridge stands after its last done frame (version 6,
/// `(settle K)`; `CART.12`, decisions 57 to 60; section 5): the word a done
/// frame's answer gains, and whether the next step is a settle step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settle {
    /// The grid stands still, or the cartridge does not settle: the next
    /// step begins an act.
    Settled,
    /// The last frame changed a formula cell's value or had a write before
    /// it, and fewer than K settle steps have followed the act: the next step
    /// is a settle step, with no act.
    Settling,
    /// As settling, but K settle steps have followed the act: the grid stops
    /// settling and waits for the next act, which the host says.
    Unsettled,
}

impl Settle {
    /// The word a done frame's answer gains, none once the grid has settled.
    pub fn word(self) -> Option<&'static str> {
        match self {
            Settle::Settled => None,
            Settle::Settling => Some("settling"),
            Settle::Unsettled => Some("unsettled"),
        }
    }
}

/// A loaded cartridge: the language's machine, with the manifest and the
/// fact the engine checks the Screen's writes by; and, for a cartridge that
/// settles (version 6), the settle's state: the acts the Clock counts, where
/// the last done frame left the settle, the settle steps since the act, and
/// whether a write changed a cell since the last frame began and before the
/// frame in progress began, the condition of the language's fixed point
/// (`Machine::changed`, Frazaro's `KERNEL.48`).
pub struct Cartridge {
    machine: Machine,
    manifest: Manifest,
    camera: bool,
    /// The rate the grid loaded at, the manifest's or a save's (`ENGINE.5`).
    rate: u32,
    acts: u64,
    settle: Settle,
    settle_steps: u32,
    wrote: bool,
    wrote_before: bool,
}

impl std::fmt::Debug for Cartridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cartridge")
            .field("manifest", &self.manifest)
            .field("camera", &self.camera)
            .field("machine", &self.machine)
            .finish()
    }
}

impl Cartridge {
    /// A cartridge's text loaded into a grid, `name` the file's name as the
    /// host gave it and `size` its length in bytes, for the File sheet.
    pub fn load(text: &str, name: &str, size: usize) -> Result<Cartridge, LineRefusal> {
        Cartridge::load_with(text, name, size, None)
    }

    /// The load, and with a file its lines laid in the grid before the machine
    /// is made, in the place of the cells the cartridge's rows held there
    /// (version 9, `CART.16`'s second slice): the file read by the Format
    /// sheet's templates, so that the grid is the cartridge's with that file's
    /// rows, at the frame its rows say, nothing computed.
    fn load_with(
        text: &str,
        name: &str,
        size: usize,
        file: Option<&str>,
    ) -> Result<Cartridge, LineRefusal> {
        // The file's limit (section 10), held here since ENGINE.5, so that a
        // save a host writes under it loads again.
        if text.len() > MAX_CARTRIDGE_BYTES {
            return Err(refused(
                0,
                "cart-too-large",
                &[
                    ("size", &grouped(text.len())),
                    (
                        "limit",
                        &format!("{} (16 MiB)", grouped(MAX_CARTRIDGE_BYTES)),
                    ),
                ],
            ));
        }
        // One digest, one grid (ENGINE.36): a replay names its cartridge by
        // its text with LF line ends, a `.vla` is CRLF in a tree and LF in a
        // page, and the reader keeps what a literal holds, so a raw line
        // break in one is a line feed whatever the file's line ends. The
        // copy lasts the reading alone, under every heap's high-water mark.
        let lf;
        let text = if text.contains("\r\n") {
            lf = text.replace("\r\n", "\n");
            lf.as_str()
        } else {
            text
        };
        // The forms one at a time (ENGINE.5, over Frazaro's KERNEL.72): the
        // text read through once for its refusals, each form made at its turn
        // and given up after it, so that a save of a large board is never
        // held as forms whole, a peak many times its size.
        let mut forms = each_form(text).map_err(|refusal| LineRefusal { line: 0, refusal })?;
        // A source is the pass's to expand and never the load's: refused
        // before its manifest, which a source may open on an include before,
        // found by the heads alone, no form made, a head's word compared
        // without case as a form's head is.
        let source = |head: &str| {
            ["defmacro", "include"]
                .into_iter()
                .find(|word| head.eq_ignore_ascii_case(word))
        };
        if let Some((word, line)) = forms
            .heads()
            .find_map(|(head, line)| source(head).map(|word| (word, line)))
        {
            return Err(refused(
                line,
                "cart-source-unexpanded",
                &[("form", &format!("({word} ...)"))],
            ));
        }
        let Some(first) = forms.next() else {
            return Err(refused(
                0,
                "cart-manifest-invalid",
                &[("what", "is missing: the file holds no form")],
            ));
        };
        let manifest = Manifest::read(&first)?;
        // A save's drafts, the editor's boxes a person typed (ENGINE.40's
        // second slice; docs/SPEC.md section 7.5): the page's and never the
        // grid's, set aside wherever a file holds one, so that a save loads
        // the grid it loads without them.
        let mut draft = read_rows_each(forms.filter(|form| !is_draft(form)))?;
        let camera = draft.find_sheet("Camera").is_some();
        check_devices(&draft, &manifest, camera)?;
        if let Some(file) = file {
            let format = check_format(&draft, &manifest)?;
            lay_file(&mut draft, format.as_ref(), file)?;
        }
        let (frame, rate) = make_own_sheets(&mut draft, &manifest, name, size);
        // The keyboard's sheets name sheets the rows hold (version 6, SPEC.5).
        for (sheet, at, text) in &manifest.keyed {
            if draft.find_sheet(sheet).is_none() {
                return Err(refused(
                    *at,
                    "cart-manifest-invalid",
                    &[(
                        "what",
                        &format!(
                            "gives {text}, naming {}, a sheet the cartridge does not hold",
                            quoted(sheet)
                        ),
                    )],
                ));
            }
        }
        // A bound names sheets the rows hold (version 6, CART.12's hand test).
        for sheet in &manifest.bound {
            if draft.find_sheet(sheet).is_none() {
                return Err(refused(
                    manifest.bound_line,
                    "cart-manifest-invalid",
                    &[(
                        "what",
                        &format!(
                            "gives (bound {}), a sheet the cartridge does not hold",
                            quoted(sheet)
                        ),
                    )],
                ));
            }
        }
        let mut machine = Machine::new(draft, library::language())?;
        if frame > 0 {
            machine
                .resume_at(frame)
                .map_err(|refusal| LineRefusal { line: 0, refusal })?;
        }
        Ok(Cartridge {
            machine,
            manifest,
            camera,
            rate,
            // a save's frame is its acts for a cartridge that settles, whose
            // Clock counts acts (section 3.5)
            acts: frame,
            settle: Settle::Settled,
            settle_steps: 0,
            wrote: false,
            wrote_before: false,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn machine(&self) -> &Machine {
        &self.machine
    }

    /// The load's answer: `(cartridge <handle> "<title>" <mode> <w> <h> <rate>)`,
    /// the rate the grid loaded at, which since `ENGINE.5` is a save's own where
    /// the person changed it, so that a host steps at it from the first frame.
    pub fn row(&self, handle: u32) -> String {
        let m = &self.manifest;
        format!(
            "(cartridge {handle} {} {} {} {} {})",
            quoted(&m.title),
            m.mode.word(),
            m.width,
            m.height,
            self.rate
        )
    }

    /// `describe`: the manifest's directives, one a row; a `device` row for
    /// each device sheet the grid holds, the Screen at its window and the
    /// rest at their layouts' extents; then the budget, the formula cells a
    /// frame, their product with the rate, and the charter's line; then the
    /// machine's census (Frazaro's `KERNEL.30`, laid here; `vla-lang` 0.9.2),
    /// the plan's row, a `readers` row for each sheet whose changes are
    /// followed, and a `shape` row for each shape with the path each of its
    /// reads takes, so that what a cartridge costs a frame is read before a
    /// frame runs (`docs/SPEC.md` section 2's rules, each read off a row).
    pub fn describe(&self) -> String {
        let mut out = String::new();
        for d in &self.manifest.directives {
            out.push_str(d);
            out.push('\n');
        }
        // A sheet's place is the machine's to say: since vla-lang 0.9.0 the
        // grid it lends is borrowed mutably, its twins' cells made first. A
        // device a later version made is a sheet of the cartridge's own here.
        for device in DEVICES {
            if device.since() > self.manifest.spec {
                continue;
            }
            match self.machine.find_sheet(device.name()) {
                Some(si) if si < self.machine.sheets() => {}
                _ => continue,
            }
            let range = match device {
                Device::Screen => self.manifest.window(),
                _ => {
                    let l = device.layout(self.manifest.spec);
                    let (top, left) = (l[0].0, l[0].1);
                    let bottom = l.iter().map(|r| r.2).max().unwrap_or(top);
                    let right = l.iter().map(|r| r.3).max().unwrap_or(left);
                    spell((top, left, bottom, right))
                }
            };
            out.push_str(&format!(
                "(device {} {} {})\n",
                quoted(device.name()),
                quoted(&range),
                device.direction()
            ));
        }
        let formulas = self.machine.formulas().0 as u64;
        let rate = u64::from(self.manifest.rate);
        out.push_str(&format!(
            "(budget {rate} {formulas} {} {LINE})\n",
            rate * formulas
        ));
        out.push_str(&self.machine.census());
        out
    }

    /// Rows written, the engine's checks first, then the machine's write,
    /// all or none: the cells changed. A write that changed a cell is noted
    /// for the settle's rule (section 5), a write that changed none not.
    pub fn write(&mut self, text: &str) -> Result<usize, LineRefusal> {
        if !self.machine.in_progress() {
            let forms = read_forms(text).map_err(|refusal| LineRefusal { line: 0, refusal })?;
            for form in &forms {
                self.check_row(form)?;
            }
        }
        let n = self.machine.write(text)?;
        if n > 0 {
            self.wrote = true;
        }
        Ok(n)
    }

    /// A write of the engine's own, the Clock's frame or the settle's
    /// release, through the machine and never the checks, noted as any write.
    fn write_own(&mut self, text: &str) {
        let written = self.machine.write(text);
        debug_assert!(written.is_ok(), "the engine's own write: {written:?}");
        if written.is_ok_and(|n| n > 0) {
            self.wrote = true;
        }
    }

    /// The rows an act holds for its own frame alone, released before the
    /// first settle step (section 5): each of the press's cells, `Input!B13`
    /// to `B15`, holding other than 0 written 0, and the command's, `B20`,
    /// holding other than the empty text written empty; the place, `B11`,
    /// `B12` and `B19`, kept. A cell the sheet does not hold is left alone,
    /// since a write that adds a cell has the language compute every cell at
    /// the next frame, and a release that changes nothing is no write.
    fn release(&mut self) {
        let Some(si) = self.machine.find_sheet("Input") else {
            return;
        };
        let rows: Vec<String> = [(13, false), (14, false), (15, false), (20, true)]
            .into_iter()
            .filter_map(|(row, text)| {
                let rest = if text {
                    calc::Value::Text(String::new())
                } else {
                    calc::Value::Number(0.0)
                };
                // the cell as it stands, a value the host wrote; nothing where the sheet holds none
                let held = Env::read(&self.machine, (si, row, 2)).ok()?;
                (held != calc::Value::Empty && held != rest).then(|| {
                    format!(
                        "(cell \"Input\" \"B{row}\" {})",
                        if text { "\"\"" } else { "0" }
                    )
                })
            })
            .collect();
        if !rows.is_empty() {
            self.write_own(&rows.join("\n"));
        }
    }

    /// Where the settle stands after the last done frame: `Settled` for a
    /// cartridge that does not settle (version 6, section 5).
    pub fn settle(&self) -> Settle {
        self.settle
    }

    /// The step's answer (section 4.4): the language's row, and, for a
    /// cartridge that settles, a done frame's word, `settling` or
    /// `unsettled`, before its close.
    pub fn step_row(&self, step: &Step) -> String {
        let row = step.row();
        match (step.done, self.settle.word()) {
            (true, Some(word)) if self.manifest.settle.is_some() => {
                format!("{} {word})", &row[..row.len() - 1])
            }
            _ => row,
        }
    }

    /// The engine's checks of one written row, section 4.3 and section 3.9:
    /// a row the machine would refuse whatever its target is left to it.
    /// A row is read by its first four items, so that a word after its value,
    /// the language's `dynamic` since vla-lang 0.13.0, is the machine's to
    /// read or refuse and never takes a row past these checks. An `empty` row
    /// (since `ENGINE.30`'s pin to vla-lang 0.15.0, Frazaro's `KERNEL.46`)
    /// names its target and no value, three items, and meets the checks a
    /// `cell` row meets at the same place: a Screen cell past the window and a
    /// device's cell past its layout refused, and the Clock's three, none of
    /// them a cell a write gives back to no value.
    fn check_row(&self, form: &Form) -> Result<(), LineRefusal> {
        let Form::List(l) = form else { return Ok(()) };
        let (head, sheet, addr, value) = match l.items.as_slice() {
            [Form::Sym(head), Form::Str(sheet), Form::Str(addr), value, ..] => {
                (head, sheet, addr, Some(value))
            }
            [Form::Sym(head), Form::Str(sheet), Form::Str(addr)] => (head, sheet, addr, None),
            _ => return Ok(()),
        };
        let checked = match value {
            Some(_) => matches!(head.as_str(), "cell" | "formula" | "derived"),
            None => head == "empty",
        };
        if !checked {
            return Ok(());
        }
        let Some(range) = parse_a1_range(addr) else {
            return Ok(());
        };
        let Some(si) = self.machine.find_sheet(sheet) else {
            return Ok(());
        };
        if si >= self.machine.sheets() {
            return Ok(());
        }
        let Some(name) = self.machine.sheet_name(si) else {
            return Ok(());
        };
        let Some(device) = Device::of_spec(name, self.manifest.spec) else {
            return Ok(());
        };
        let target = format!("{sheet}!{addr}");
        let at = (range.top, range.left, range.bottom, range.right);
        if device == Device::Screen {
            let m = &self.manifest;
            if !self.camera && (range.bottom > m.height || range.right > m.width) {
                return Err(refused(
                    l.line,
                    "cart-screen-outside",
                    &[("target", &target), ("window", &m.window())],
                ));
            }
            return Ok(());
        }
        let spec = self.manifest.spec;
        if !within(at, device.layout(spec)) {
            return Err(refused(
                l.line,
                "cart-device-cell-outside",
                &[
                    ("target", &target),
                    ("sheet", name),
                    ("layout", &spell_all(name, device.layout(spec))),
                ],
            ));
        }
        if head == "formula" && device.host_cells(spec).iter().any(|h| intersects(*h, at)) {
            return Err(refused(
                l.line,
                "cart-device-cell-formula",
                &[
                    ("target", &target),
                    ("cells", &spell_all(name, device.host_cells(spec))),
                ],
            ));
        }
        if head == "derived"
            && device
                .derived_blocked(spec)
                .iter()
                .any(|b| intersects(*b, at))
        {
            return Err(refused(
                l.line,
                "cart-write-derived",
                &[
                    ("target", &target),
                    ("cells", &spell_all(name, device.derived_blocked(spec))),
                ],
            ));
        }
        if device == Device::Clock && matches!(head.as_str(), "cell" | "empty") {
            check_clock(l.line, sheet, &range, value, self.manifest.settle.is_some())?;
        }
        if head == "formula" && device == Device::Format {
            return Err(refused(
                l.line,
                "cart-format-invalid",
                &[(
                    "what",
                    &format!(
                        "A formula cannot go into {target}: a file's lines are said as values, which a file is read by before any frame computes"
                    ),
                )],
            ));
        }
        Ok(())
    }

    /// One step: when no frame is in progress, the next frame's number into
    /// `Clock!B1` first, the step's first act (section 3.5), so a frame that
    /// yields across calls is numbered once; then the machine's step.
    ///
    /// A cartridge that settles (version 6, `CART.12`; section 5) numbers
    /// the Clock at a step that begins an act alone, its count of acts, the
    /// load's first step among them; a step after a done frame that left the
    /// grid settling is a settle step, which leaves the Clock and, the first
    /// after an act, releases the act's press and command. A done frame then
    /// settles the grid when it changed no formula cell's value and no write
    /// landed before it (the language's fixed point, `Machine::changed`), and
    /// else leaves it settling, or unsettled once K settle steps have
    /// followed the act.
    pub fn step(&mut self, budget: usize) -> Step {
        if !self.machine.in_progress() {
            match self.manifest.settle {
                None => {
                    let next = self.machine.frame() + 1;
                    self.write_own(&format!("(cell \"Clock\" \"B1\" {next})"));
                }
                Some(_) if self.settle == Settle::Settling => {
                    if self.settle_steps == 0 {
                        self.release();
                    }
                    self.settle_steps += 1;
                }
                Some(_) => {
                    self.acts += 1;
                    self.settle_steps = 0;
                    self.write_own(&format!("(cell \"Clock\" \"B1\" {})", self.acts));
                }
            }
            self.wrote_before = std::mem::take(&mut self.wrote);
        }
        let step = self.machine.step(budget);
        if let (true, Some(k)) = (step.done, self.manifest.settle) {
            let moving = self.wrote_before || self.machine.changed() > 0;
            self.settle = if !moving {
                Settle::Settled
            } else if self.settle_steps < k {
                Settle::Settling
            } else {
                Settle::Unsettled
            };
        }
        step
    }

    /// A view, as the machine answers it: the engine adds nothing.
    pub fn view(
        &self,
        projection: &str,
        sheet: &str,
        window: Option<&str>,
    ) -> Result<Viewed, Refusal> {
        self.machine.view(projection, sheet, window)
    }

    /// A sheet's `values` record.
    fn values(&self, sheet: &str) -> Result<String, Refusal> {
        match self.view("values", sheet, None)? {
            Viewed::Text(record) => Ok(record),
            Viewed::Bytes(_) => Ok(String::new()),
        }
    }

    /// The Format sheet as the grid holds it now (version 9; section 3.11), a
    /// person's edits of it among its values, read by `crate::lines`; refused by
    /// name where the cartridge says no file's lines or says them wrongly.
    pub fn format(&self) -> Result<lines::Format, Refusal> {
        let invalid = |what: &str| raise("cart-format-invalid", &[("what", what)]);
        let spec = self.manifest.spec;
        if Device::Format.since() > spec {
            return Err(invalid(&format!(
                "The cartridge is written to (spec {spec}), which says no file's lines"
            )));
        }
        let own = |name: &str| {
            self.machine
                .find_sheet(name)
                .is_some_and(|si| si < self.machine.sheets())
        };
        if !own("Format") {
            return Err(invalid(
                "The cartridge holds no Format sheet, so it says no file's lines",
            ));
        }
        let cells =
            cells_of_record(&self.values("Format")?, "Format", None).map_err(|e| invalid(&e))?;
        let format = lines::Format::of(|row, col| cells.get(&(row, col)).cloned())
            .map_err(|f| invalid(&f.what))?;
        for template in &format.templates {
            if let Some(what) = line_sheet_flaw(template, spec, own(&template.sheet)) {
                return Err(invalid(&what));
            }
        }
        Ok(format)
    }

    /// The file the grid's sheets say (version 9, `CART.16`'s second slice): each
    /// sheet a line of the Format sheet names, its rows from the first to the
    /// last that holds anything in a line's columns, written by the templates, a
    /// row a line; a formula's cell by its value. A row no line says is refused
    /// by its cell, `cart-file-unwritten`, and nothing is written.
    pub fn file_text(&self) -> Result<String, Refusal> {
        let format = self.format()?;
        let unwritten = |what: &str| raise("cart-file-unwritten", &[("what", what)]);
        let mut sheets = Vec::with_capacity(format.tabs.len());
        for tab in &format.tabs {
            let within = Some((format.first_row, tab.columns.as_slice()));
            sheets.push(
                cells_of_record(&self.values(&tab.name)?, &tab.name, within)
                    .map_err(|e| unwritten(&e))?,
            );
        }
        lines::write(&format, &sheets).map_err(|e| unwritten(&e))
    }

    /// A save, as a host writes one (section 7.5; `ENGINE.5`): the manifest the
    /// cartridge was loaded with, the first form of `loaded` as written; every
    /// sheet that is no twin, its `fills` view whole, in the record's order; and
    /// then the loaded text's `name` rows, which no view prints and no write
    /// makes. The host's `saveText` writes the same, which the loop oracle holds.
    pub fn save_text(&self, loaded: &str) -> Result<String, Refusal> {
        let loaded = loaded.replace("\r\n", "\n");
        let mut out = first_form_text(&loaded).to_string();
        out.push('\n');
        for i in 0..self.machine.sheets() {
            let name = self.machine.sheet_name(i).unwrap_or_default().to_string();
            if let Viewed::Text(fills) = self.view("fills", &name, None)? {
                out.push_str(&fills);
            }
        }
        for line in loaded.lines().filter(|l| l.starts_with("(name ")) {
            out.push_str(line);
            out.push('\n');
        }
        Ok(out)
    }

    /// A file opened under a cartridge (version 9, `CART.16`'s second slice):
    /// the cartridge's text with the file's lines in the place of the cells its
    /// sheets held, a cartridge's text in its turn, which a host loads as it
    /// loads any. The cartridge is loaded apart with the file's rows laid in it
    /// and saved at once, so the answer is a save at the frame the cartridge's
    /// rows say, 0 for a cartridge that never ran. A line no template reads is
    /// refused by its number, `cart-file-unread`, the record's line the file's.
    pub fn opened(cart: &str, file: &str) -> Result<String, LineRefusal> {
        let loaded = Cartridge::load_with(cart, "", cart.len(), Some(file))?;
        loaded
            .save_text(cart)
            .map_err(|refusal| LineRefusal { line: 0, refusal })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256::sha256_hex;

    // The repository's cartridges, read at run time by the tests that hold
    // the engine to them, each `None` once its test has stood down by name in
    // a package, which holds no `cartridges/` (REPO.4; `crate::repository`).

    /// Life's soup (CART.1), the benchmark's first fixture.
    fn life() -> Option<String> {
        crate::repository::read("life/life.vla")
    }

    /// The plane's test card (ENGINE.2): every kind of value under a panning Camera.
    fn testcard() -> Option<String> {
        crate::repository::read("testcard/testcard.vla")
    }

    const COLORS: [&str; 16] = [
        "#000000", "#FFFFFF", "#0000AA", "#00AA00", "#00AAAA", "#AA0000", "#AA00AA", "#AA5500",
        "#AAAAAA", "#555555", "#5555FF", "#55FF55", "#55FFFF", "#FF5555", "#FF55FF", "#FFFF55",
    ];

    /// The rule of Life over the previous frame, on the cell it is written
    /// in, the first frame the Seed sheet's cell.
    const RULE: &str = "=IF(Clock!$B$1=1,Seed!B2,IF(OR(SUM(Screen.last!A1:C3)-Screen.last!B2=3,AND(Screen.last!B2=1,SUM(Screen.last!A1:C3)-Screen.last!B2=2)),1,0))";

    /// A small Life, 12 by 10, its interior `B2:K9` the rule and its first
    /// frame the Seed sheet: a glider and a blinker.
    const SEEDED: [(u32, u32); 8] = [
        (2, 3),
        (3, 4),
        (4, 2),
        (4, 3),
        (4, 4),
        (7, 8),
        (7, 9),
        (7, 10),
    ];

    fn manifest(rate: u32, extra: &str) -> String {
        format!(
            "(cartridge \"small\"\n  (spec 2)\n  (title \"Small\")\n  (rate {rate})\n  (screen plane 12 10)\n  (seed 1){extra})\n"
        )
    }

    fn palette() -> String {
        let mut out = String::new();
        for (i, c) in COLORS.iter().enumerate() {
            out.push_str(&format!(
                "(cell \"Palette\" \"A{r}\" {i})\n(cell \"Palette\" \"B{r}\" \"{c}\")\n",
                r = i + 1
            ));
        }
        out
    }

    fn small_rows() -> String {
        let mut out = String::from(
            "(sheet \"Screen\" visible)\n(sheet \"Palette\" visible)\n(sheet \"Seed\" visible)\n",
        );
        out.push_str(&palette());
        out.push_str("(cell \"Seed\" \"B2:K9\" 0)\n");
        out.push_str(&format!(
            "(formula \"Screen\" \"B2:K9\" \"{}\")\n",
            RULE.replace('"', "\\\"")
        ));
        out
    }

    /// The small Life's text with each `(row col)` of the Seed set alive.
    fn small(rate: u32) -> String {
        let seeds: String = SEEDED
            .iter()
            .map(|(r, c)| format!("(cell \"Seed\" \"{}\" 1)\n", address(*r, *c)))
            .collect();
        // The Seed's fill and its cells would write a cell twice, so the
        // fill covers the rows the pattern leaves alone and the pattern's
        // rows are written cell by cell.
        let mut rows = small_rows().replace("(cell \"Seed\" \"B2:K9\" 0)\n", "");
        for r in 2..=9u32 {
            for c in 2..=11u32 {
                if !SEEDED.contains(&(r, c)) {
                    rows.push_str(&format!("(cell \"Seed\" \"{}\" 0)\n", address(r, c)));
                }
            }
        }
        format!("{}{rows}{seeds}", manifest(rate, ""))
    }

    fn load(text: &str) -> Result<Cartridge, LineRefusal> {
        Cartridge::load(text, "small.vla", text.len())
    }

    fn id_of(r: Result<Cartridge, LineRefusal>) -> String {
        match r {
            Ok(_) => "loaded".to_string(),
            Err(e) => e.refusal.id,
        }
    }

    fn text_of(r: Result<Cartridge, LineRefusal>) -> String {
        match r {
            Ok(_) => "loaded".to_string(),
            Err(e) => format!("{} line {}: {}", e.refusal.id, e.line, e.refusal.text),
        }
    }

    fn plane(c: &Cartridge) -> Vec<u8> {
        match c.view("plane", "Screen", Some("A1:L10")) {
            Ok(Viewed::Bytes(b)) => b,
            other => panic!("the plane: {other:?}"),
        }
    }

    fn cell_text(c: &Cartridge, sheet: &str, addr: &str) -> String {
        let record = match c.view("grid", sheet, Some(addr)) {
            Ok(Viewed::Text(t)) => t,
            other => panic!("the record: {other:?}"),
        };
        record
            .lines()
            .find(|l| l.starts_with("(cell ") || l.starts_with("(value "))
            .unwrap_or("")
            .to_string()
    }

    /// Life by hand over a 12 by 10 grid whose border stays dead.
    fn reference(generation: usize) -> Vec<u8> {
        let (w, h) = (12usize, 10usize);
        let mut g = vec![0u8; w * h];
        for (r, c) in SEEDED {
            g[(r as usize - 1) * w + (c as usize - 1)] = 1;
        }
        for _ in 0..generation {
            let mut n = vec![0u8; w * h];
            for r in 1..h - 1 {
                for c in 1..w - 1 {
                    let mut sum = 0;
                    for dr in 0..3 {
                        for dc in 0..3 {
                            sum += g[(r + dr - 1) * w + (c + dc - 1)];
                        }
                    }
                    let me = g[r * w + c];
                    let others = sum - me;
                    n[r * w + c] = u8::from(others == 3 || (me == 1 && others == 2));
                }
            }
            g = n;
        }
        g
    }

    /// Every formula cell of the grid, its twins' among them. The grid is
    /// lent mutably since vla-lang 0.9.0, which makes the twins' cells
    /// first, so the test reads the machine's own field.
    fn formulas(c: &mut Cartridge) -> Vec<(usize, u32, u32, Content)> {
        let mut out = Vec::new();
        for (si, sheet) in c.machine.workbook().sheets.iter().enumerate() {
            for (&(row, col), cell) in &sheet.cells {
                if is_formula(&cell.content) {
                    out.push((si, row, col, cell.content.clone()));
                }
            }
        }
        out
    }

    /// A raw line break in a literal is one line feed at the load, whatever
    /// the file's line ends, so that one digest is one grid (ENGINE.36).
    #[test]
    fn a_raw_line_break_in_a_literal_is_one_line_feed_whatever_the_files_line_ends() {
        let lf = "(cartridge \"t\"\n  (spec 3)\n  (title \"t\")\n  (rate 30)\n  (screen grid 4 2)\n  (seed 1))\n(sheet \"Screen\" visible)\n(cell \"Screen\" \"A1\" \"raw\nbreak\")\n(formula \"Screen\" \"B1\" \"=LEN(A1)\")\n";
        let crlf = lf.replace('\n', "\r\n");
        let values = |text: &str| {
            let mut c = Cartridge::load(text, "t.vla", lf.len()).expect("it loads");
            let _ = c.step(0);
            let v = c.view("values", "Screen", Some("A1:B1")).expect("a view");
            String::from_utf8(v.bytes().to_vec()).expect("text")
        };
        let held = values(&crlf);
        assert_eq!(held, values(lf), "one digest, one grid");
        assert!(
            held.contains("\"raw\nbreak\"") && held.contains("(value \"Screen\" \"B1\" 9)"),
            "{held}"
        );
    }

    /// A rule's answers through the engine's views (ENGINE.37, decision 20):
    /// the values record prints a lit cell's `lit` row after its others, alone
    /// at a cell holding nothing, and a window's changes name a cell whose
    /// answer alone moved, its `lit` row among its rows, so that the host's
    /// premise, a lit row a cell's row on the change path, is the engine's too.
    #[test]
    fn a_rules_answer_is_a_cells_row_in_its_values_and_its_changes() {
        let text = "(cartridge \"t\"\n  (spec 3)\n  (title \"t\")\n  (rate 30)\n  (screen grid 4 2)\n  (seed 1))\n(sheet \"Screen\" visible)\n(format 1 (fill \"FFE699\"))\n(conditional \"Screen\" 1 \"A1:B1\" \"=MOD(Clock!$B$1,2)=1\" 1)\n(cell \"Screen\" \"A1\" 7)\n";
        let mut c = Cartridge::load(text, "t.vla", text.len()).expect("it loads");
        let view = |c: &Cartridge, projection: &str| {
            let v = c.view(projection, "Screen", Some("A1:B1")).expect("a view");
            String::from_utf8(v.bytes().to_vec()).expect("text")
        };
        let _ = c.step(0);
        let lit = view(&c, "values");
        assert!(
            lit.contains("(conditional \"Screen\" 1 \"A1:B1\" \"=MOD(Clock!$B$1,2)=1\" 1)\n")
                && lit.ends_with(
                    "(cell \"Screen\" \"A1\" 7)\n(lit \"Screen\" \"A1\" 1)\n(lit \"Screen\" \"B1\" 1)\n"
                ),
            "frame 1, the answer true: {lit}"
        );
        let _ = c.step(0);
        let out = view(&c, "changes");
        assert_eq!(
            out, "(changes \"Screen\" \"A1:B1\" 1 2 2)\n(cell \"Screen\" \"A1\" 7)\n(empty \"Screen\" \"B1\")\n",
            "frame 2, the answer false and no value moving"
        );
        let _ = c.step(0);
        let back = view(&c, "changes");
        assert_eq!(
            back,
            "(changes \"Screen\" \"A1:B1\" 2 3 2)\n(cell \"Screen\" \"A1\" 7)\n(lit \"Screen\" \"A1\" 1)\n(lit \"Screen\" \"B1\" 1)\n",
            "frame 3, the answer true again"
        );
    }

    #[test]
    fn the_catalog_holds_every_id_the_engine_raises() {
        let ids = [
            ("cart-manifest-invalid", vec![("what", "x")]),
            ("cart-spec-unsupported", vec![("spec", "3")]),
            (
                "cart-screen-outside",
                vec![("target", "x"), ("window", "x")],
            ),
            ("cart-palette-invalid", vec![("what", "x")]),
            (
                "cart-device-cell-formula",
                vec![("target", "x"), ("cells", "x")],
            ),
            (
                "cart-device-cell-outside",
                vec![("target", "x"), ("sheet", "x"), ("layout", "x")],
            ),
            (
                "cart-formula-volatile",
                vec![("cell", "x"), ("function", "x")],
            ),
            ("cart-write-derived", vec![("target", "x"), ("cells", "x")]),
            ("cart-source-unexpanded", vec![("form", "x")]),
            ("cart-write-clock", vec![("target", "x"), ("what", "x")]),
            ("cart-command-invalid", vec![("what", "x")]),
            ("cart-too-large", vec![("size", "x"), ("limit", "x")]),
            ("cart-format-invalid", vec![("what", "x")]),
            ("cart-file-unread", vec![("what", "x")]),
            ("cart-file-unwritten", vec![("what", "x")]),
        ];
        assert_eq!(catalog().count(), ids.len(), "every entry is raised");
        for (id, slots) in &ids {
            let r = catalog().raise(id, slots).expect("the id is the engine's");
            assert!(
                !r.text.contains("RaiseMsg"),
                "{id} fills every slot: {}",
                r.text
            );
            assert!(!r.text.contains('{'), "{id} leaves no slot: {}", r.text);
            assert_eq!(r.source, "Alonzo-Cart");
        }
        // An id the engine does not hold is the language's.
        assert_eq!(
            raise("grid-handle-unknown", &[("handle", "9")]).id,
            "grid-handle-unknown"
        );
        assert!(!raise("grid-handle-unknown", &[("handle", "9")])
            .text
            .contains("RaiseMsg"));
    }

    #[test]
    fn a_manifest_defect_is_refused_by_name() {
        let good = small(30);
        assert_eq!(id_of(load(&good)), "loaded");
        let cases: [(&str, &str, &str); 12] = [
            ("  (rate 30)\n", "", "has no (rate ...)"),
            ("(rate 30)", "(rate 121)", "where (rate ...)"),
            ("(rate 30)", "(rate 30) (rate 30)", "gives (rate ...) twice"),
            (
                "(screen plane 12 10)",
                "(screen plane 321 10)",
                "where (screen ...)",
            ),
            (
                "(screen plane 12 10)",
                "(screen grid 81 10)",
                "where (screen ...)",
            ),
            (
                "(screen plane 12 10)",
                "(screen photo 12 10)",
                "where (screen ...)",
            ),
            ("(seed 1)", "(seed 0)", "where (seed ...)"),
            ("(seed 1)", "(seed 2147483647)", "where (seed ...)"),
            ("(title \"Small\")", "(title Small)", "where (title ...)"),
            (
                "(seed 1)",
                "(seed 1) (color 3)",
                "a directive this version does not know",
            ),
            (
                "(cartridge \"small\"",
                "(cartridge \"Small\"",
                "names the cartridge \"Small\"",
            ),
            ("(seed 1)", "(seed 1) (notes 3)", "where (notes ...)"),
        ];
        for (from, to, want) in cases {
            assert_eq!(
                good.matches(from).count(),
                1,
                "the anchor {from} is in the text once"
            );
            let text = text_of(load(&good.replacen(from, to, 1)));
            assert!(
                text.starts_with("cart-manifest-invalid"),
                "{from} -> {to}: {text}"
            );
            assert!(text.contains(want), "{from} -> {to}: {text}");
        }
        let no_form = text_of(load("; nothing but a comment\n"));
        assert!(no_form.starts_with("cart-manifest-invalid"), "{no_form}");
        let not_first = text_of(load(&format!("(sheet \"Screen\" visible)\n{good}")));
        assert!(not_first.contains("first form"), "{not_first}");
    }

    #[test]
    fn a_later_spec_is_refused_before_its_directives() {
        let text = small(30).replacen("(spec 2)", "(spec 15)\n  (layers 2)", 1);
        let r = load(&text).expect_err("a later page is refused");
        assert_eq!(r.refusal.id, "cart-spec-unsupported");
        assert_eq!(r.line, 2, "the spec's own line");
        assert!(r.refusal.text.contains("(spec 15)"), "{}", r.refusal.text);
        assert!(r.refusal.text.contains("(spec 14)"), "{}", r.refusal.text);
        // Version 3 adds no row and no directive, version 4's rows and version 5's
        // sheet and row are their cartridges' alone, version 6's directive is its
        // own cartridges', version 7 adds nothing the engine reads, version 8's
        // column is its own cartridges', and so are version 9's sheet, version
        // 10's directive, version 11's rows, version 12's sheets, version 13's
        // row and version 14's sheets: every page's loads alike.
        for spec in [
            "(spec 1)",
            "(spec 3)",
            "(spec 4)",
            "(spec 5)",
            "(spec 6)",
            "(spec 7)",
            "(spec 8)",
            "(spec 9)",
            "(spec 10)",
            "(spec 11)",
            "(spec 12)",
            "(spec 13)",
            "(spec 14)",
        ] {
            assert_eq!(
                id_of(load(&small(30).replacen("(spec 2)", spec, 1))),
                "loaded",
                "{spec}"
            );
        }
    }

    /// Version 14's two sheets (`CART.5`'s fifth slice, the MIDI port): the MidiIn
    /// sheet, an input, and the MidiOut sheet, an effect, each held to `A1:D257`,
    /// devices of a (spec 14) cartridge alone, described after the others. A lane
    /// is a row, its kind, its channel, its number and its value: the MidiIn
    /// sheet's values are the host's to write, so a formula there is refused and
    /// no derived write lands there, where a lane's first three cells are the
    /// cartridge's, a value or a formula; every cell of the MidiOut sheet is the
    /// cartridge's. A cartridge written to 1 to 13 may hold sheets of those names
    /// of its own, any cell of them, never described as devices.
    #[test]
    fn version_fourteen_s_sheets_are_a_version_fourteen_cartridge_s_alone() {
        let thirteen = small(30).replacen("(spec 2)", "(spec 13)", 1);
        let fourteen = small(30).replacen("(spec 2)", "(spec 14)", 1);
        let port = "(cell \"MidiIn\" \"A1\" \"kind\")\n(cell \"MidiIn\" \"B1\" \"channel\")\n\
                    (cell \"MidiIn\" \"C1\" \"number\")\n(cell \"MidiIn\" \"D1\" \"value\")\n\
                    (cell \"MidiIn\" \"A2\" \"key\")\n(cell \"MidiIn\" \"D2\" 60)\n\
                    (cell \"MidiIn\" \"A3\" \"control\")\n(formula \"MidiIn\" \"C3\" \"=70+Seed!$B$2\")\n\
                    (cell \"MidiIn\" \"D3\" 0)\n(cell \"MidiIn\" \"A257\" \"bend\")\n\
                    (cell \"MidiOut\" \"A1\" \"kind\")\n(cell \"MidiOut\" \"D1\" \"value\")\n\
                    (cell \"MidiOut\" \"A2\" \"note\")\n(cell \"MidiOut\" \"B2\" 1)\n\
                    (formula \"MidiOut\" \"C2\" \"=MidiIn!$D$2+12\")\n\
                    (formula \"MidiOut\" \"D2\" \"=IF(MidiIn!$D$3>0,100,0)\")\n\
                    (cell \"MidiOut\" \"D257\" 0)\n";
        // At 13 the two sheets are the cartridge's own: a cell anywhere, a formula
        // where version 14's host would write, no device.
        let own = load(&format!(
            "{thirteen}{port}(cell \"MidiIn\" \"Z500\" 1)\n(formula \"MidiIn\" \"D4\" \"=1+1\")\n\
             (cell \"MidiOut\" \"E1\" 1)\n"
        ))
        .expect("at version 13 the sheets are the cartridge's own");
        let d = own.describe();
        assert!(
            !d.contains("(device \"MidiIn\"") && !d.contains("(device \"MidiOut\""),
            "{d}"
        );
        let mut c = load(&format!("{fourteen}{port}")).expect("a (spec 14) port loads");
        let d = c.describe();
        assert!(d.contains("(device \"MidiIn\" \"A1:D257\" input)\n"), "{d}");
        assert!(
            d.contains("(device \"MidiOut\" \"A1:D257\" effect)\n"),
            "{d}"
        );
        assert!(
            d.find("(device \"MidiIn\"") < d.find("(device \"MidiOut\"")
                && d.find("(device \"Audio\"")
                    .map_or(true, |a| a < d.find("(device \"MidiIn\"").unwrap()),
            "{d}"
        );
        // What the port says is a value the host writes, and what the cartridge
        // plays out a formula's value after the step: the key moved, the note
        // follows it, and the controller above 0 opens the note.
        assert_eq!(
            c.write("(cell \"MidiIn\" \"D2\" 64) (cell \"MidiIn\" \"D3\" 127)"),
            Ok(2)
        );
        assert!(c.step(0).done, "the step");
        let Ok(Viewed::Text(values)) = c.view("values", "MidiOut", Some("A2:D2")) else {
            panic!("the MidiOut sheet's record");
        };
        assert!(
            values.contains("(value \"MidiOut\" \"C2\" 76)")
                && values.contains("(value \"MidiOut\" \"D2\" 100)"),
            "{values}"
        );
        // A lane's kind, channel and number take a person's edit, a value or a
        // formula; its value takes a value alone, and no derived write.
        assert_eq!(c.write("(cell \"MidiIn\" \"C3\" 74)"), Ok(1));
        assert_eq!(c.write("(formula \"MidiIn\" \"B3\" \"=1+1\")"), Ok(1));
        let r = c
            .write("(formula \"MidiIn\" \"D3\" \"=1+1\")")
            .expect_err("a lane's value is the host's");
        assert_eq!(r.refusal.id, "cart-device-cell-formula");
        assert!(
            r.refusal.text.contains("MidiIn!D2:D257"),
            "{}",
            r.refusal.text
        );
        let r = c
            .write("(derived \"MidiIn\" \"D3\" 7)")
            .expect_err("a lane's value takes no derived write");
        assert_eq!(r.refusal.id, "cart-write-derived");
        assert!(
            r.refusal.text.contains("MidiIn!D2:D257"),
            "{}",
            r.refusal.text
        );
        assert_eq!(c.write("(derived \"MidiIn\" \"C3\" 71)"), Ok(1));
        let formula = text_of(load(&format!(
            "{fourteen}{port}(formula \"MidiIn\" \"D4\" \"=1+1\")\n"
        )));
        assert!(
            formula.starts_with("cart-device-cell-formula") && formula.contains("MidiIn!D4"),
            "{formula}"
        );
        // A cell past either layout is refused at the load and at a write, the
        // layout named.
        for (row, cell, layout) in [
            (
                "(cell \"MidiIn\" \"E2\" 1)\n",
                "MidiIn!E2",
                "MidiIn!A1:D257",
            ),
            (
                "(cell \"MidiIn\" \"A258\" \"note\")\n",
                "MidiIn!A258",
                "MidiIn!A1:D257",
            ),
            (
                "(cell \"MidiOut\" \"E2\" 1)\n",
                "MidiOut!E2",
                "MidiOut!A1:D257",
            ),
            (
                "(cell \"MidiOut\" \"A258\" \"note\")\n",
                "MidiOut!A258",
                "MidiOut!A1:D257",
            ),
        ] {
            let past = text_of(load(&format!("{fourteen}{port}{row}")));
            assert!(
                past.starts_with("cart-device-cell-outside")
                    && past.contains(cell)
                    && past.contains(layout),
                "{past}"
            );
            let r = c.write(row.trim_end()).expect_err("outside the layout");
            assert_eq!(r.refusal.id, "cart-device-cell-outside");
            assert!(r.refusal.text.contains(layout), "{}", r.refusal.text);
        }
    }

    /// Version 13's row (`IDE.1`'s first slice): the Clock's fourth, the beat,
    /// is a (spec 13) cartridge's alone, its label the engine's and its cell the
    /// cartridge's own, a formula or a value, the host's to read. A cartridge
    /// written to 1 to 12 is refused it where version 12 refused it, its layout
    /// named as before, and describes a Clock of three rows; at 13 the Clock
    /// is four rows whether the cartridge writes the cell or not, a fifth row is
    /// outside the layout, the three cells above stay the host's, and a
    /// person's edit of the cell lands as an edit of any cell of the
    /// cartridge's does.
    #[test]
    fn version_thirteen_s_row_is_a_version_thirteen_cartridge_s_alone() {
        let twelve = small(30).replacen("(spec 2)", "(spec 12)", 1);
        let thirteen = small(30).replacen("(spec 2)", "(spec 13)", 1);
        let beat = "(formula \"Clock\" \"B4\" \"=IF(MOD(Clock!$B$1,4)=3,1,0)\")\n";
        let refused = text_of(load(&format!("{twelve}{beat}")));
        assert!(
            refused.starts_with("cart-device-cell-outside")
                && refused.contains("Clock!B4")
                && refused.contains("Clock!A1:B3"),
            "{refused}"
        );
        let old = load(&twelve).expect("a (spec 12) cartridge loads");
        assert!(
            old.describe()
                .contains("(device \"Clock\" \"A1:B3\" input)\n"),
            "{}",
            old.describe()
        );
        assert_eq!(cell_text(&old, "Clock", "A4"), "");
        // At 13 the label stands whether the cartridge names a beat or not, and
        // the cell is empty until a row writes it.
        let bare = load(&thirteen).expect("a (spec 13) cartridge that names no beat loads");
        assert!(
            bare.describe()
                .contains("(device \"Clock\" \"A1:B4\" input)\n"),
            "{}",
            bare.describe()
        );
        assert_eq!(
            cell_text(&bare, "Clock", "A4"),
            "(cell \"Clock\" \"A4\" \"beat\")"
        );
        assert_eq!(cell_text(&bare, "Clock", "B4"), "");
        let mut c = load(&format!("{thirteen}{beat}")).expect("a (spec 13) beat loads");
        assert_eq!(
            cell_text(&c, "Clock", "A4"),
            "(cell \"Clock\" \"A4\" \"beat\")"
        );
        // The beat is a formula's value after a step: frames 3 and 7 of the
        // first eight, by the frame the step itself wrote.
        let mut beats = Vec::new();
        for frame in 1..=8 {
            assert!(c.step(0).done, "frame {frame}");
            let Ok(Viewed::Text(values)) = c.view("values", "Clock", Some("B4")) else {
                panic!("the Clock's record");
            };
            if values.contains("(value \"Clock\" \"B4\" 1)") {
                beats.push(frame);
            }
        }
        assert_eq!(beats, [3, 7]);
        // A person's edit of the cell lands, a value or a formula; the three
        // cells above stay the host's, a formula there refused as before; and a
        // fifth row is outside the layout, at the load and at a write.
        assert_eq!(c.write("(cell \"Clock\" \"B4\" 0)"), Ok(1));
        // The grid may write the beat too, a derived write into the value the
        // cell holds, where the three cells above refuse one (section 3.9); and
        // into a formula there it is refused as into any formula.
        assert_eq!(c.write("(derived \"Clock\" \"B4\" 1)"), Ok(1));
        let r = c
            .write("(derived \"Clock\" \"B3\" 7)")
            .expect_err("the seed takes no derived write");
        assert_eq!(r.refusal.id, "cart-write-derived");
        assert_eq!(c.write("(formula \"Clock\" \"B4\" \"=1\")"), Ok(1));
        let r = c
            .write("(derived \"Clock\" \"B4\" 1)")
            .expect_err("a derived write lands in no formula");
        assert_eq!(r.refusal.id, "grid-write-derived");
        let r = c
            .write("(formula \"Clock\" \"B3\" \"=1\")")
            .expect_err("the seed is the host's");
        assert_eq!(r.refusal.id, "cart-device-cell-formula");
        let r = c
            .write("(cell \"Clock\" \"B5\" 1)")
            .expect_err("outside the layout");
        assert_eq!(r.refusal.id, "cart-device-cell-outside");
        assert!(r.refusal.text.contains("Clock!A1:B4"), "{}", r.refusal.text);
        let past = text_of(load(&format!(
            "{thirteen}{beat}(cell \"Clock\" \"A5\" \"bar\")\n"
        )));
        assert!(
            past.starts_with("cart-device-cell-outside")
                && past.contains("Clock!A5")
                && past.contains("Clock!A1:B4"),
            "{past}"
        );
    }

    /// Version 4's two rows (`ENGINE.18`, decision 1): the Input sheet's
    /// nineteenth, the sheet shown, and the Camera's third, the sheet the game
    /// shows, are a (spec 4) cartridge's alone. A cartridge written to 1 to 3
    /// is refused them where version 3 refused them, its layouts named as
    /// before, and makes and describes the Input sheet of eighteen rows.
    #[test]
    fn version_four_s_rows_are_a_version_four_cartridge_s_alone() {
        let three = small(30).replacen("(spec 2)", "(spec 3)", 1);
        let four = small(30).replacen("(spec 2)", "(spec 4)", 1);
        let camera = "(cell \"Camera\" \"A1\" \"row\")\n(cell \"Camera\" \"B1\" 1)\n\
                      (cell \"Camera\" \"A2\" \"column\")\n(cell \"Camera\" \"B2\" 1)\n\
                      (cell \"Camera\" \"A3\" \"sheet\")\n(cell \"Camera\" \"B3\" \"Seed\")\n";
        let refused = text_of(load(&format!("{three}{camera}")));
        assert!(
            refused.starts_with("cart-device-cell-outside")
                && refused.contains("Camera!A3")
                && refused.contains("Camera!A1:B2"),
            "{refused}"
        );
        let c = load(&format!("{four}{camera}")).expect("a (spec 4) Camera of three rows loads");
        assert_eq!(
            cell_text(&c, "Camera", "B3"),
            "(cell \"Camera\" \"B3\" \"Seed\")"
        );
        let d = c.describe();
        assert!(d.contains("(device \"Input\" \"A1:E19\" input)\n"), "{d}");
        assert!(d.contains("(device \"Camera\" \"A1:B3\" effect)\n"), "{d}");
        // The engine's own Input sheet: nineteen rows at version 4, eighteen before.
        let mut c = load(&four).expect("loads");
        assert_eq!(
            cell_text(&c, "Input", "A19"),
            "(cell \"Input\" \"A19\" \"sheet\")"
        );
        assert_eq!(
            cell_text(&c, "Input", "B19"),
            "(cell \"Input\" \"B19\" \"\")"
        );
        let mut old = load(&three).expect("loads");
        assert!(
            cell_text(&old, "Input", "A19").is_empty(),
            "no nineteenth row"
        );
        assert!(old
            .describe()
            .contains("(device \"Input\" \"A1:E18\" input)\n"));
        // The host's write of the sheet shown lands at 4 and is refused before;
        // a formula there and a derived row are refused at 4, a cell the host writes.
        let sheet_row = "(cell \"Input\" \"B19\" \"Seed\")";
        assert_eq!(c.write(sheet_row).expect("lands"), 1);
        let r = old
            .write(sheet_row)
            .expect_err("outside version 3's layout");
        assert_eq!(r.refusal.id, "cart-device-cell-outside");
        assert!(
            r.refusal.text.contains("Input!A11:B18"),
            "{}",
            r.refusal.text
        );
        let r = c
            .write("(formula \"Input\" \"B19\" \"=Seed!B2\")")
            .expect_err("a host cell");
        assert_eq!(r.refusal.id, "cart-device-cell-formula");
        assert!(
            r.refusal.text.contains("Input!B11:B19"),
            "{}",
            r.refusal.text
        );
        let r = c
            .write("(derived \"Input\" \"B19\" \"Seed\")")
            .expect_err("no derived write into the Input sheet");
        assert_eq!(r.refusal.id, "cart-write-derived");
        assert!(
            r.refusal.text.contains("Input!A1:E19"),
            "{}",
            r.refusal.text
        );
    }

    /// Version 11's two rows (`ENGINE.55`): the Camera's fourth and fifth, the
    /// row and the column of the cell a game asks a page to keep in view, are a
    /// (spec 11) cartridge's alone, each a value or a formula, the host's to
    /// read. A cartridge written to 4 to 10 is refused them where version 10
    /// refused them, its layout named as before, and describes a Camera of
    /// three rows; at 11 a sixth row is outside the layout, and a person's
    /// edit of the two cells lands as an edit of the other three does.
    #[test]
    fn version_eleven_s_rows_are_a_version_eleven_cartridge_s_alone() {
        let ten = small(30).replacen("(spec 2)", "(spec 10)", 1);
        let eleven = small(30).replacen("(spec 2)", "(spec 11)", 1);
        let three = "(cell \"Camera\" \"A1\" \"row\")\n(cell \"Camera\" \"B1\" 1)\n\
                     (cell \"Camera\" \"A2\" \"column\")\n(cell \"Camera\" \"B2\" 1)\n\
                     (cell \"Camera\" \"A3\" \"sheet\")\n(cell \"Camera\" \"B3\" \"Seed\")\n";
        let cell = "(cell \"Camera\" \"A4\" \"follow-row\")\n\
                    (formula \"Camera\" \"B4\" \"=2+Seed!$B$2\")\n\
                    (cell \"Camera\" \"A5\" \"follow-column\")\n(cell \"Camera\" \"B5\" 3)\n";
        let refused = text_of(load(&format!("{ten}{three}{cell}")));
        assert!(
            refused.starts_with("cart-device-cell-outside")
                && refused.contains("Camera!A4")
                && refused.contains("Camera!A1:B3"),
            "{refused}"
        );
        let old = load(&format!("{ten}{three}")).expect("a (spec 10) Camera of three rows loads");
        assert!(
            old.describe()
                .contains("(device \"Camera\" \"A1:B3\" effect)\n"),
            "{}",
            old.describe()
        );
        let mut c =
            load(&format!("{eleven}{three}{cell}")).expect("a (spec 11) Camera of five rows loads");
        assert!(
            c.describe()
                .contains("(device \"Camera\" \"A1:B5\" effect)\n"),
            "{}",
            c.describe()
        );
        assert_eq!(cell_text(&c, "Camera", "B5"), "(cell \"Camera\" \"B5\" 3)");
        // The row is a formula's value after a step, as any cell of the Camera is.
        assert!(c.step(0).done, "the step");
        let Ok(Viewed::Text(values)) = c.view("values", "Camera", Some("B4:B5")) else {
            panic!("the Camera's record");
        };
        assert!(
            values.contains("(value \"Camera\" \"B4\" ")
                && values.contains("(cell \"Camera\" \"B5\" 3)"),
            "{values}"
        );
        // A person's edit of the two cells lands; a sixth row is outside the layout,
        // at the load and at a write, the five rows named.
        assert_eq!(c.write("(cell \"Camera\" \"B5\" 7)"), Ok(1));
        let past = text_of(load(&format!(
            "{eleven}{three}{cell}(cell \"Camera\" \"A6\" \"margin\")\n"
        )));
        assert!(
            past.starts_with("cart-device-cell-outside")
                && past.contains("Camera!A6")
                && past.contains("Camera!A1:B5"),
            "{past}"
        );
        let r = c
            .write("(cell \"Camera\" \"B6\" 1)")
            .expect_err("outside the layout");
        assert_eq!(r.refusal.id, "cart-device-cell-outside");
        assert!(
            r.refusal.text.contains("Camera!A1:B5"),
            "{}",
            r.refusal.text
        );
        // The two rows without the third: the fourth and fifth alone load too.
        assert_eq!(id_of(load(&format!("{eleven}{cell}"))), "loaded");
    }

    /// Version 12's two sheets (`CART.5`'s third slice, the patch as a sheet): the
    /// Nodes sheet, held to `A1:H129`, and the Cables sheet, held to `A1:C257`,
    /// devices of a (spec 12) cartridge alone, described after the others, each cell
    /// a value or a formula, the host's to read. A cartridge written to 1 to 11 may
    /// hold sheets of those names of its own, any cell of them, never described as
    /// devices.
    #[test]
    fn version_twelve_s_sheets_are_a_version_twelve_cartridge_s_alone() {
        let eleven = small(30).replacen("(spec 2)", "(spec 11)", 1);
        let twelve = small(30).replacen("(spec 2)", "(spec 12)", 1);
        let graph = "(cell \"Nodes\" \"A1\" \"node\")\n(cell \"Nodes\" \"B1\" \"kind\")\n\
                     (cell \"Nodes\" \"A2\" \"tone\")\n(cell \"Nodes\" \"B2\" \"lowpass\")\n\
                     (formula \"Nodes\" \"C2\" \"=60+Seed!$B$2\")\n(cell \"Nodes\" \"D2\" 4)\n\
                     (cell \"Nodes\" \"A129\" \"last\")\n(cell \"Nodes\" \"H129\" 0.5)\n\
                     (cell \"Cables\" \"A1\" \"from\")\n(cell \"Cables\" \"B1\" \"to\")\n\
                     (cell \"Cables\" \"A2\" 1)\n(cell \"Cables\" \"B2\" \"tone\")\n\
                     (cell \"Cables\" \"A3\" \"tone\")\n(cell \"Cables\" \"B3\" \"out\")\n\
                     (cell \"Cables\" \"C257\" 0.25)\n";
        // At 11 the two sheets are the cartridge's own: a cell anywhere, no device.
        let own = load(&format!(
            "{eleven}{graph}(cell \"Nodes\" \"Z500\" 1)\n(cell \"Cables\" \"D1\" 1)\n"
        ))
        .expect("at version 11 the sheets are the cartridge's own");
        let d = own.describe();
        assert!(
            !d.contains("(device \"Nodes\"") && !d.contains("(device \"Cables\""),
            "{d}"
        );
        let mut c = load(&format!("{twelve}{graph}")).expect("a (spec 12) graph loads");
        let d = c.describe();
        assert!(d.contains("(device \"Nodes\" \"A1:H129\" effect)\n"), "{d}");
        assert!(
            d.contains("(device \"Cables\" \"A1:C257\" effect)\n"),
            "{d}"
        );
        assert!(
            d.find("(device \"Audio\"")
                .map_or(true, |a| a < d.find("(device \"Nodes\"").unwrap()),
            "{d}"
        );
        // A parameter is a formula's value after a step, as any cell of a device is.
        assert!(c.step(0).done, "the step");
        let Ok(Viewed::Text(values)) = c.view("values", "Nodes", Some("A2:D2")) else {
            panic!("the Nodes sheet's record");
        };
        assert!(
            values.contains("(value \"Nodes\" \"C2\" ")
                && values.contains("(cell \"Nodes\" \"D2\" 4)"),
            "{values}"
        );
        // A person's edit lands; a cell past either layout is refused at the load and at a
        // write, the layout named.
        assert_eq!(c.write("(cell \"Cables\" \"C2\" 0.5)"), Ok(1));
        for (row, cell, layout) in [
            ("(cell \"Nodes\" \"I2\" 1)\n", "Nodes!I2", "Nodes!A1:H129"),
            (
                "(cell \"Nodes\" \"A130\" \"more\")\n",
                "Nodes!A130",
                "Nodes!A1:H129",
            ),
            (
                "(cell \"Cables\" \"D2\" 1)\n",
                "Cables!D2",
                "Cables!A1:C257",
            ),
            (
                "(cell \"Cables\" \"A258\" 1)\n",
                "Cables!A258",
                "Cables!A1:C257",
            ),
        ] {
            let past = text_of(load(&format!("{twelve}{graph}{row}")));
            assert!(
                past.starts_with("cart-device-cell-outside")
                    && past.contains(cell)
                    && past.contains(layout),
                "{past}"
            );
            let r = c.write(row.trim_end()).expect_err("outside the layout");
            assert_eq!(r.refusal.id, "cart-device-cell-outside");
            assert!(r.refusal.text.contains(layout), "{}", r.refusal.text);
        }
    }

    /// Version 5's sheet and row (`ENGINE.25`, decision 6): the Commands sheet a
    /// device, held to `A1:D101` and described after the others, and the Input
    /// sheet's twentieth row, the command that runs, a (spec 5) cartridge's alone.
    /// A cartridge written to 1 to 4 may hold a sheet named Commands of its own,
    /// any cell of it, never described as a device, and is refused the twentieth
    /// row where version 4 refused it.
    #[test]
    fn version_five_s_sheet_and_row_are_a_version_five_cartridge_s_alone() {
        let four = small(30).replacen("(spec 2)", "(spec 4)", 1);
        let five = small(30).replacen("(spec 2)", "(spec 5)", 1);
        let commands = "(cell \"Commands\" \"A1\" \"name\")\n(cell \"Commands\" \"B1\" \"words\")\n\
                        (cell \"Commands\" \"A2\" \"count-up\")\n(cell \"Commands\" \"B2\" \"add one\")\n\
                        (formula \"Commands\" \"C2\" \"=Input!$B$19=\\\"Screen\\\"\")\n\
                        (cell \"Commands\" \"D2\" \"KeyU\")\n";
        let outside = "(cell \"Commands\" \"E2\" 1)\n";
        // At 4 a sheet named Commands is the cartridge's own: any cell loads, and
        // describe names no such device.
        let mut own = load(&format!("{four}{commands}{outside}"))
            .expect("a version 4 cartridge's own Commands sheet loads");
        assert!(
            !own.describe().contains("(device \"Commands\""),
            "{}",
            own.describe()
        );
        assert_eq!(own.write("(cell \"Commands\" \"E5\" 1)"), Ok(1));
        // At 5 it is the device, held to its layout and described after the others.
        let refused = text_of(load(&format!("{five}{commands}{outside}")));
        assert!(
            refused.starts_with("cart-device-cell-outside")
                && refused.contains("Commands!E2")
                && refused.contains("Commands!A1:D101"),
            "{refused}"
        );
        let past = text_of(load(&format!(
            "{five}{commands}(cell \"Commands\" \"A102\" \"too-many\")\n"
        )));
        assert!(
            past.starts_with("cart-device-cell-outside") && past.contains("Commands!A102"),
            "{past}"
        );
        let mut c = load(&format!("{five}{commands}")).expect("a (spec 5) Commands sheet loads");
        let d = c.describe();
        assert!(
            d.contains(
                "(device \"Screen\" \"A1:L10\" effect)\n(device \"Palette\" \"A1:C16\" effect)\n\
                 (device \"Input\" \"A1:E20\" input)\n(device \"Clock\" \"A1:B3\" input)\n\
                 (device \"File\" \"A1:B3\" effect)\n(device \"Commands\" \"A1:D101\" effect)\n(budget "
            ),
            "{d}"
        );
        // The engine's own Input sheet: twenty rows at 5, nineteen at 4.
        assert_eq!(
            cell_text(&c, "Input", "A20"),
            "(cell \"Input\" \"A20\" \"command\")"
        );
        assert_eq!(
            cell_text(&c, "Input", "B20"),
            "(cell \"Input\" \"B20\" \"\")"
        );
        assert_eq!(
            cell_text(&c, "Input", "A19"),
            "(cell \"Input\" \"A19\" \"sheet\")"
        );
        let mut old = load(&four).expect("loads");
        assert!(
            cell_text(&old, "Input", "A20").is_empty(),
            "no twentieth row at 4"
        );
        assert!(old
            .describe()
            .contains("(device \"Input\" \"A1:E19\" input)\n"));
        // The host's write of a command lands at 5 and is refused at 4; a formula
        // there and a derived row are refused at 5, a cell the host writes.
        let command_row = "(cell \"Input\" \"B20\" \"count-up\")";
        assert_eq!(c.write(command_row).expect("lands"), 1);
        let r = old
            .write(command_row)
            .expect_err("outside version 4's layout");
        assert_eq!(r.refusal.id, "cart-device-cell-outside");
        assert!(
            r.refusal.text.contains("Input!A11:B19"),
            "{}",
            r.refusal.text
        );
        let r = c
            .write("(formula \"Input\" \"B20\" \"=1\")")
            .expect_err("a host cell");
        assert_eq!(r.refusal.id, "cart-device-cell-formula");
        assert!(
            r.refusal.text.contains("Input!B11:B20"),
            "{}",
            r.refusal.text
        );
        let r = c
            .write("(derived \"Input\" \"B20\" \"count-up\")")
            .expect_err("no derived write into the Input sheet");
        assert_eq!(r.refusal.id, "cart-write-derived");
        assert!(
            r.refusal.text.contains("Input!A1:E20"),
            "{}",
            r.refusal.text
        );
        // The Commands sheet is the cartridge's to write: a person's edit and a
        // derived write land in its value cells, and a write past its layout is
        // refused.
        assert_eq!(
            c.write("(cell \"Commands\" \"B2\" \"add one to the count\")"),
            Ok(1)
        );
        assert_eq!(c.write("(derived \"Commands\" \"D2\" \"KeyJ\")"), Ok(1));
        let r = c
            .write("(cell \"Commands\" \"E5\" 1)")
            .expect_err("outside the layout");
        assert_eq!(r.refusal.id, "cart-device-cell-outside");
    }

    /// Version 8's column (`ENGINE.39`'s first slice): the Commands sheet's fifth,
    /// `repeats`, inside the layout of a (spec 8) cartridge alone, `A1:E101`, and
    /// outside it below, where version 7's sheet ends at D; the sixth column
    /// outside at 8, and the column the host's to read, a value or a formula.
    #[test]
    fn version_eight_s_column_is_a_version_eight_cartridge_s_alone() {
        let seven = small(30).replacen("(spec 2)", "(spec 7)", 1);
        let eight = small(30).replacen("(spec 2)", "(spec 8)", 1);
        let commands = "(cell \"Commands\" \"A1\" \"name\")\n(cell \"Commands\" \"E1\" \"repeats\")\n\
                        (cell \"Commands\" \"A2\" \"count-up\")\n(cell \"Commands\" \"D2\" \"KeyU\")\n\
                        (cell \"Commands\" \"E2\" true)\n(cell \"Commands\" \"A3\" \"note\")\n\
                        (formula \"Commands\" \"E3\" \"=Input!$B$19=\\\"Screen\\\"\")\n";
        let refused = text_of(load(&format!("{seven}{commands}")));
        assert!(
            refused.starts_with("cart-device-cell-outside")
                && refused.contains("Commands!E1")
                && refused.contains("Commands!A1:D101"),
            "{refused}"
        );
        let mut c = load(&format!("{eight}{commands}")).expect("a (spec 8) Commands sheet loads");
        assert!(
            c.describe()
                .contains("(device \"Commands\" \"A1:E101\" effect)\n"),
            "{}",
            c.describe()
        );
        assert_eq!(c.write("(cell \"Commands\" \"E4\" 0)"), Ok(1));
        let past = text_of(load(&format!(
            "{eight}{commands}(cell \"Commands\" \"F2\" 1)\n"
        )));
        assert!(
            past.starts_with("cart-device-cell-outside")
                && past.contains("Commands!F2")
                && past.contains("Commands!A1:E101"),
            "{past}"
        );
        let r = c
            .write("(cell \"Commands\" \"F5\" 1)")
            .expect_err("outside the layout");
        assert_eq!(r.refusal.id, "cart-device-cell-outside");
    }

    /// The Commands sheet's names (`ENGINE.25`, decision 2): a value of column A
    /// from row 2 that is no command's name, or a name written twice, is refused
    /// at load by name, its cells and its line named. The headers in row 1, an
    /// empty text and a formula's name pass, the formula's being the host's to
    /// judge after each step; and at version 4 the same sheet is the cartridge's
    /// own and loads.
    #[test]
    fn a_command_s_name_is_refused_at_load() {
        let five = small(30).replacen("(spec 2)", "(spec 5)", 1);
        let good = "(cell \"Commands\" \"A1\" \"Name of the command\")\n\
                    (cell \"Commands\" \"A2\" \"count-up\")\n(cell \"Commands\" \"A3\" \"note-2\")\n\
                    (cell \"Commands\" \"A4\" \"\")\n(formula \"Commands\" \"A5\" \"=\\\"Not A Name\\\"\")\n";
        assert_eq!(id_of(load(&format!("{five}{good}"))), "loaded");
        let lines = five.lines().count() + good.lines().count();
        for (row, want) in [
            (
                "(cell \"Commands\" \"A6\" \"Buy 1\")",
                "The Commands sheet's A6 holds \"Buy 1\", which is no command's name",
            ),
            (
                "(cell \"Commands\" \"A6\" 5)",
                "The Commands sheet's A6 holds 5, which is no command's name",
            ),
            (
                "(cell \"Commands\" \"A6\" true)",
                "The Commands sheet's A6 holds true, which is no command's name",
            ),
            (
                "(cell \"Commands\" \"A6\" \"note-2\")",
                "The Commands sheet's A6 names note-2, as its A3 does",
            ),
        ] {
            let r = load(&format!("{five}{good}{row}\n")).expect_err(row);
            assert_eq!(
                r.refusal.id, "cart-command-invalid",
                "{row}: {}",
                r.refusal.text
            );
            assert!(
                r.refusal.text.starts_with(want),
                "{row}: {}",
                r.refusal.text
            );
            assert_eq!(r.line as usize, lines + 1, "{row}: the refused row's line");
        }
        // At version 4 the sheet is the cartridge's own, whatever its names.
        let four = five.replacen("(spec 5)", "(spec 4)", 1);
        assert_eq!(
            id_of(load(&format!(
                "{four}{good}(cell \"Commands\" \"A6\" \"Buy 1\")\n"
            ))),
            "loaded"
        );
    }

    // ---- CART.12: version 6, an act settled ----

    /// Version 6's settle card (`CART.12`): a grid at rate 0 whose act, a press
    /// of the left button or the command `spill` standing on a cell of row 2,
    /// spills a cell a frame both ways along B2:K2 from that cell, the
    /// language's flood; row 3 reads the Clock, the press and the command.
    fn settle_card(k: u32) -> String {
        format!(
            "(cartridge \"spill\"\n  (spec 6)\n  (title \"Spill\")\n  (rate 0)\n  (screen grid 12 3)\n  (seed 1)\n  (settle {k}))\n\
             (sheet \"Screen\" visible)\n(sheet \"Seed\" visible)\n(cell \"Seed\" \"A1\" 0)\n\
             (formula \"Screen\" \"B2:K2\" \"=IF(AND(OR(Input!$B$13=1,Input!$B$20=\\\"spill\\\"),Input!$B$12=ROW(),Input!$B$11=COLUMN()),1,IF(OR(Screen.last!A2=1,Screen.last!C2=1),1,Screen.last!B2))\")\n\
             (formula \"Screen\" \"A3\" \"=Clock!$B$1\")\n(formula \"Screen\" \"B3\" \"=Input!$B$13\")\n(formula \"Screen\" \"C3\" \"=Input!$B$20\")\n"
        )
    }

    /// A cell's value as the record spells it, the last field of its row.
    fn spelled(c: &Cartridge, sheet: &str, addr: &str) -> String {
        let row = cell_text(c, sheet, addr);
        row.trim_end_matches(')')
            .rsplit(' ')
            .next()
            .unwrap_or("")
            .to_string()
    }

    /// The spill row, B2:K2, as ten digits.
    fn spill(c: &Cartridge) -> String {
        (2..=11u32)
            .map(|col| spelled(c, "Screen", &address(2, col)))
            .collect()
    }

    /// Steps to the end of a frame, whatever the budget; its answer.
    fn frame(c: &mut Cartridge, budget: usize) -> String {
        loop {
            let s = c.step(budget);
            if s.done {
                return c.step_row(&s);
            }
        }
    }

    /// Version 6's directive (`CART.12`, decisions 57 and 66): `(settle K)` a
    /// (spec 6) cartridge's alone, at rate 0 alone, K from 1 to 65536; read
    /// into the manifest and printed by describe among the directives.
    #[test]
    fn version_six_s_settle_is_a_version_six_cartridge_s_at_rate_zero_alone() {
        let good = settle_card(64);
        let c = load(&good).expect("a (spec 6) cartridge settling at rate 0 loads");
        assert_eq!(c.manifest().settle, Some(64));
        assert!(c.describe().contains("(settle 64)\n"), "{}", c.describe());
        assert_eq!(c.settle(), Settle::Settled);
        for (from, to, want) in [
            ("(settle 64)", "(settle 0)", "where (settle ...)"),
            ("(settle 64)", "(settle 65537)", "where (settle ...)"),
            ("(settle 64)", "(settle many)", "where (settle ...)"),
            ("(settle 64)", "(settle 1 2)", "where (settle ...)"),
            (
                "(settle 64)",
                "(settle 64) (settle 64)",
                "gives (settle ...) twice",
            ),
            (
                "(spec 6)",
                "(spec 5)",
                "a directive of version 6's, where the cartridge says (spec 5)",
            ),
            (
                "(rate 0)",
                "(rate 30)",
                "a cartridge settles at (rate 0) alone",
            ),
        ] {
            let text = text_of(load(&good.replacen(from, to, 1)));
            assert!(
                text.starts_with("cart-manifest-invalid") && text.contains(want),
                "{from} -> {to}: {text}"
            );
        }
        assert_eq!(
            id_of(load(&good.replacen("(settle 64)", "(settle 65536)", 1))),
            "loaded"
        );
        // A (spec 6) cartridge without it steps once an act, as before.
        let once = load(&good.replacen("\n  (settle 64)", "", 1)).expect("loads");
        assert_eq!(once.manifest().settle, None);
        // A settling cartridge keeps its rate at 0: a rate written above it is
        // refused, 0 written is taken.
        let mut c = load(&good).expect("loads");
        let r = c
            .write("(cell \"Clock\" \"B2\" 30)")
            .expect_err("a rate above 0");
        assert_eq!(r.refusal.id, "cart-write-clock");
        assert!(r.refusal.text.contains("settles"), "{}", r.refusal.text);
        assert_eq!(c.write("(cell \"Clock\" \"B2\" 0)").expect("0"), 0);
    }

    /// Version 10's directive (`ENGINE.53`): `(autosave watched)` a (spec 10)
    /// cartridge's alone, at a rate above 0 alone, its one word; read into the
    /// manifest and printed by describe among the directives, for a page's
    /// Autosave to keep a run of it a person only watches.
    #[test]
    fn version_ten_s_autosave_is_a_version_ten_cartridge_s_at_a_rate_alone() {
        let good = small(30).replacen("(spec 2)", "(spec 10)", 1).replacen(
            "(seed 1))",
            "(seed 1)\n  (autosave watched))",
            1,
        );
        let c = load(&good).expect("a (spec 10) cartridge at a rate saying it loads");
        assert!(c.manifest().autosave_watched);
        assert!(
            c.describe().contains("(autosave watched)\n"),
            "{}",
            c.describe()
        );
        for (from, to, want) in [
            ("(autosave watched)", "(autosave)", "where (autosave ...)"),
            (
                "(autosave watched)",
                "(autosave acted)",
                "where (autosave ...)",
            ),
            (
                "(autosave watched)",
                "(autosave \"watched\")",
                "where (autosave ...)",
            ),
            (
                "(autosave watched)",
                "(autosave watched watched)",
                "where (autosave ...)",
            ),
            (
                "(autosave watched)",
                "(autosave watched) (autosave watched)",
                "gives (autosave ...) twice",
            ),
            (
                "(spec 10)",
                "(spec 9)",
                "a directive of version 10's, where the cartridge says (spec 9)",
            ),
            (
                "(rate 30)",
                "(rate 0)",
                "with (rate 0): at rate 0 a frame steps at a person's act alone",
            ),
        ] {
            let text = text_of(load(&good.replacen(from, to, 1)));
            assert!(
                text.starts_with("cart-manifest-invalid") && text.contains(want),
                "{from} -> {to}: {text}"
            );
        }
        // A (spec 10) cartridge without it is a run watched as before, and its
        // rows are version 9's: the same cells, described the same past its spec.
        let without = load(&good.replacen("\n  (autosave watched)", "", 1)).expect("loads");
        assert!(!without.manifest().autosave_watched);
        let nine = load(&small(30).replacen("(spec 2)", "(spec 9)", 1)).expect("loads");
        assert_eq!(
            without.describe().replacen("(spec 10)", "(spec 9)", 1),
            nine.describe()
        );
    }

    /// Version 6's other directive (`CART.12`'s hand test): `(bound "<sheet>"
    /// ...)` a (spec 6) cartridge's alone, at any rate, naming each sheet once
    /// and only sheets its rows hold; read into the manifest and printed by
    /// describe among the directives, for the host to draw each to its extent.
    #[test]
    fn version_six_s_bound_names_sheets_a_version_six_cartridge_holds() {
        let good = settle_card(64).replacen(
            "(settle 64))",
            "(settle 64)\n  (bound \"Screen\" \"Seed\"))",
            1,
        );
        let c = load(&good).expect("a (spec 6) cartridge bounding two of its sheets loads");
        assert_eq!(c.manifest().bound, ["Screen", "Seed"]);
        assert!(
            c.describe().contains("(bound \"Screen\" \"Seed\")\n"),
            "{}",
            c.describe()
        );
        let bare = good.replacen("\n  (settle 64)", "", 1);
        for (from, to, want) in [
            (
                "(bound \"Screen\" \"Seed\")",
                "(bound)",
                "where (bound ...) names one sheet or more",
            ),
            (
                "(bound \"Screen\" \"Seed\")",
                "(bound Screen)",
                "where (bound ...) names one sheet or more",
            ),
            (
                "(bound \"Screen\" \"Seed\")",
                "(bound \"Screen\" \"screen\")",
                "where (bound ...) names each sheet once",
            ),
            (
                "(bound \"Screen\" \"Seed\")",
                "(bound \"Screen\") (bound \"Seed\")",
                "gives (bound ...) twice",
            ),
            (
                "(bound \"Screen\" \"Seed\")",
                "(bound \"Board\")",
                "gives (bound \"Board\"), a sheet the cartridge does not hold",
            ),
            (
                "(spec 6)",
                "(spec 5)",
                "a directive of version 6's, where the cartridge says (spec 5)",
            ),
        ] {
            let text = text_of(load(&bare.replacen(from, to, 1)));
            assert!(
                text.starts_with("cart-manifest-invalid") && text.contains(want),
                "{from} -> {to}: {text}"
            );
        }
        // At any rate, and without a settle.
        let fast =
            load(&bare.replacen("(rate 0)", "(rate 30)", 1)).expect("a bound at a rate loads");
        assert_eq!(fast.manifest().bound, ["Screen", "Seed"]);
        // A (spec 6) cartridge without it bounds nothing.
        let none = load(&bare.replacen("\n  (bound \"Screen\" \"Seed\")", "", 1)).expect("loads");
        assert!(none.manifest().bound.is_empty());
    }

    /// Version 6's keyboard sheets (`SPEC.5`): `(game ...)`, `(work ...)` and
    /// `(read ...)`, a (spec 6) cartridge's alone, each naming sheets its rows
    /// hold, once each; game and work a grid's; a work sheet in neither of the
    /// others, and game and read on one sheet a board played and never written
    /// by hand; read into the manifest and printed by describe, for the page to
    /// judge a key and a person's row by the sheet it shows.
    #[test]
    fn version_six_s_keyboard_sheets_name_sheets_a_version_six_grid_holds() {
        let good = settle_card(64).replacen(
            "(settle 64))",
            "(settle 64)\n  (game \"Screen\")\n  (work \"Seed\"))",
            1,
        );
        let c = load(&good).expect("a (spec 6) grid naming a game sheet and a work sheet loads");
        assert_eq!(c.manifest().game, ["Screen"]);
        assert_eq!(c.manifest().work, ["Seed"]);
        assert!(c.manifest().read.is_empty());
        let d = c.describe();
        assert!(
            d.contains("(game \"Screen\")\n") && d.contains("(work \"Seed\")\n"),
            "{d}"
        );
        let board = load(&good.replacen("(work \"Seed\")", "(read \"Screen\" \"Seed\")", 1))
            .expect("game and read on one sheet, a board played and never written by hand, loads");
        assert_eq!(board.manifest().read, ["Screen", "Seed"]);
        let bare = good.replacen("\n  (settle 64)", "", 1);
        for (from, to, want) in [
            ("(game \"Screen\")", "(game)", "where (game ...) names one sheet or more"),
            ("(work \"Seed\")", "(work Seed)", "where (work ...) names one sheet or more"),
            ("(work \"Seed\")", "(read \"Seed\" \"seed\")", "where (read ...) names each sheet once"),
            ("(work \"Seed\")", "(work \"Seed\")\n  (work \"Screen\")", "gives (work ...) twice"),
            (
                "(work \"Seed\")",
                "(work \"screen\")",
                "names \"screen\" in (work \"screen\") and in (game \"Screen\"): a work sheet's keys are a person's",
            ),
            (
                "(work \"Seed\")",
                "(work \"Seed\")\n  (read \"Seed\")",
                "names \"Seed\" in (work \"Seed\") and in (read \"Seed\")",
            ),
            (
                "(work \"Seed\")",
                "(read \"Board\")",
                "gives (read \"Board\"), naming \"Board\", a sheet the cartridge does not hold",
            ),
            ("(spec 6)", "(spec 5)", "a directive of version 6's, where the cartridge says (spec 5)"),
        ] {
            let text = text_of(load(&bare.replacen(from, to, 1)));
            assert!(
                text.starts_with("cart-manifest-invalid") && text.contains(want),
                "{from} -> {to}: {text}"
            );
        }
        // A plane's keys are its canvas's: game and work refused there, read kept.
        let plane = "(cartridge \"p\"\n  (spec 6)\n  (title \"P\")\n  (rate 0)\n  (screen plane 8 8)\n  (seed 1)\n  (game \"Screen\"))\n";
        let text = text_of(load(plane));
        assert!(
            text.contains(
                "gives (game \"Screen\") in plane mode: a plane cartridge's keys are its canvas's"
            ),
            "{text}"
        );
        // At any rate, and without a settle; and a (spec 6) cartridge naming none keeps today's rule.
        let fast = load(&bare.replacen("(rate 0)", "(rate 30)", 1))
            .expect("keyboard sheets at a rate load");
        assert_eq!(fast.manifest().game, ["Screen"]);
        let none =
            load(&bare.replacen("\n  (game \"Screen\")\n  (work \"Seed\")", "", 1)).expect("loads");
        assert!(
            none.manifest().game.is_empty()
                && none.manifest().work.is_empty()
                && none.manifest().read.is_empty()
        );
    }

    /// An act settles (`CART.12`, decisions 57 to 60; section 5): the load's
    /// first step and its settle, then a press standing on E2 spilled both
    /// ways along the row a cell a frame, each done frame answering
    /// `settling` until a frame that changed nothing with no write before it,
    /// the Clock counting acts, the press released before the first settle
    /// step, and a step after a `settling` answer a settle step.
    #[test]
    fn an_act_settles_to_the_language_s_fixed_point() {
        let mut c = load(&settle_card(64)).expect("loads");
        // the load's act, frame 1, every formula's first value, and its proof
        assert_eq!(frame(&mut c, 0), "(step 1 13 13 done settling)");
        assert_eq!(frame(&mut c, 0), "(step 2 13 13 done)");
        assert_eq!(c.settle(), Settle::Settled);
        assert_eq!(
            spelled(&c, "Screen", "A3"),
            "1",
            "the load is the first act"
        );
        assert_eq!(spill(&c), "0000000000");
        // a press of the left button standing on E2, as the host writes it
        c.write("(cell \"Input\" \"B11\" 5)\n(cell \"Input\" \"B12\" 2)\n(cell \"Input\" \"B13\" 1)\n(cell \"Input\" \"B19\" \"Screen\")")
            .expect("the act's rows");
        let mut rows = Vec::new();
        let mut spills = Vec::new();
        let mut presses = Vec::new();
        loop {
            rows.push(frame(&mut c, 0));
            spills.push(spill(&c));
            presses.push(spelled(&c, "Screen", "B3"));
            assert_eq!(
                spelled(&c, "Screen", "A3"),
                "2",
                "the Clock counts acts and stands while one settles"
            );
            if c.settle() != Settle::Settling {
                break;
            }
        }
        assert_eq!(c.settle(), Settle::Settled);
        assert_eq!(
            spills,
            [
                "0001000000",
                "0011100000",
                "0111110000",
                "1111111000",
                "1111111100",
                "1111111110",
                "1111111111",
                "1111111111"
            ],
            "a cell a frame both ways, and a frame that proves nothing moved"
        );
        assert_eq!(
            rows.first().map(String::as_str),
            Some("(step 3 13 13 done settling)")
        );
        assert_eq!(
            rows.last().map(String::as_str),
            Some("(step 10 13 13 done)")
        );
        assert_eq!(
            presses,
            ["1", "0", "0", "0", "0", "0", "0", "0"],
            "the press holds for the act's frame alone, released before the first settle step"
        );
        assert_eq!(spelled(&c, "Input", "B11"), "5", "the place stays");
        // the next act numbers the Clock again
        c.write("(cell \"Seed\" \"A1\" 1)").expect("an edit");
        frame(&mut c, 0);
        assert_eq!(spelled(&c, "Screen", "A3"), "3");
    }

    /// A settle stepped under any budget is the same frames (section 6, rule
    /// 6): the act's frame and every settle step yield across calls, and each
    /// done frame answers its word once.
    #[test]
    fn a_settle_under_a_budget_is_the_same_settle() {
        let mut whole = load(&settle_card(64)).expect("loads");
        let mut chunked = load(&settle_card(64)).expect("loads");
        let act = "(cell \"Input\" \"B11\" 9)\n(cell \"Input\" \"B12\" 2)\n(cell \"Input\" \"B20\" \"spill\")";
        for c in [&mut whole, &mut chunked] {
            while c.settle() == Settle::Settling || c.machine().frame() == 0 {
                frame(c, 0);
            }
            c.write(act).expect("a command standing on I2");
        }
        loop {
            let a = frame(&mut whole, 0);
            let b = frame(&mut chunked, 1);
            assert_eq!(a, b, "the same frame and the same word");
            assert_eq!(spill(&whole), spill(&chunked));
            if whole.settle() != Settle::Settling {
                break;
            }
        }
        assert_eq!(spill(&whole), "1111111111");
        assert_eq!(
            spelled(&whole, "Input", "B20"),
            "\"\"",
            "the command released"
        );
    }

    /// The act's own frame never ends a settle (`KERNEL.48`'s condition): a
    /// formula reading a written cell's twin sees the act a frame later, so the
    /// act's frame changes nothing and the settle goes on; and a write before a
    /// frame keeps the settle going a frame more.
    #[test]
    fn a_write_before_a_frame_keeps_a_settle_going() {
        let text = "(cartridge \"twin\"\n  (spec 6)\n  (title \"Twin\")\n  (rate 0)\n  (screen grid 4 2)\n  (seed 1)\n  (settle 8))\n\
                    (sheet \"Screen\" visible)\n(sheet \"Seed\" visible)\n(cell \"Seed\" \"A1\" 0)\n(cell \"Seed\" \"B9\" 0)\n\
                    (formula \"Screen\" \"A1\" \"=Seed.last!A1\")\n";
        let mut c = load(text).expect("loads");
        frame(&mut c, 0);
        frame(&mut c, 0);
        assert_eq!(c.settle(), Settle::Settled);
        c.write("(cell \"Seed\" \"A1\" 7)").expect("an edit");
        assert_eq!(frame(&mut c, 0), "(step 3 1 1 done settling)");
        assert_eq!(
            c.machine().changed(),
            0,
            "the act's own frame changed nothing"
        );
        assert_eq!(spelled(&c, "Screen", "A1"), "0");
        assert_eq!(frame(&mut c, 0), "(step 4 1 1 done settling)");
        assert_eq!(
            spelled(&c, "Screen", "A1"),
            "7",
            "a frame later, through the twin"
        );
        // a write before the frame that would have ended the settle
        c.write("(cell \"Seed\" \"B9\" 1)")
            .expect("a write nothing reads");
        assert_eq!(frame(&mut c, 0), "(step 5 1 1 done settling)");
        assert_eq!(frame(&mut c, 0), "(step 6 1 1 done)");
        assert_eq!(
            spelled(&c, "Clock", "B1"),
            "2",
            "two acts, the load's and the edit's"
        );
    }

    /// K settle steps and no more (`CART.12`, decision 57): a spill longer than
    /// K answers `unsettled` at the Kth settle step, and the next step is an
    /// act's, the Clock numbered.
    #[test]
    fn a_settle_stops_at_k_unsettled() {
        let mut c = load(&settle_card(3)).expect("loads");
        frame(&mut c, 0);
        frame(&mut c, 0);
        c.write(
            "(cell \"Input\" \"B11\" 2)\n(cell \"Input\" \"B12\" 2)\n(cell \"Input\" \"B13\" 1)",
        )
        .expect("a press on B2");
        let rows: Vec<String> = (0..4).map(|_| frame(&mut c, 0)).collect();
        assert_eq!(
            rows,
            [
                "(step 3 13 13 done settling)",
                "(step 4 13 13 done settling)",
                "(step 5 13 13 done settling)",
                "(step 6 13 13 done unsettled)"
            ]
        );
        assert_eq!(c.settle(), Settle::Unsettled);
        assert_eq!(spill(&c), "1111000000", "three settle steps' spill");
        frame(&mut c, 0);
        assert_eq!(
            spelled(&c, "Screen", "A3"),
            "3",
            "the step after unsettled begins an act"
        );
    }

    /// A cartridge that does not settle answers as before, its Clock the frame.
    #[test]
    fn a_cartridge_that_does_not_settle_answers_as_before() {
        let mut c = load(&settle_card(64).replacen("\n  (settle 64)", "", 1)).expect("loads");
        assert_eq!(frame(&mut c, 0), "(step 1 13 13 done)");
        c.write(
            "(cell \"Input\" \"B11\" 5)\n(cell \"Input\" \"B12\" 2)\n(cell \"Input\" \"B13\" 1)",
        )
        .expect("a press");
        assert_eq!(frame(&mut c, 0), "(step 2 13 13 done)");
        assert_eq!(frame(&mut c, 0), "(step 3 13 13 done)");
        assert_eq!(spelled(&c, "Screen", "A3"), "3");
        assert_eq!(
            spelled(&c, "Input", "B13"),
            "1",
            "no release without a settle"
        );
        assert_eq!(c.settle(), Settle::Settled);
    }

    #[test]
    fn a_source_is_refused_before_its_manifest() {
        // A source opening on its include, as Appendix C's patch does, and
        // one defining its own macro after the manifest: the pass's to
        // expand, never the load's, each refused at the line of the form.
        let good = small(30);
        let opens = format!("(include \"../common.vla\")\n{good}");
        let r = load(&opens).expect_err("a source is refused");
        assert_eq!(r.refusal.id, "cart-source-unexpanded");
        assert_eq!(r.line, 1);
        assert!(
            r.refusal.text.contains("(include ...)"),
            "{}",
            r.refusal.text
        );
        let defines = format!("{good}(DEFMACRO (one a) (cell \"Screen\" a 1))\n");
        let r = load(&defines).expect_err("a source is refused");
        assert_eq!(r.refusal.id, "cart-source-unexpanded");
        assert!(
            r.refusal.text.contains("(defmacro ...)"),
            "{}",
            r.refusal.text
        );
        assert_eq!(r.line as usize, good.lines().count() + 1);
        // What the pass writes from a source is a cartridge, and loads.
        let source = format!("(defmacro (one a) (cell \"Screen\" a 1))\n{good}(one \"A1\")\n");
        let e = crate::pass::expand(&source, "small.source.vla", &[]).expect("expands");
        assert_eq!(id_of(load(&e.text)), "loaded");
    }

    #[test]
    fn the_device_checks_refuse_at_load() {
        let good = small(30);
        let cases: [(&str, &str, &str); 9] = [
            (
                "cart-screen-outside",
                "(cell \"Screen\" \"M1\" 1)\n",
                "Screen!M1",
            ),
            (
                "cart-device-cell-outside",
                "(cell \"Clock\" \"C1\" 1)\n",
                "Clock!C1",
            ),
            (
                "cart-device-cell-outside",
                "(cell \"Input\" \"C11\" 1)\n",
                "Input!C11",
            ),
            (
                "cart-device-cell-formula",
                "(formula \"Clock\" \"B1\" \"=1\")\n",
                "Clock!B1",
            ),
            (
                "cart-device-cell-formula",
                "(formula \"Input\" \"B5\" \"=1\")\n",
                "Input!B5",
            ),
            (
                "cart-formula-volatile",
                "(formula \"Seed\" \"A1\" \"=RAND()\")\n",
                "RAND",
            ),
            (
                "cart-formula-volatile",
                "(formula \"Seed\" \"A1\" \"=1+now()\")\n",
                "NOW",
            ),
            (
                "cart-device-cell-outside",
                "(cell \"Palette\" \"C1\" \"dead\")\n(cell \"Palette\" \"A17\" 16)\n",
                "Palette!A17",
            ),
            ("loaded", "(cell \"Screen\" \"L10\" 1)\n", ""),
        ];
        for (want, row, named) in cases {
            let text = text_of(load(&format!("{good}{row}")));
            assert!(text.starts_with(want), "{row}: {text}");
            assert!(text.contains(named), "{row}: {text}");
        }
        // The Palette: an index out of order, a color that is no color, a
        // formula allowed, and a plane cartridge with no Palette at all.
        let swapped = good.replacen(
            "(cell \"Palette\" \"A5\" 4)",
            "(cell \"Palette\" \"A5\" 7)",
            1,
        );
        let text = text_of(load(&swapped));
        assert!(
            text.contains("The Palette's A5 holds 7, where the index 4 belongs"),
            "{text}"
        );
        let blue = good.replacen("\"#0000AA\"", "\"blue\"", 1);
        let text = text_of(load(&blue));
        assert!(text.contains("The Palette's B3 holds \"blue\""), "{text}");
        let cycled = good.replacen(
            "(cell \"Palette\" \"B3\" \"#0000AA\")",
            "(formula \"Palette\" \"B3\" \"=\\\"#0000AA\\\"\")",
            1,
        );
        assert_eq!(id_of(load(&cycled)), "loaded");
        let grid = good.replacen("(screen plane 12 10)", "(screen grid 12 10)", 1);
        let bare = grid.replace(&palette(), "");
        assert_eq!(id_of(load(&bare)), "loaded", "grid mode needs no Palette");
        let emptied = good.replace(&palette(), "");
        let text = text_of(load(&emptied));
        assert!(
            text.contains("The Palette's A1 holds nothing, where the index 0 belongs"),
            "{text}"
        );
        let plane_bare = emptied.replace("(sheet \"Palette\" visible)\n", "");
        let text = text_of(load(&plane_bare));
        assert!(text.contains("holds no Palette sheet"), "{text}");
        // A Camera sheet frees the Screen's extent.
        let camera =
            format!("{good}(cell \"Camera\" \"A1\" \"row\")\n(cell \"Screen\" \"M1\" 1)\n");
        assert_eq!(id_of(load(&camera)), "loaded");
        // The line is the row's.
        let r = load(&format!("{good}(cell \"Clock\" \"C1\" 1)\n")).expect_err("refused");
        assert_eq!(r.line as usize, good.lines().count() + 1);
    }

    #[test]
    fn the_engine_makes_its_own_sheets() {
        let text = small(30);
        let c = load(&text).expect("loads");
        assert_eq!(cell_text(&c, "Clock", "B1"), "(cell \"Clock\" \"B1\" 0)");
        assert_eq!(cell_text(&c, "Clock", "B2"), "(cell \"Clock\" \"B2\" 30)");
        assert_eq!(cell_text(&c, "Clock", "B3"), "(cell \"Clock\" \"B3\" 1)");
        assert_eq!(
            cell_text(&c, "Clock", "A3"),
            "(cell \"Clock\" \"A3\" \"seed\")"
        );
        assert_eq!(
            cell_text(&c, "File", "B1"),
            "(cell \"File\" \"B1\" \"small.vla\")"
        );
        assert_eq!(
            cell_text(&c, "File", "B2"),
            format!("(cell \"File\" \"B2\" {})", text.len())
        );
        assert_eq!(
            cell_text(&c, "Input", "A18"),
            "(cell \"Input\" \"A18\" \"code\")"
        );
        assert_eq!(cell_text(&c, "Input", "E10"), "(cell \"Input\" \"E10\" 0)");
        assert_eq!(
            cell_text(&c, "Input", "B17"),
            "(cell \"Input\" \"B17\" \"\")"
        );
        // every sheet's name, its twins' among them, as the machine says it
        let names: Vec<&str> = (0..).map_while(|i| c.machine().sheet_name(i)).collect();
        assert_eq!(
            names,
            [
                "Screen",
                "Palette",
                "Seed",
                "Clock",
                "File",
                "Input",
                "Screen.last",
                "Palette.last",
                "Seed.last",
                "Clock.last",
                "File.last",
                "Input.last"
            ]
        );
        // The cartridge's own Input sheet is left as it wrote it.
        let own = load(&format!("{text}(cell \"Input\" \"A1\" \"jump\")\n")).expect("loads");
        assert_eq!(
            cell_text(&own, "Input", "A1"),
            "(cell \"Input\" \"A1\" \"jump\")"
        );
        assert!(cell_text(&own, "Input", "B1").is_empty(), "no cell made");
        // An Input sheet a row names and no row writes, as a row hiding its tab
        // names it, is filled as the engine fills its own, hidden as the row
        // says, its cells the same count (ENGINE.51).
        let hidden = load(&format!("{text}(sheet \"Input\" hidden)\n")).expect("loads");
        assert_eq!(
            cell_text(&hidden, "Input", "A18"),
            "(cell \"Input\" \"A18\" \"code\")"
        );
        assert_eq!(
            cell_text(&hidden, "Input", "E10"),
            "(cell \"Input\" \"E10\" 0)"
        );
        assert_eq!(
            cell_text(&hidden, "Input", "B17"),
            "(cell \"Input\" \"B17\" \"\")"
        );
        let tabs = match hidden.view("grid", "Clock", Some("A1")) {
            Ok(Viewed::Text(t)) => t,
            other => panic!("the record: {other:?}"),
        };
        assert!(tabs.contains("(sheet \"Input\" hidden)\n"), "{tabs}");
        assert_eq!(hidden.machine().loaded().cells, c.machine().loaded().cells);
        // A seed the host chooses leaves Clock!B3 empty, and describe says so.
        let host = load(&text.replacen("(seed 1)", "(seed host)", 1)).expect("loads");
        assert!(cell_text(&host, "Clock", "B3").is_empty());
        assert!(host.describe().contains("(seed host)\n"));
        // A seed the rows wrote that is no seed is taken out, and out of the count.
        let odd = format!(
            "{}(cell \"Clock\" \"B3\" \"x\")\n",
            text.replacen("(seed 1)", "(seed host)", 1)
        );
        let odd = load(&odd).expect("loads");
        assert!(cell_text(&odd, "Clock", "B3").is_empty());
        assert_eq!(odd.machine().loaded().cells, host.machine().loaded().cells);
        // No name: the cartridge.
        let unnamed = Cartridge::load(&text, "", text.len()).expect("loads");
        assert_eq!(
            cell_text(&unnamed, "File", "B1"),
            "(cell \"File\" \"B1\" \"the cartridge\")"
        );
    }

    /// An `empty` row (`ENGINE.30`'s pin to vla-lang 0.15.0, Frazaro's
    /// `KERNEL.46`), three items, meets the checks a `cell` row meets at the
    /// same place, where the checks once read four items and let it pass: a
    /// Screen cell past the window and a device's cell past its layout
    /// refused, and the Clock's three, a range over them too, refused, an
    /// empty rate or seed being no number in its range; a Screen cell and a
    /// host cell given back land, and an empty row of another shape is the
    /// machine's to refuse.
    #[test]
    fn an_empty_row_meets_the_checks_a_cell_row_meets() {
        let mut c = load(&small(30)).expect("loads");
        let cases: [(&str, &str); 6] = [
            ("(empty \"Clock\" \"B1\")", "cart-write-clock"),
            ("(empty \"Clock\" \"B2\")", "cart-write-clock"),
            ("(empty \"Clock\" \"B3\")", "cart-write-clock"),
            ("(empty \"Clock\" \"A1:B3\")", "cart-write-clock"),
            ("(empty \"Input\" \"F1\")", "cart-device-cell-outside"),
            ("(empty \"Screen\" \"A11\")", "cart-screen-outside"),
        ];
        for (rows, want) in cases {
            let r = c.write(rows).expect_err(rows);
            assert_eq!(r.refusal.id, want, "{rows}: {}", r.refusal.text);
        }
        let seed = c.write("(empty \"Clock\" \"B3\")").expect_err("the seed");
        assert!(
            seed.refusal.text.contains("Clock!B3") && seed.refusal.text.contains("an empty cell"),
            "{}",
            seed.refusal.text
        );
        assert_eq!(c.write("(cell \"Screen\" \"B2\" 1)"), Ok(1));
        assert_eq!(c.write("(empty \"Screen\" \"B2\")"), Ok(1));
        assert_eq!(c.write("(cell \"Input\" \"B5\" 1)"), Ok(1));
        assert_eq!(c.write("(empty \"Input\" \"B5\")"), Ok(1));
        let shaped = c
            .write("(empty \"Screen\" \"B2\" 1)")
            .expect_err("a value after an empty row's target");
        assert!(
            shaped.refusal.id.starts_with("grid-"),
            "{}",
            shaped.refusal.id
        );
    }

    #[test]
    fn the_write_checks_come_before_the_machine() {
        let mut c = load(&small(30)).expect("loads");
        let cases: [(&str, &str); 12] = [
            (
                "(formula \"Clock\" \"B1\" \"=1\")",
                "cart-device-cell-formula",
            ),
            // A word after the value, vla-lang 0.13.0's dynamic, leaves the row the engine's to check.
            (
                "(formula \"Clock\" \"B1\" \"=1\" dynamic)",
                "cart-device-cell-formula",
            ),
            (
                "(formula \"Screen\" \"A11\" \"=1\" dynamic)",
                "cart-screen-outside",
            ),
            ("(derived \"Input\" \"B5\" 1)", "cart-write-derived"),
            ("(derived \"Clock\" \"A1\" 1)", "cart-write-derived"),
            ("(cell \"Input\" \"F1\" 1)", "cart-device-cell-outside"),
            ("(cell \"Screen\" \"A11\" 1)", "cart-screen-outside"),
            ("(cell \"Nowhere\" \"A1\" 1)", "grid-sheet-unknown"),
            ("(cell \"Screen.last\" \"B1\" 1)", "grid-write-last"),
            ("(derived \"Screen\" \"B2\" 1)", "grid-write-derived"),
            ("(color \"Screen\" \"B2\" 1)", "grid-row-unknown"),
            // The machine refuses line 1, the engine line 2: the engine's checks run first.
            (
                "(cell \"Nowhere\" \"A1\" 1)\n(formula \"Clock\" \"B2\" \"=1\")",
                "cart-device-cell-formula",
            ),
        ];
        for (rows, want) in cases {
            let r = c.write(rows).expect_err(rows);
            assert_eq!(r.refusal.id, want, "{rows}: {}", r.refusal.text);
        }
        let derived = c
            .write("(derived \"Input\" \"B5\" 1)")
            .expect_err("refused");
        assert!(
            derived.refusal.text.contains("Input!B5"),
            "{}",
            derived.refusal.text
        );
        // What lands: a person's value into a host cell, a value over a formula,
        // a derived value into a value cell of the cartridge's own sheet.
        assert_eq!(c.write("(cell \"Input\" \"B5\" 1)"), Ok(1));
        assert_eq!(c.write("(cell \"Screen\" \"B2\" 1)"), Ok(1));
        assert_eq!(c.write("(derived \"Seed\" \"B2\" 1)"), Ok(1));
        // A write during a yielded step is the machine's, whatever it holds.
        let s = c.step(10);
        assert!(!s.done);
        let r = c
            .write("(formula \"Clock\" \"B1\" \"=1\")")
            .expect_err("refused");
        assert_eq!(r.refusal.id, "grid-write-during-step");
    }

    /// ENGINE.3, decision 2: a person's write into the Clock. The frame is
    /// refused, the rate and the seed are held to their ranges, a range is
    /// judged cell by cell from the frame, the labels stay a person's, a
    /// refused write changes nothing, and the step's own write of the frame
    /// goes on as before.
    #[test]
    fn the_clock_s_cells_are_held_at_a_write() {
        let mut c = load(&small(30)).expect("loads");
        let refused = [
            ("(cell \"Clock\" \"B1\" 5)", "Clock!B1 is the Clock's frame"),
            ("(cell \"Clock\" \"B2\" 121)", "and 121 is not one"),
            ("(cell \"Clock\" \"B2\" -1)", "and -1 is not one"),
            ("(cell \"Clock\" \"B2\" 2.5)", "and 2.5 is not one"),
            (
                "(cell \"Clock\" \"B2\" \"fast\")",
                "and \"fast\" is not one",
            ),
            ("(cell \"Clock\" \"B2\" true)", "Clock's rate"),
            (
                "(cell \"Clock\" \"B3\" 0)",
                "Clock!B3 holds the Clock's seed",
            ),
            (
                "(cell \"Clock\" \"B3\" 2147483647)",
                "and 2147483647 is not one",
            ),
            ("(cell \"Clock\" \"B3\" \"x\")", "and \"x\" is not one"),
            (
                "(cell \"Clock\" \"B1:B3\" 9)",
                "Clock!B1 is the Clock's frame",
            ),
            (
                "(cell \"clock\" \"A2:B2\" 300)",
                "clock!B2 holds the Clock's rate",
            ),
            (
                "(cell \"Clock\" \"B2\" 10)\n(cell \"Clock\" \"B1\" 2)",
                "Clock!B1 is the Clock's frame",
            ),
        ];
        for (rows, want) in refused {
            let r = c.write(rows).expect_err(rows);
            assert_eq!(
                r.refusal.id, "cart-write-clock",
                "{rows}: {}",
                r.refusal.text
            );
            assert!(r.refusal.text.contains(want), "{rows}: {}", r.refusal.text);
            assert!(
                r.refusal.text.ends_with("(docs/SPEC.md section 3.5)."),
                "{}",
                r.refusal.text
            );
        }
        // Nothing a refused write held landed, the rate of the last case among it.
        assert_eq!(cell_text(&c, "Clock", "B2"), "(cell \"Clock\" \"B2\" 30)");
        // What lands: a rate of 0, 1 and 120, a seed at both its ends, both at
        // once over a range the frame is not in, and a label.
        for (rows, n) in [
            ("(cell \"Clock\" \"B2\" 0)", 1),
            ("(cell \"Clock\" \"B2\" 1)", 1),
            ("(cell \"Clock\" \"B2\" 120)", 1),
            ("(cell \"Clock\" \"B3\" 1)", 0), // the seed it holds: nothing changed
            ("(cell \"Clock\" \"B3\" 2147483646)", 1),
            ("(cell \"Clock\" \"B3\" 1)", 1),
            ("(cell \"Clock\" \"B2:B3\" 5)", 2),
            ("(cell \"Clock\" \"A1\" \"tick\")", 1),
        ] {
            assert_eq!(c.write(rows), Ok(n), "{rows}");
        }
        assert_eq!(cell_text(&c, "Clock", "B2"), "(cell \"Clock\" \"B2\" 5)");
        assert_eq!(cell_text(&c, "Clock", "B3"), "(cell \"Clock\" \"B3\" 5)");
        // The step writes the frame as before, past the person's check.
        for frame in 1..=2u64 {
            assert!(c.step(0).done);
            assert_eq!(
                cell_text(&c, "Clock", "B1"),
                format!("(cell \"Clock\" \"B1\" {frame})")
            );
        }
    }

    #[test]
    fn the_clock_is_written_once_a_frame() {
        let mut c = load(&small(30)).expect("loads");
        let mut calls = 0;
        for frame in 1..=3u64 {
            loop {
                calls += 1;
                let s = c.step(7);
                assert_eq!(s.frame, frame);
                assert_eq!(
                    cell_text(&c, "Clock", "B1"),
                    format!("(cell \"Clock\" \"B1\" {frame})")
                );
                if s.done {
                    break;
                }
            }
        }
        assert_eq!(
            calls,
            3 * 80_usize.div_ceil(7),
            "eighty formula cells in sevens"
        );
    }

    #[test]
    fn a_small_life_is_the_reference_frame_by_frame() {
        let mut c = load(&small(30)).expect("loads");
        assert_eq!(
            plane(&c),
            vec![0u8; 120],
            "nothing is computed before the first step"
        );
        for frame in 1..=12usize {
            let before = formulas(&mut c);
            let s = c.step(0);
            assert!(s.done && s.frame == frame as u64 && s.of == 80, "{s:?}");
            assert_eq!(plane(&c), reference(frame - 1), "frame {frame}");
            assert_eq!(
                formulas(&mut c),
                before,
                "frame {frame} wrote no formula (AD-7)"
            );
        }
        // A budget never changes a value.
        let mut chunked = load(&small(30)).expect("loads");
        let mut whole = load(&small(30)).expect("loads");
        for _ in 0..5 {
            while !chunked.step(3).done {}
            whole.step(0);
            assert_eq!(plane(&chunked), plane(&whole));
        }
    }

    #[test]
    fn a_save_resumes_at_its_frame() {
        let mut original = load(&small(30)).expect("loads");
        for _ in 0..3 {
            original.step(0);
        }
        // A save: the manifest, then every sheet that is no twin viewed whole.
        let mut save = manifest(30, "");
        let names: Vec<String> = (0..original.machine().sheets())
            .filter_map(|i| original.machine().sheet_name(i).map(str::to_string))
            .collect();
        for name in &names {
            match original.view("grid", name, None) {
                Ok(Viewed::Text(t)) => save.push_str(&t),
                other => panic!("{name}: {other:?}"),
            }
        }
        let mut resumed = Cartridge::load(&save, "small-3.vla", save.len()).expect("a save loads");
        assert_eq!(resumed.machine().frame(), 3);
        assert_eq!(plane(&resumed), plane(&original), "the save holds frame 3");
        let a = original.step(0);
        let b = resumed.step(0);
        assert_eq!((a.frame, b.frame), (4, 4));
        assert_eq!(plane(&resumed), plane(&original), "frame 4 from the save");
        assert_eq!(plane(&resumed), reference(3));
    }

    /// A save as the host writes one (docs/SPEC.md section 7.5; `ENGINE.5`), the
    /// crate's own since `CART.16`'s second slice, which a file opened is answered
    /// by: `Cartridge::save_text`.
    fn save_of(c: &Cartridge, loaded: &str) -> String {
        c.save_text(loaded).expect("a save's views")
    }

    /// Every sheet's `fills` view, the File's name and size apart, which a load
    /// writes for the file it is given (section 3.7).
    fn fills_of(c: &Cartridge) -> Vec<(String, String)> {
        (0..c.machine().sheets())
            .map(|i| {
                let name = c
                    .machine()
                    .sheet_name(i)
                    .expect("a sheet's name")
                    .to_string();
                let text = match c.view("fills", &name, None) {
                    Ok(Viewed::Text(t)) => t,
                    other => panic!("{name}'s fills: {other:?}"),
                };
                let kept: String = text
                    .lines()
                    .filter(|l| {
                        !l.starts_with("(cell \"File\" \"B1\"")
                            && !l.starts_with("(cell \"File\" \"B2\"")
                    })
                    .map(|l| format!("{l}\n"))
                    .collect();
                (name, kept)
            })
            .collect()
    }

    /// A rate the person wrote survives a save (`ENGINE.5`): `make_own_sheets`
    /// keeps the save's `Clock!B2`, as it keeps a seed the host chose, and the
    /// load's answer says it, so that a host steps at it from the first frame.
    /// Before, the manifest's 30 was written over it (inputcard's frame 19).
    #[test]
    fn a_save_keeps_the_rate_the_person_set() {
        let mut original = load(&small(30)).expect("loads");
        original.step(0);
        assert_eq!(original.write("(cell \"Clock\" \"B2\" 10)"), Ok(1));
        original.step(0);
        let save = save_of(&original, &small(30));
        let resumed = Cartridge::load(&save, "small-2.vla", save.len()).expect("a save loads");
        assert_eq!(
            cell_text(&resumed, "Clock", "B2"),
            "(cell \"Clock\" \"B2\" 10)"
        );
        assert_eq!(resumed.row(1), "(cartridge 1 \"Small\" plane 12 10 10)");
        assert_eq!(
            load(&small(30)).expect("loads").row(1),
            "(cartridge 1 \"Small\" plane 12 10 30)",
            "a cartridge's own rate stands"
        );
        assert_eq!(fills_of(&resumed), fills_of(&original));
    }

    /// A save's drafts (`ENGINE.40`), the editor's boxes a page writes after a
    /// save's rows, each `(draft "<box>" "<name>" #"<text>"#)` over the
    /// language's raw string (Frazaro's `VLA.18`), are set aside by the load
    /// wherever they stand, so that the grid is the save's alone; and the
    /// language reads each text as it was typed.
    #[test]
    fn a_save_s_drafts_are_set_aside() {
        let text = format!(
            "{}(sheet \"Count\" visible)\n(formula \"Count\" \"A1\" \"=Clock!$B$1*2\")\n",
            small(30)
        );
        let mut original = load(&text).expect("loads");
        for _ in 0..3 {
            original.step(0);
        }
        let save = save_of(&original, &text);
        // the drafts after the rows as a page writes them, more # where a text
        // holds "#, a CRLF and an empty box among them; one among the rows, as
        // a person might move one, a head of any case; and one over a plain
        // string, which the load sets aside alike
        let head = first_form_text(&save);
        let rows = &save[head.len()..];
        let mut drafted = String::new();
        drafted.push_str(head);
        drafted.push('\n');
        drafted.push_str(r###"(DRAFT "edit" "" #"(cell "Count" "B1" 9)"#)"###);
        drafted.push('\n');
        drafted.push_str(rows);
        drafted.push_str(r###"(draft "source" "small/small.source.vla" ##"; mine "#quoted"#"###);
        drafted.push_str("\r\n");
        drafted.push_str(r###"(cartridge "small" (title "a \"b\" C:\path"))"##)"###);
        drafted.push('\n');
        drafted.push_str(r###"(draft "keys" "" #"(bind "Ctrl+J" pause)"#)"###);
        drafted.push('\n');
        drafted.push_str(r###"(draft "replay" "" #""#)"###);
        drafted.push('\n');
        drafted.push_str(r#"(draft "library" "common" "a plain \"string\"")"#);
        drafted.push('\n');
        let plain = Cartridge::load(&save, "small-3.vla", save.len()).expect("the save loads");
        let with = Cartridge::load(&drafted, "small-3.vla", drafted.len())
            .expect("a save with its drafts loads");
        assert_eq!(
            fills_of(&with),
            fills_of(&plain),
            "the drafts are no part of the grid"
        );
        // each text as typed, the CRLF inside a raw string read as LF
        let drafts: Vec<[String; 3]> = read_forms(&drafted)
            .expect("the language reads the drafted save")
            .iter()
            .filter(|form| is_draft(form))
            .map(|form| match form {
                Form::List(l) => match &l.items[..] {
                    [_, Form::Str(b), Form::Str(n), Form::Str(t)] => {
                        [b.clone(), n.clone(), t.clone()]
                    }
                    _ => panic!("a draft of three texts: {form:?}"),
                },
                _ => unreachable!(),
            })
            .collect();
        let typed = [
            ["edit", "", r#"(cell "Count" "B1" 9)"#],
            [
                "source",
                "small/small.source.vla",
                "; mine \"#quoted\"#\n(cartridge \"small\" (title \"a \\\"b\\\" C:\\path\"))",
            ],
            ["keys", "", r#"(bind "Ctrl+J" pause)"#],
            ["replay", "", ""],
            ["library", "common", r#"a plain "string""#],
        ];
        assert_eq!(
            drafts,
            typed.map(|d| d.map(String::from)).to_vec(),
            "each draft's text as typed"
        );
    }

    /// A cartridge's names ride its save (`ENGINE.5`): no view prints a `name`
    /// row and no write makes one, so the host copies the rows the cartridge
    /// was loaded with, and a formula reading a name reads it in the save.
    #[test]
    fn a_save_keeps_the_cartridge_s_names() {
        let text = format!(
            "{}(sheet \"Count\" visible)\n(name \"seeded\" \"Seed!$B$2:$K$9\")\n(formula \"Count\" \"A1\" \"=SUM(seeded)+Clock!$B$1\")\n",
            small(30)
        );
        let mut original = load(&text).expect("loads");
        for _ in 0..3 {
            original.step(0);
        }
        let save = save_of(&original, &text);
        assert!(
            save.ends_with("(name \"seeded\" \"Seed!$B$2:$K$9\")\n"),
            "the name rides the save"
        );
        let mut resumed =
            Cartridge::load(&save, "small-3.vla", save.len()).expect("a save with its name loads");
        original.step(0);
        resumed.step(0);
        assert_eq!(
            cell_text(&resumed, "Count", "A1"),
            cell_text(&original, "Count", "A1")
        );
        assert_eq!(fills_of(&resumed), fills_of(&original));
        // and without the name row the save's formula reads no range
        let nameless: String = save
            .lines()
            .filter(|l| !l.starts_with("(name "))
            .map(|l| format!("{l}\n"))
            .collect();
        if let Ok(mut lost) = Cartridge::load(&nameless, "small-3.vla", nameless.len()) {
            lost.step(0);
            assert_ne!(
                cell_text(&lost, "Count", "A1"),
                cell_text(&original, "Count", "A1"),
                "a save without its names reads none"
            );
        }
    }

    /// The file's limit (section 10), held at the load since `ENGINE.5`: a
    /// cartridge over 16 MiB is refused by name, its size and the limit said,
    /// and one at the limit is read.
    #[test]
    fn a_cartridge_over_sixteen_mebibytes_is_refused_by_name() {
        let base = small(30);
        let pad = |n: usize| format!("{base}{}", " ".repeat(n - base.len()));
        let over = load(&pad(MAX_CARTRIDGE_BYTES + 1));
        assert_eq!(id_of(over), "cart-too-large");
        let words = text_of(load(&pad(MAX_CARTRIDGE_BYTES + 1)));
        assert!(
            words.contains("16,777,217 bytes") && words.contains("16,777,216 (16 MiB)"),
            "{words}"
        );
        assert_eq!(id_of(load(&pad(MAX_CARTRIDGE_BYTES))), "loaded");
    }

    /// Since `vla-lang` 0.9.2 the census follows the budget (`KERNEL.30`,
    /// laid here): the small Life is one shape in one run of its 80 cells,
    /// the Seed, the Clock and the Screen's twin each followed to it.
    #[test]
    fn describe_prints_the_manifest_the_devices_and_the_budget() {
        let c = load(&small(30)).expect("loads");
        let d = c.describe();
        assert_eq!(
            d,
            "(spec 2)\n(title \"Small\")\n(rate 30)\n(screen plane 12 10)\n(seed 1)\n\
             (device \"Screen\" \"A1:L10\" effect)\n(device \"Palette\" \"A1:C16\" effect)\n\
             (device \"Input\" \"A1:E18\" input)\n(device \"Clock\" \"A1:B3\" input)\n\
             (device \"File\" \"A1:B3\" effect)\n(budget 30 80 2400 2000000)\n\
             (plan (shapes 1) (texts 1) (formulas 80) (levels 1) (runs 1) (lanes 80) (alone 0) \
             (every-frame 0) (cycles 0))\n\
             (readers \"Seed\" 1)\n(readers \"Clock\" 1)\n(readers \"Screen.last\" 1)\n\
             (shape 0 \"Screen\" \"B2\" \"=IF(Clock!R1C2=1,Seed!RC,IF(OR(SUM(Screen.last!R[-1]C[-1]:R[1]C[1])\
             -Screen.last!RC=3,AND(Screen.last!RC=1,SUM(Screen.last!R[-1]C[-1]:R[1]C[1])-Screen.last!RC=2)),1,0))\" \
             (cells 80) (levels 0 0 1 80) (runs 1 80 80 80) (alone 0) (reads stride once start))\n"
        );
        assert_eq!(c.row(4), "(cartridge 4 \"Small\" plane 12 10 30)");
    }

    #[test]
    fn life_loads_and_describes_itself() {
        let Some(life) = life() else {
            return;
        };
        let c = Cartridge::load(&life, "life.vla", life.len()).expect("Life loads");
        assert_eq!(c.row(1), "(cartridge 1 \"Life\" plane 320 200 30)");
        let d = c.describe();
        for want in [
            "(spec 2)\n",
            "(title \"Life\")\n",
            "(seed 1)\n",
            "(license \"0BSD\")\n",
            "(device \"Screen\" \"A1:LH200\" effect)\n",
            "(device \"Palette\" \"A1:C16\" effect)\n",
            "(device \"Input\" \"A1:E18\" input)\n",
            "(device \"Clock\" \"A1:B3\" input)\n",
            "(device \"File\" \"A1:B3\" effect)\n",
            "(budget 30 62964 1888920 2000000)\n",
            // The census (KERNEL.30, laid here): one shape, one level, one
            // run of every cell, its twin read as slices of its numbers
            // since vla-lang 0.10.0 (KERNEL.43's stride) and its Clock once a
            // run or at the frame's start.
            "(plan (shapes 1) (texts 1) (formulas 62964) (levels 1) (runs 1) (lanes 62964) \
             (alone 0) (every-frame 0) (cycles 0))\n",
            "(readers \"Clock\" 2)\n(readers \"Screen.last\" 1)\n",
            " (cells 62964) (levels 0 0 1 62964) (runs 1 62964 62964 62964) (alone 0) \
             (reads stride once start))\n",
        ] {
            assert!(d.contains(want), "describe holds {want}: {d}");
        }
        assert!(
            !d.contains("(device \"Write\""),
            "Life has no Write sheet: {d}"
        );
    }

    /// Every committed cartridge's `describe`, its manifest, its devices,
    /// its budget and its census (`KERNEL.30`, laid here), held to a golden,
    /// `engine/testdata/describe/<name>.vla`, its comment lines aside, so that
    /// a change of a cartridge's plan, made by the cartridge or by the
    /// language, shows as a diff. `ALONZO_BLESS=1 cargo test describe` writes
    /// the goldens again, for a change made on purpose and read before it is
    /// committed.
    #[test]
    fn every_cartridge_describes_itself_as_its_golden() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let goldens = root.join("testdata/describe");
        let bless = std::env::var_os("ALONZO_BLESS").is_some();
        let Some(cartridges) = crate::repository::cartridges() else {
            return;
        };
        let mut folders: Vec<std::path::PathBuf> = std::fs::read_dir(cartridges)
            .expect("cartridges/")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        folders.sort();
        let read = |p: &std::path::Path| {
            std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        };
        let mut described = Vec::new();
        for dir in folders {
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a folder's name")
                .to_string();
            // A folder holding no .vla at all is a design folder, a cartridge's notes ahead of
            // its file (cartridges/buffet/BUFFET.md, CART.11): no cartridge, so no golden.
            let holds_vla = std::fs::read_dir(&dir)
                .map(|it| {
                    it.flatten()
                        .any(|e| e.path().extension().is_some_and(|x| x == "vla"))
                })
                .unwrap_or(false);
            if !holds_vla {
                continue;
            }
            let text = read(&dir.join(format!("{name}.vla")));
            let c = Cartridge::load(&text, &format!("{name}.vla"), text.len())
                .unwrap_or_else(|e| panic!("{name} loads: {}", e.refusal.text));
            let d = c.describe();
            let path = goldens.join(format!("{name}.vla"));
            if bless {
                std::fs::create_dir_all(&goldens).expect("the goldens' folder");
                let head = format!(
                    "; The engine's describe of cartridges/{name}/{name}.vla: the manifest, the devices, the\n\
                     ; budget and the machine's census (KERNEL.30). ALONZO_BLESS=1 cargo test describe\n\
                     ; writes it again.\n"
                );
                std::fs::write(&path, head + &d).expect("a golden written");
            } else {
                let golden = read(&path).replace("\r\n", "\n");
                let body: String = golden
                    .lines()
                    .filter(|l| !l.starts_with(';'))
                    .map(|l| format!("{l}\n"))
                    .collect();
                assert!(
                    d == body,
                    "{name}'s describe is not its golden, {}; if the change is meant, \
                     ALONZO_BLESS=1 cargo test describe writes it again:\n{d}",
                    path.display()
                );
            }
            described.push(name);
        }
        assert_eq!(
            described,
            [
                "afterlife",
                "brickwork",
                "cycles",
                "fragments",
                "gridcard",
                "gun",
                "inputcard",
                "kairos",
                "life",
                "naught",
                "sand",
                "seiyaku",
                "soundcard",
                "superposition",
                "testcard"
            ],
            "the cartridges committed under cartridges/"
        );
    }

    // ---- ENGINE.3: the input card ----

    /// The input card (ENGINE.3): the Input and Clock devices drawn, read
    /// from the repository at run time.
    fn inputcard() -> Option<String> {
        crate::repository::read("inputcard/inputcard.vla")
    }

    /// The Input sheet's eighteen rows as the host writes them before a step:
    /// the held buttons as (button, player) from 0, the pointer's Screen cell,
    /// its three buttons, the wheel's notches, and the last key and its code.
    fn input_rows(
        held: &[(u32, u32)],
        pointer: (u32, u32),
        buttons: [u32; 3],
        notches: i32,
        key: (&str, &str),
    ) -> String {
        let mut out = String::new();
        for b in 0..10u32 {
            for p in 0..4u32 {
                let v = u32::from(held.contains(&(b, p)));
                out.push_str(&format!(
                    "(cell \"Input\" \"{}\" {v})\n",
                    address(b + 1, p + 2)
                ));
            }
        }
        out.push_str(&format!(
            "(cell \"Input\" \"B11\" {})\n(cell \"Input\" \"B12\" {})\n",
            pointer.0, pointer.1
        ));
        for (i, v) in buttons.iter().enumerate() {
            out.push_str(&format!("(cell \"Input\" \"B{}\" {v})\n", 13 + i));
        }
        out.push_str(&format!(
            "(cell \"Input\" \"B16\" {notches})\n(cell \"Input\" \"B17\" {})\n(cell \"Input\" \"B18\" {})\n",
            quoted(key.0),
            quoted(key.1)
        ));
        out
    }

    /// A cell's value as its record spells it, the row's last field.
    fn value_of(c: &Cartridge, sheet: &str, addr: &str) -> String {
        let row = cell_text(c, sheet, addr);
        let open = row
            .find(&format!("\"{addr}\" "))
            .map(|i| i + addr.len() + 3);
        open.map(|i| row[i..row.len() - 1].to_string())
            .unwrap_or_default()
    }

    /// Twelve frames of the host's writes, the Write sheet's row carried as
    /// the host carries it, and every count held to the log: a press on its
    /// rising edge, a second player's column, a click and its frame, the
    /// wheel and the Camera it pans, the keys, the dice from the seed, and the
    /// cursor drawn at the pointer's Screen cell through the Camera's window.
    #[test]
    fn the_input_card_counts_what_it_is_given() {
        let Some(card) = inputcard() else {
            return;
        };
        let mut c = Cartridge::load(&card, "inputcard.vla", card.len()).expect("the card loads");
        assert!(
            cell_text(&c, "Clock", "B3").is_empty(),
            "the seed is the host's"
        );
        assert_eq!(c.write("(cell \"Clock\" \"B3\" 12345)"), Ok(1));
        let mut pending: Option<String> = None;
        for frame in 1..=12u32 {
            if let Some(row) = pending.take() {
                assert_eq!(c.write(&row), Ok(1), "{row}");
            }
            let held: &[(u32, u32)] = match frame {
                3..=5 => &[(3, 0)],     // right, player 1
                7 => &[(4, 0), (0, 1)], // a, player 1; up, player 2
                _ => &[],
            };
            let pointer = if frame >= 9 { (8, 4) } else { (0, 0) };
            let buttons = if frame == 9 || frame == 10 {
                [1, 0, 0]
            } else {
                [0, 0, 0]
            };
            let notches = if frame == 11 { 3 } else { 0 };
            let key = match frame {
                7 => ("i", "KeyI"),
                8 => ("q", "KeyQ"),
                _ => ("", ""),
            };
            c.write(&input_rows(held, pointer, buttons, notches, key))
                .expect("the Input rows");
            let before = formulas(&mut c);
            assert!(c.step(0).done);
            assert_eq!(
                formulas(&mut c),
                before,
                "frame {frame} wrote no formula (AD-7)"
            );
            // The Write sheet's row, as the host reads it after the step.
            if value_of(&c, "Write", "B2") == "\"B20\"" {
                pending = Some(format!(
                    "(derived \"Tally\" \"B20\" {})",
                    value_of(&c, "Write", "C2")
                ));
            }
        }
        let mut dice: u64 = 12345;
        for _ in 2..=12 {
            dice = dice * 16807 % 2_147_483_647;
        }
        for (addr, want) in [
            ("B1", "0".to_string()),
            ("B4", "1".to_string()),
            ("B5", "1".to_string()),
            ("C1", "1".to_string()),
            ("B11", "8".to_string()),
            ("B12", "4".to_string()),
            ("B13", "1".to_string()),
            ("B14", "0".to_string()),
            ("B16", "3".to_string()),
            ("B17", "2".to_string()),
            ("B18", "\"KeyQ\"".to_string()),
            ("B19", dice.to_string()),
            ("B20", "9".to_string()),
        ] {
            assert_eq!(value_of(&c, "Tally", addr), want, "Tally!{addr}");
        }
        assert_eq!(
            value_of(&c, "Camera", "B2"),
            "4",
            "three notches pan to column 4"
        );
        let window = match c.view("plane", "Screen", Some("D1:AQ24")) {
            Ok(Viewed::Bytes(b)) => b,
            other => panic!("the plane: {other:?}"),
        };
        let at = |row: usize, col: usize| window[(row - 1) * 40 + (col - 1)];
        assert_eq!(
            at(4, 5),
            15,
            "the cursor at the Screen's H4, the window's fifth column"
        );
        assert_eq!(at(6, 6), 2, "right, pressed once and let go: color 1 + 1");
        assert_eq!(
            [at(20, 6), at(20, 7), at(20, 8), at(20, 9)],
            [1, 1, 11, 11],
            "frame 12's four low bits, 0011 from bit 0"
        );
    }

    /// The Write sheet's rows as the host reads them after a step (docs/SPEC.md
    /// section 3.9, `web/host.js`'s `_readWrite`): from row 2, a sheet in
    /// column A, an address in B and a value in C, each row the next frame's
    /// derived write, spelled as the record spells its values. A row without
    /// a sheet, an address or a value, or whose value is an error, writes
    /// nothing; a cartridge without a Write sheet has none.
    fn derived_rows(c: &Cartridge) -> Vec<String> {
        let Ok(Viewed::Text(record)) = c.view("grid", "Write", None) else {
            return Vec::new();
        };
        let mut cells = std::collections::BTreeMap::new();
        for line in record.lines() {
            let Some(rest) = line
                .strip_prefix("(cell \"Write\" \"")
                .or_else(|| line.strip_prefix("(value \"Write\" \""))
            else {
                continue;
            };
            let Some((addr, value)) = rest.split_once("\" ") else {
                continue;
            };
            let (col, row) = addr.split_at(1);
            if let Ok(row) = row.parse::<u32>() {
                if row >= 2 {
                    let value = value.strip_suffix(')').unwrap_or(value).to_string();
                    cells.insert((row, col.to_string()), value);
                }
            }
        }
        let rows: std::collections::BTreeSet<u32> = cells.keys().map(|(r, _)| *r).collect();
        let text = |s: &&String| s.starts_with('"') && s.as_str() != "\"\"";
        rows.into_iter()
            .filter_map(|r| {
                let at = |col: &str| cells.get(&(r, col.to_string()));
                let (sheet, addr, value) = (at("A")?, at("B")?, at("C")?);
                (text(&sheet) && text(&addr) && !value.starts_with('('))
                    .then(|| format!("(derived {sheet} {addr} {value})"))
            })
            .collect()
    }

    /// The digest a replay names its cartridge by, held to FIPS 180-2's
    /// vectors, the five the page's own SHA-256 is held to by the loop
    /// oracle's replay case. It is `crate::sha256`'s, a file of its own
    /// since `ENGINE.9`, which the native runner includes by its path.
    #[test]
    fn the_replay_s_digest_is_sha_256() {
        let a_million = "a".repeat(1_000_000);
        let vectors = [
            ("", "E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855"),
            ("abc", "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "248D6A61D20638B8E5C026930C3E6039A33CE45964FF2167F6ECEDD419DB06C1",
            ),
            (
                "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
                "CF5B16A778AF8380036CE59E7B0492370B249B11E8F07A51AFAC45037AFEE9D1",
            ),
            (
                a_million.as_str(),
                "CDC76E5C9914FB9281A1C7E284D73E67F1809A48A497200E046D39CCC7112CD0",
            ),
        ];
        for (text, want) in vectors {
            assert_eq!(sha256_hex(text.as_bytes()), want, "{} bytes", text.len());
        }
    }

    /// One committed replay played as docs/SPEC.md section 7.6 plays one, by this
    /// test and not by the host: read with the language's reader, its
    /// header's digest held to the cartridge's text with LF line ends, so
    /// that it plays only on the file it was recorded from, as the page's
    /// player refuses any other; the cartridge loaded, the header's seed
    /// written when the manifest asks the host for one and else its
    /// manifest's, then for every frame the derived
    /// writes the last frame's Write sheet left, each its own write, the
    /// frame's rows, spelled back by the language's printer, as one write,
    /// and the step; its end the golden beside it, its window's record byte
    /// for byte. After each step `held` is given the cartridge, the frame
    /// and the frame's rows, so that a cartridge with a rule written by hand
    /// holds every frame to it (Sand's, CART.2's second slice; Kairos's,
    /// CART.4's).
    fn play_to_golden(
        name: &str,
        cart: &str,
        replay: &str,
        golden: &str,
        held: &mut dyn FnMut(&Cartridge, u32, &[Form]),
    ) {
        let forms = read_forms(replay).unwrap_or_else(|e| panic!("{name}'s replay reads: {e:?}"));
        let items = |f: &Form| match f {
            Form::List(l) => l.items.clone(),
            other => panic!("{name}: a list: {other:?}"),
        };
        let seed = items(&forms[0])
            .iter()
            .find_map(|d| match d {
                Form::List(l) => match l.items.as_slice() {
                    [Form::Sym(k), Form::Sym(n)] if k == "seed" => Some(n.clone()),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or_else(|| panic!("{name}: the header's seed"));
        // The header's digest, (cartridge "<SHA-256>"), and the cartridge's own.
        let digest = items(&forms[0])
            .iter()
            .find_map(|d| match d {
                Form::List(l) => match l.items.as_slice() {
                    [Form::Sym(k), Form::Str(hex)] if k == "cartridge" => Some(hex.clone()),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or_else(|| panic!("{name}: the header's cartridge digest"));
        let measured = sha256_hex(cart.replace("\r\n", "\n").as_bytes());
        assert_eq!(
            digest, measured,
            "{name}: the replay was recorded from the cartridge whose SHA-256 is {digest}, and {name}.vla's is {measured}: a replay plays only on the file it was recorded from (docs/SPEC.md section 7.6)"
        );
        // Each frame one form, (frame n row ...), its rows the frame's one write.
        let frames: Vec<(u32, Vec<Form>)> = forms[1..]
            .iter()
            .map(|f| match items(f).as_slice() {
                [Form::Sym(head), Form::Sym(n), rows @ ..] if head == "frame" => {
                    (n.parse().expect("a frame's number"), rows.to_vec())
                }
                other => panic!("{name}: a frame: {other:?}"),
            })
            .collect();
        let last = frames.last().expect("a frame").0;
        let mut c = Cartridge::load(cart, &format!("{name}.vla"), cart.len())
            .unwrap_or_else(|e| panic!("{name} loads: {}", e.refusal.text));
        if c.describe().contains("(seed host)\n") {
            assert_eq!(c.write(&format!("(cell \"Clock\" \"B3\" {seed})")), Ok(1));
        } else {
            assert!(
                c.describe().contains(&format!("(seed {seed})\n")),
                "{name}: the replay's seed {seed} is its manifest's"
            );
        }
        let mut written = frames.iter().peekable();
        let mut pending: Vec<String> = Vec::new();
        for frame in 1..=last {
            for row in pending.drain(..) {
                c.write(&row)
                    .unwrap_or_else(|e| panic!("{name}, frame {frame}: {row}: {e:?}"));
            }
            let rows: &[Form] = match written.next_if(|(n, _)| *n == frame) {
                Some((_, rows)) => rows,
                None => &[],
            };
            if !rows.is_empty() {
                let text: Vec<String> = rows.iter().map(write_datum).collect();
                c.write(&text.join("\n")).unwrap_or_else(|e| {
                    panic!("{name}, frame {frame}: the rows, which landed when they were recorded: {e:?}")
                });
            }
            assert!(c.step(0).done, "{name}, frame {frame}");
            held(&c, frame, rows);
            pending = derived_rows(&c);
        }
        assert!(
            written.next().is_none(),
            "{name}: every frame of the replay played"
        );
        let golden = golden.replace("\r\n", "\n");
        let (_, body) = golden.split_once('\n').expect("the license line");
        let (sheet, window) = body
            .lines()
            .find_map(|l| l.strip_prefix("(window \""))
            .and_then(|s| s.strip_suffix("\")"))
            .and_then(|s| s.split_once("\" \""))
            .unwrap_or_else(|| panic!("{name}: the golden's window row"));
        match c.view("grid", sheet, Some(window)) {
            Ok(Viewed::Text(record)) => {
                assert_eq!(record, body, "{name}: the replay ends in its golden")
            }
            other => panic!("{name}: the {sheet}'s record: {other:?}"),
        }
    }

    /// Every committed replay (ENGINE.3's second slice, made general by
    /// ENGINE.4's): each folder of `cartridges/` holding `<name>.replay.vla`
    /// played to `<name>.golden.vla` beside it, the files read as they stand
    /// in the tree: the input card's, Kairos's, Sand's and the sound card's.
    /// Sand's holds its Screen to the hand-written sand at every frame
    /// (CART.2's second slice), as the page's replay case holds it to the
    /// page's; Kairos's holds its board, State, voices and Tally to the game
    /// by hand at every frame (CART.4's second slice), and the page's its
    /// board to the page's game; Naught's every gate of its bench to the
    /// netlist by hand, and its levels, boards, words, Lab and Camera's sheet
    /// to the game by hand (`CART.9`).
    /// The replay law (`ENGINE.5`): every committed replay played, and at a half
    /// and at three quarters of its frames, at the first frame at rest from
    /// there (a cartridge that settles saved between acts, never inside one), a
    /// save written as the host writes one and loaded beside the run; then every
    /// copy given the same rows and the derived writes its own Write sheet asks
    /// for, and stepped, to the replay's end. Every sheet's `fills`, the File's
    /// name and size apart, is held to the run's at the load, at the frame
    /// after it, at every 64th frame and at the last. Measured at the scoping
    /// (Frazaro's `b4238af`), 26 of 27 saves at rest resumed whole and the
    /// miss was a rate the person set, inputcard's at frame 19.
    #[test]
    fn every_committed_replay_resumes_from_a_save_at_rest() {
        let Some(root) = crate::repository::cartridges() else {
            return;
        };
        let mut folders: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
            .expect("cartridges/")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        folders.sort();
        let read = |p: std::path::PathBuf| {
            std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        };
        let mut resumed_from = Vec::new();
        for dir in folders {
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a folder's name")
                .to_string();
            let replay = dir.join(format!("{name}.replay.vla"));
            if !replay.exists() {
                continue;
            }
            let cart = read(dir.join(format!("{name}.vla")));
            let forms = read_forms(&read(replay))
                .unwrap_or_else(|e| panic!("{name}'s replay reads: {e:?}"));
            let header = match &forms[0] {
                Form::List(l) => l.items.clone(),
                other => panic!("{name}: a header: {other:?}"),
            };
            let seed = header
                .iter()
                .find_map(|d| match d {
                    Form::List(l) => match l.items.as_slice() {
                        [Form::Sym(k), Form::Sym(n)] if k == "seed" => Some(n.clone()),
                        _ => None,
                    },
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{name}: the header's seed"));
            let frames: std::collections::BTreeMap<u32, String> = forms[1..]
                .iter()
                .map(|f| match f {
                    Form::List(l) => match l.items.as_slice() {
                        [Form::Sym(head), Form::Sym(n), rows @ ..] if head == "frame" => (
                            n.parse().expect("a frame's number"),
                            rows.iter().map(write_datum).collect::<Vec<_>>().join("\n"),
                        ),
                        other => panic!("{name}: a frame: {other:?}"),
                    },
                    other => panic!("{name}: a frame: {other:?}"),
                })
                .collect();
            let last = *frames.keys().last().expect("a frame");
            let mut run = Cartridge::load(&cart, &format!("{name}.vla"), cart.len())
                .unwrap_or_else(|e| panic!("{name} loads: {}", e.refusal.text));
            if run.describe().contains("(seed host)\n") {
                assert_eq!(run.write(&format!("(cell \"Clock\" \"B3\" {seed})")), Ok(1));
            }
            // The run, then each copy resumed from a save: its cartridge, the
            // frame it was saved at and the derived writes it owes.
            let mut copies: Vec<(Cartridge, u32, Vec<String>)> = Vec::new();
            let mut pending: Vec<String> = Vec::new();
            let mut targets = vec![last / 2, last * 3 / 4];
            for frame in 1..=last {
                for row in pending.drain(..) {
                    run.write(&row)
                        .unwrap_or_else(|e| panic!("{name}, frame {frame}: {row}: {e:?}"));
                }
                let rows = frames.get(&frame);
                if let Some(rows) = rows {
                    run.write(rows)
                        .unwrap_or_else(|e| panic!("{name}, frame {frame}: {e:?}"));
                }
                assert!(run.step(0).done, "{name}, frame {frame}");
                for (copy, from, owed) in copies.iter_mut() {
                    for row in owed.drain(..) {
                        copy.write(&row).unwrap_or_else(|e| {
                            panic!("{name} from {from}, frame {frame}: {row}: {e:?}")
                        });
                    }
                    if let Some(rows) = rows {
                        copy.write(rows)
                            .unwrap_or_else(|e| panic!("{name} from {from}, frame {frame}: {e:?}"));
                    }
                    assert!(copy.step(0).done, "{name} from {from}, frame {frame}");
                    *owed = derived_rows(copy);
                    if frame == *from + 1 || frame % 64 == 0 || frame == last {
                        assert!(
                            fills_of(copy) == fills_of(&run),
                            "{name}: the save at frame {from}, played to frame {frame}, is not the run there"
                        );
                    }
                }
                pending = derived_rows(&run);
                // a save at the first frame at rest from a target
                if targets.first().is_some_and(|t| frame >= *t) && run.settle() == Settle::Settled {
                    targets.remove(0);
                    let save = save_of(&run, &cart);
                    let copy = Cartridge::load(&save, &format!("{name}-{frame}.vla"), save.len())
                        .unwrap_or_else(|e| {
                            panic!("{name}'s save at frame {frame} loads: {}", e.refusal.text)
                        });
                    assert!(
                        fills_of(&copy) == fills_of(&run),
                        "{name}: the save at frame {frame} is not the run there"
                    );
                    let owed = derived_rows(&copy);
                    assert_eq!(
                        owed, pending,
                        "{name}: the save at frame {frame} asks for the run's derived writes"
                    );
                    resumed_from.push(format!("{name} at {frame}"));
                    copies.push((copy, frame, owed));
                }
            }
            assert!(
                targets.is_empty(),
                "{name}: no frame at rest after {targets:?}"
            );
        }
        assert_eq!(
            resumed_from.len(),
            18,
            "two saves of each of the nine replays: {resumed_from:?}"
        );
    }

    #[test]
    fn every_committed_replay_plays_to_its_golden() {
        let Some(root) = crate::repository::cartridges() else {
            return;
        };
        let mut folders: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
            .expect("cartridges/")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        folders.sort();
        let read = |p: std::path::PathBuf| {
            std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        };
        let bench = nt::Net::shown();
        let mut played = Vec::new();
        for dir in folders {
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a folder's name")
                .to_string();
            let replay = dir.join(format!("{name}.replay.vla"));
            if !replay.exists() {
                continue;
            }
            let cart = read(dir.join(format!("{name}.vla")));
            let golden = read(dir.join(format!("{name}.golden.vla")));
            let replay_text = read(replay);
            let mut hand = SandHand::default();
            let mut kairos_hand = KairosHand::new();
            let mut lattice_hand = SuperpositionHand::default();
            let mut puzzle_hand = SeiyakuHand::default();
            let mut bench_hand = NaughtHand::new(&bench);
            let mut brick_hand = BrickworkHand::new(replay_seed(&name, &replay_text));
            let mut rack_hand = FragmentsHand::new(replay_seed(&name, &replay_text));
            let mut held = |c: &Cartridge, frame: u32, rows: &[Form]| {
                if name == "sand" {
                    hand.holds(c, frame, rows);
                } else if name == "kairos" {
                    kairos_hand.holds(c, frame, rows);
                } else if name == "superposition" {
                    lattice_hand.holds(c, frame, rows);
                } else if name == "seiyaku" {
                    puzzle_hand.holds(c, frame, rows);
                } else if name == "naught" {
                    bench_hand.holds(c, frame, rows);
                } else if name == "brickwork" {
                    brick_hand.holds(c, frame, rows);
                } else if name == "fragments" {
                    rack_hand.holds(c, frame, rows);
                }
            };
            play_to_golden(&name, &cart, &replay_text, &golden, &mut held);
            if name == "brickwork" {
                let g = &brick_hand.game;
                let laid: u32 = g.tally_kinds.iter().sum();
                assert_eq!(
                    (g.frame, g.games, g.topouts, g.level, laid, g.phase, brick_hand.wholes),
                    (41_129, 1, 1, 81, 376, bw::Phase::Over, 1085),
                    "the owner's session at the third slice: one game to level 81 from 376 bricks laid and its top-out, in 41,129 frames, 1,085 of them held whole"
                );
            }
            if name == "fragments" {
                assert_eq!(
                    (rack_hand.frames, rack_hand.turned),
                    (16_443, 20),
                    "the owner's performance at the second slice's hand test: twenty knobs turned over 16,443 frames, every frame held to the rack by hand"
                );
            }
            if name == "sand" {
                assert!(
                    hand.painted > 0,
                    "Sand's replay paints, and its frames are held to the hand-written sand's brush"
                );
            }
            if name == "kairos" {
                assert_eq!(
                    kairos_hand.ends,
                    [(End::Major, 15), (End::Fell, 15)],
                    "the owner's session: the major prize won, then a fall at the last level"
                );
            }
            if name == "superposition" {
                let lattice = lattice_hand.lattice.as_ref().expect("the replay's lattice");
                let (mut boxes, mut decays) = (0, 0);
                for r in 1..=512 {
                    for col in 1..=512 {
                        match lattice.site(r, col) {
                            sp::BOX => boxes += 1,
                            sp::DECAY => decays += 1,
                            _ => {}
                        }
                    }
                }
                assert_eq!(
                    (lattice.acts, lattice.world, lattice_hand.acts, lattice_hand.settles, boxes, decays),
                    (18, 0, 19, 99, 0, 2),
                    "the owner's session: 18 acts in one world, the Input's first rows and each act a frame of rows, 99 settle steps, no box at its end, the one sealed on a reading of nothing opened by the cascade that reached it, and two decays observed"
                );
            }
            if name == "seiyaku" {
                let board = puzzle_hand.board.as_ref().expect("the replay's board");
                assert_eq!(
                    (board.clock, board.instances, puzzle_hand.settles, board.restarts, board.filled() - board.given_count(), board.satisfied),
                    (26, 2, 132, 0, 32, false),
                    "the owner's session at CART.14.1's second slice's hand test: 26 acts begun, the load's among them, two instances after the first, 132 settle steps, no restart, and 32 variables assigned by its last propagation"
                );
                assert!(
                    puzzle_hand.satisfied_once
                        && board.lit
                        && board.ladder.stop == 5
                        && board.inferred_count() == 32,
                    "its first propagation satisfies a grade-3 instance, and its last stops on a grade-4 one where the three techniques do, every assignment inference's"
                );
            }
            if name == "naught" {
                let passed = (11..=25)
                    .filter(|r| {
                        bench_hand.game.lab.get(&format!("B{r}")) == Some(&nt::Val::Num(1.0))
                    })
                    .count();
                assert_eq!(
                    (bench_hand.frames, bench_hand.edits, bench_hand.lit, bench_hand.written, passed),
                    (4807, 38, 208, 151, 14),
                    "the owner's session at the third slice's hand test, 45 frames through I and II, then the stand-in: the levels III to XV, its clocks and its ROM among them, the bench's 38 switches written, each and its settle two frames, 208 gates lit at its end, I's switch written over, and III's room given a gate dividing by zero and emptied; 151 rows a person wrote, fourteen levels passed at its end"
                );
            }
            played.push(name);
        }
        assert_eq!(
            played,
            [
                "brickwork",
                "fragments",
                "inputcard",
                "kairos",
                "naught",
                "sand",
                "seiyaku",
                "soundcard",
                "superposition"
            ],
            "the replays committed under cartridges/"
        );
    }

    // ---- CART.1: the gun, the benchmark's second fixture ----

    /// Gosper's glider gun (CART.1): its pattern a Seed sheet the first frame
    /// reads, read from the repository at run time.
    fn gun() -> Option<String> {
        crate::repository::read("gun/gun.vla")
    }

    /// A cartridge's Screen whole, 320 by 200, as the plane reads it.
    fn screen(c: &Cartridge) -> Vec<u8> {
        match c.view("plane", "Screen", Some("A1:LH200")) {
            Ok(Viewed::Bytes(b)) => b,
            other => panic!("the plane: {other:?}"),
        }
    }

    /// The gun's Seed read off the cartridge's rows, `(cell "Seed" "J14" 1)`,
    /// as a plane of 320 by 200, and not off the engine's grid.
    fn gun_seed(gun: &str) -> Vec<u8> {
        let mut g = vec![0u8; 320 * 200];
        for line in gun.lines() {
            let Some(rest) = line.trim().strip_prefix("(cell \"Seed\" \"") else {
                continue;
            };
            let (addr, value) = rest.split_once('"').expect("a Seed row's address");
            assert_eq!(value.trim(), "1)", "a Seed row holds 1: {line}");
            let a = vla_lang::sheet::parse_a1_range(addr).expect("a Seed row's address");
            g[(a.top as usize - 1) * 320 + (a.left as usize - 1)] = 1;
        }
        g
    }

    /// One generation of Life by hand over a plane of 320 by 200, the border dead.
    fn next_generation(g: &[u8]) -> Vec<u8> {
        let w = 320usize;
        let mut n = vec![0u8; g.len()];
        for r in 1..199 {
            for c in 1..w - 1 {
                let i = r * w + c;
                let mut others = 0;
                for j in [
                    i - w - 1,
                    i - w,
                    i - w + 1,
                    i - 1,
                    i + 1,
                    i + w - 1,
                    i + w,
                    i + w + 1,
                ] {
                    others += g[j];
                }
                n[i] = u8::from(others == 3 || (g[i] == 1 && others == 2));
            }
        }
        n
    }

    /// The text of the Screen's one formula row of a cartridge.
    fn screen_formula(text: &str) -> &str {
        let line = text
            .lines()
            .find(|l| l.starts_with("(formula \"Screen\" \"B2:LG199\" "))
            .expect("the Screen's formula row");
        line.trim_end()
    }

    #[test]
    fn the_gun_s_first_frame_is_its_seed_and_its_second_the_rule() {
        let Some(gun) = gun() else {
            return;
        };
        let mut c = Cartridge::load(&gun, "gun.vla", gun.len()).expect("the gun loads");
        assert_eq!(
            c.row(1),
            "(cartridge 1 \"Gosper's glider gun\" plane 320 200 30)"
        );
        assert_eq!(
            c.machine().formulas(),
            (62_964, 1),
            "the rule is one shape over the interior"
        );
        let seed = gun_seed(&gun);
        assert_eq!(
            seed.iter().filter(|b| **b == 1).count(),
            36,
            "the gun's 36 cells"
        );
        assert_eq!(c.step(0).row(), "(step 1 62964 62964 done)");
        assert_eq!(screen(&c), seed, "frame 1 is the Seed");
        c.step(0);
        assert_eq!(
            screen(&c),
            next_generation(&seed),
            "frame 2 is the Seed's first generation"
        );
    }

    #[test]
    fn the_two_fixtures_differ_only_in_their_first_frame() {
        // Life's rule word for word after the first frame's branch, so that the
        // floors of the soup and of the gun time the same formula (CART.1).
        let (Some(life_text), Some(gun_text)) = (life(), gun()) else {
            return;
        };
        let life = screen_formula(&life_text);
        let gun = screen_formula(&gun_text);
        let tail = ",IF(OR(SUM(Screen.last!A1:C3)-Screen.last!B2=3,AND(Screen.last!B2=1,SUM(Screen.last!A1:C3)-Screen.last!B2=2)),1,0))\")";
        assert!(life.ends_with(tail), "Life's rule: {life}");
        assert!(gun.ends_with(tail), "the gun's rule: {gun}");
        assert!(gun.contains("=IF(Clock!$B$1=1,Seed!B2,IF(OR("));
        assert_eq!(gun, format!("(formula \"Screen\" \"B2:LG199\" \"{RULE}\")"));
    }

    // ---- ENGINE.2: the plane is the record of the same window, byte for value ----

    /// A value of the record as `docs/SPEC.md` section 3.1 reads it into the plane, from the
    /// record's spelling alone: a whole number from 0 to 254 is itself, and any other value,
    /// a fraction, a number past 254, a text, a truth value, an error, is 255.
    fn record_byte(v: &Form) -> u8 {
        match v {
            Form::Sym(s) if s == "true" || s == "false" => 255,
            Form::Sym(s) => {
                let n: f64 = s
                    .parse()
                    .unwrap_or_else(|_| panic!("the record holds {s}, which is no value"));
                if (0.0..=254.0).contains(&n) && n.fract() == 0.0 {
                    n as u8
                } else {
                    255
                }
            }
            Form::Str(_) | Form::List(_) => 255,
        }
    }

    /// The bytes the record of a window says the plane holds (section 3.1, section 13): a
    /// `cell` row's value, a formula's `value` row; an absent cell, and a formula with no
    /// value row, 0.
    fn record_bytes(c: &Cartridge, sheet: &str, w: Rect) -> Vec<u8> {
        let text = match c.view("grid", sheet, Some(&spell(w))) {
            Ok(Viewed::Text(t)) => t,
            other => panic!("the record of {sheet}!{}: {other:?}", spell(w)),
        };
        let width = (w.3 - w.1 + 1) as usize;
        let mut out = vec![0u8; width * (w.2 - w.0 + 1) as usize];
        for form in read_forms(&text).expect("the record reads") {
            let Form::List(l) = &form else { continue };
            let [Form::Sym(head), Form::Str(_), Form::Str(addr), value] = l.items.as_slice() else {
                continue;
            };
            if head != "cell" && head != "value" {
                continue;
            }
            let a = parse_a1_range(addr).expect("a cell's address");
            out[(a.top - w.0) as usize * width + (a.left - w.1) as usize] = record_byte(value);
        }
        out
    }

    fn plane_of(c: &Cartridge, sheet: &str, w: Rect) -> Vec<u8> {
        match c.view("plane", sheet, Some(&spell(w))) {
            Ok(Viewed::Bytes(b)) => b,
            other => panic!("the plane of {sheet}!{}: {other:?}", spell(w)),
        }
    }

    /// The plane of a window held to the record of the same window, byte for value, the
    /// first cell where they differ named.
    fn plane_is_record(c: &Cartridge, sheet: &str, w: Rect, at: &str) {
        let (plane, record) = (plane_of(c, sheet, w), record_bytes(c, sheet, w));
        assert_eq!(
            plane.len(),
            record.len(),
            "{at}: the window {sheet}!{}",
            spell(w)
        );
        let width = (w.3 - w.1 + 1) as usize;
        if let Some(i) = plane.iter().zip(&record).position(|(p, r)| p != r) {
            panic!(
                "{at}: in the window {sheet}!{}, {} holds {} in the plane and {} by the record",
                spell(w),
                address(w.0 + (i / width) as u32, w.1 + (i % width) as u32),
                plane[i],
                record[i]
            );
        }
    }

    /// `ENGINE.2`'s equality (`docs/SPEC.md` section 13) over the test card, every frame from 0
    /// to 24: the window the Camera places, read off the Camera's own record, which pans one
    /// column a frame and wraps after 21; the Screen's whole extent; a window past it; and
    /// the twin's window. At frame 5, a value, a formula and a derived row written inside
    /// the window between two steps, each held at once, and a derived row refused. Every arm
    /// of section 3.1 is reached: a color, a byte past the palette, 255 for every other
    /// kind of value, 0 for an empty cell and for a formula with no value.
    #[test]
    fn the_test_card_s_plane_is_its_record_every_frame() {
        let Some(card) = testcard() else {
            return;
        };
        let mut c =
            Cartridge::load(&card, "testcard.vla", card.len()).expect("the test card loads");
        let mut seen = std::collections::BTreeSet::new();
        for frame in 0..=24u32 {
            let camera = record_bytes(&c, "Camera", (1, 2, 2, 2));
            let (row, col) = (u32::from(camera[0]), u32::from(camera[1]));
            let pan = if frame == 0 { 1 } else { 1 + frame % 21 };
            assert_eq!((row, col), (1, pan), "the Camera at frame {frame}");
            let window = (row, col, row + 23, col + 39);
            let at = format!("frame {frame}");
            plane_is_record(&c, "Screen", window, &at);
            seen.extend(plane_of(&c, "Screen", window));
            plane_is_record(&c, "Screen", (1, 1, 22, 56), &format!("{at}, the extent"));
            plane_is_record(
                &c,
                "Screen",
                (20, 50, 26, 60),
                &format!("{at}, past the extent"),
            );
            plane_is_record(&c, "Screen.last", window, &format!("{at}, the twin"));
            if frame == 5 {
                for (row, what) in [
                    (
                        format!("(cell \"Screen\" \"{}\" 200)", address(3, col + 2)),
                        "a value",
                    ),
                    (
                        format!(
                            "(formula \"Screen\" \"{}\" \"=Clock!$B$1\")",
                            address(4, col + 2)
                        ),
                        "a formula",
                    ),
                    (
                        format!("(derived \"Screen\" \"{}\" 3)", address(5, col + 2)),
                        "a derived row",
                    ),
                ] {
                    c.write(&row).unwrap_or_else(|e| panic!("{row}: {e:?}"));
                    let at = format!("frame 5, after {what} written");
                    plane_is_record(&c, "Screen", window, &at);
                    plane_is_record(&c, "Screen", (1, 1, 22, 56), &at);
                }
                let refused = format!("(derived \"Screen\" \"{}\" 3)", address(13, col));
                assert!(c.write(&refused).is_err(), "{refused} lands on a formula");
                plane_is_record(&c, "Screen", window, "frame 5, after a derived row refused");
            }
            assert!(c.step(0).done, "frame {} completes", frame + 1);
        }
        for b in [0u8, 1, 15, 16, 100, 254, 255] {
            assert!(
                seen.contains(&b),
                "the windows never held the byte {b}: {seen:?}"
            );
        }
    }

    /// The same equality over Life, the engine's own cartridge, whose whole window's record
    /// is tens of megabytes, 62,964 formula rows of some 430 characters each: its four
    /// corners, each crossing the edge of the Screen's extent into the dead border, and a
    /// band of two rows across its whole width, at frame 0, where no formula has a value,
    /// and at frame 1, the soup.
    #[test]
    fn life_s_plane_is_its_record_at_its_corners_and_a_band() {
        let Some(life) = life() else {
            return;
        };
        let mut c = Cartridge::load(&life, "life.vla", life.len()).expect("Life loads");
        let windows = [
            (1, 1, 20, 20),
            (1, 301, 20, 320),
            (181, 1, 200, 20),
            (181, 301, 200, 320),
            (100, 1, 101, 320),
        ];
        for frame in 0..=1 {
            for w in windows {
                plane_is_record(&c, "Screen", w, &format!("Life, frame {frame}"));
            }
            if frame == 0 {
                assert!(c.step(0).done, "Life's frame 1 completes");
            }
        }
        let live: usize = windows
            .iter()
            .map(|&w| {
                plane_of(&c, "Screen", w)
                    .iter()
                    .filter(|&&b| b == 1)
                    .count()
            })
            .sum();
        assert!(live > 0, "the soup reached none of the windows");
    }

    /// The third projection (`REPO.4`, the pin at `vla-lang` 0.9.3, Frazaro's
    /// `KERNEL.37`): a window's `values` is its `grid` record without the
    /// `formula` rows, every other row as the record prints it, each
    /// formula's `value` row among them, before the first step and after it;
    /// the engine passes a projection's name to the language as it stands
    /// (`docs/SPEC.md` section 4.5, corrected 2026-10-14), and a projection the
    /// grid does not have is refused naming the three. A cartridge of its
    /// own, so the test travels with the package.
    #[test]
    fn a_window_s_values_are_its_record_without_its_formulas() {
        let text = concat!(
            "(cartridge \"values\"\n",
            "  (spec 3)\n",
            "  (title \"Values\")\n",
            "  (rate 30)\n",
            "  (screen grid 4 2)\n",
            "  (seed 1))\n",
            "(sheet \"Screen\" visible)\n",
            "(sheet \"Board\" visible)\n",
            "(cell \"Board\" \"A1\" 7)\n",
            "(formula \"Screen\" \"A1:D2\" \"=Board!$A$1+Clock!$B$1*COLUMN()\")\n",
        );
        let mut c = Cartridge::load(text, "values.vla", text.len()).expect("the cartridge loads");
        let record = |c: &Cartridge, projection: &str| match c.view(projection, "Screen", None) {
            Ok(Viewed::Text(t)) => t,
            Ok(Viewed::Bytes(_)) => panic!("{projection}: bytes, where a record is text"),
            Err(r) => panic!("{projection}: {} {}", r.id, r.text),
        };
        for frame in 0..=2u32 {
            if frame > 0 {
                assert!(c.step(0).done, "frame {frame}");
            }
            let grid = record(&c, "grid");
            let values = record(&c, "values");
            assert!(
                grid.lines().any(|l| l.starts_with("(formula ")),
                "frame {frame}: the record holds the Screen's formulas:\n{grid}"
            );
            let without: Vec<&str> = grid
                .lines()
                .filter(|l| !l.starts_with("(formula "))
                .collect();
            assert_eq!(
                values.lines().collect::<Vec<_>>(),
                without,
                "frame {frame}: the values are the record without its formulas"
            );
            if frame > 0 {
                let d1 = format!("(value \"Screen\" \"D1\" {})", 7 + 4 * frame);
                assert!(values.contains(&d1), "frame {frame}: no {d1}:\n{values}");
            }
        }
        let Err(refused) = c.view("photo", "Screen", None) else {
            panic!("a projection the grid does not have was answered");
        };
        assert_eq!(refused.id, "view-projection-unknown");
        assert!(refused.text.contains("values"), "{}", refused.text);
    }

    // ---- CART.2: Sand, the first game ----

    /// Sand (CART.2): a falling-sand toy, the floors' third fixture, read from
    /// the repository at run time.
    fn sand_text() -> Option<String> {
        crate::repository::read("sand/sand.vla")
    }

    use crate::sand;

    /// One of Sand's sheets whole, 320 by 200, as the plane reads it.
    fn sand_plane(c: &Cartridge, sheet: &str) -> Vec<u8> {
        match c.view("plane", sheet, Some("A1:LH200")) {
            Ok(Viewed::Bytes(b)) => b,
            other => panic!("the {sheet}'s plane: {other:?}"),
        }
    }

    /// Where a plane first differs from the hand-written sand, by its cell.
    fn sand_differs(got: &[u8], want: &[u8]) -> Option<String> {
        got.iter().zip(want).position(|(a, b)| a != b).map(|i| {
            format!(
                "{} reads {} where the hand-written sand holds {}",
                address((i / sand::W + 1) as u32, (i % sand::W + 1) as u32),
                got[i],
                want[i]
            )
        })
    }

    /// Each value row of a sheet's window, by its address.
    fn sand_values(
        c: &Cartridge,
        sheet: &str,
        window: &str,
    ) -> std::collections::HashMap<String, String> {
        let Ok(Viewed::Text(record)) = c.view("grid", sheet, Some(window)) else {
            panic!("the {sheet}'s record");
        };
        let head = format!("(value \"{sheet}\" \"");
        record
            .lines()
            .filter_map(|l| l.strip_prefix(head.as_str()))
            .filter_map(|rest| rest.split_once("\" "))
            .map(|(addr, v)| (addr.to_string(), v.trim_end_matches(')').to_string()))
            .collect()
    }

    /// The Screen, the Stay sheet and the Side sheet after a frame, each held
    /// to the hand-written sand's.
    fn sand_holds(c: &Cartridge, frame: usize, want: &[u8], stay: &[u8], side: &[u8]) {
        for (sheet, plane) in [("Screen", want), ("Stay", stay), ("Side", side)] {
            if let Some(d) = sand_differs(&sand_plane(c, sheet), plane) {
                panic!("the {sheet} sheet at frame {frame}: {d}");
            }
        }
    }

    /// Sand's opening held to the hand-written sand: the Screen, the Stay
    /// sheet and the Side sheet at every frame, every grain of each material
    /// kept, the Tally the last frame's sums, and the rule one fill a formula,
    /// which decision 2 asks of every board (a fill a row made 398 shapes, and
    /// a frame's start 369 ms). The opening rains sand and water, half the
    /// soup's grains each (decision 19). The toy steps at a rate of 60 and
    /// reads its brush from the Gate's three columns since the playtest pass
    /// (2026-10-12).
    #[test]
    fn sand_s_opening_is_the_hand_written_sand_and_keeps_every_grain() {
        let Some(text) = sand_text() else {
            return;
        };
        let mut c = Cartridge::load(&text, "sand.vla", text.len()).expect("Sand loads");
        assert_eq!(c.row(1), "(cartridge 1 \"Sand\" plane 320 200 60)");
        let (cells, shapes) = c.machine().formulas();
        assert_eq!(
            shapes, 15,
            "one fill a formula: Parity, the Brush's four, the Gate's three, State, Stay, Side, the Screen's two and the Tally's two"
        );
        assert!(
            c.describe()
                .contains(&format!("(budget 60 {cells} {} 2000000)\n", cells * 60)),
            "{}",
            c.describe()
        );
        let mut want = sand::opening(1);
        let (_, mut stay, mut side) = sand::step(&sand::empty(sand::SAND), None, sand::SAND);
        let (mut last, mut last_side) = (sand::empty(sand::EMPTY), side.clone());
        for frame in 1..=4 {
            if frame > 1 {
                let before = sand::counts(&want);
                (last, last_side) = (want.clone(), side.clone());
                (want, stay, side) = sand::step(&want, None, sand::SAND);
                assert_eq!(
                    sand::counts(&want),
                    before,
                    "frame {frame} keeps every grain of each material"
                );
            }
            assert!(c.step(0).done, "Sand's frame {frame} completes");
            sand_holds(&c, frame, &want, &stay, &side);
        }
        let n = sand::counts(&want);
        assert!(
            n[sand::SAND as usize] > 3_000 && n[sand::WATER as usize] > 3_000,
            "the soup is three eighths of the board's top third, half of it water: {n:?}"
        );
        // The Tally, computed at frame 4 from the twins, holds frame 3's sums.
        let tally = sand_values(&c, "Tally", "A2:B199");
        for row in sand::TOP..=sand::BOTTOM {
            let (codes, occupied) = sand::tally(&last, &last_side, row);
            assert_eq!(tally[&format!("A{row}")], codes.to_string(), "Tally!A{row}");
            assert_eq!(
                tally[&format!("B{row}")],
                occupied.to_string(),
                "Tally!B{row}"
            );
        }
    }

    /// One frame of a person's hand on Sand: the pointer's column and row, the
    /// left and right buttons, the wheel's notches and the key pressed.
    type Gesture = ((u32, u32), u32, u32, i32, &'static str);

    /// One gesture written to Sand's Input sheet, and the frame stepped: the
    /// material picked and the brush's radius moved as the cartridge moves
    /// them, and the disc the hand-written sand paints this frame, if any.
    fn sand_gesture(
        c: &mut Cartridge,
        frame: usize,
        &((col, row), left, right, notches, key): &Gesture,
        material: &mut u8,
        radius: &mut i64,
    ) -> Option<sand::Brush> {
        *material = match key {
            "1" => sand::SAND,
            "2" => sand::WALL,
            "3" => sand::WATER,
            "0" => sand::EMPTY,
            _ => *material,
        };
        *radius = (*radius - i64::from(notches)).clamp(1, 8);
        let code = match key {
            "" => String::new(),
            k => format!("Digit{k}"),
        };
        c.write(&input_rows(
            &[],
            (col, row),
            [left, right, 0],
            notches,
            (key, code.as_str()),
        ))
        .expect("the Input sheet takes the host's rows");
        assert!(c.step(0).done, "frame {frame} completes");
        assert_eq!(
            value_of(c, "Brush", "B3"),
            radius.to_string(),
            "the radius at frame {frame}"
        );
        (left + right > 0 && col > 0 && row > 0).then_some(sand::Brush {
            row: i64::from(row),
            col: i64::from(col),
            radius: *radius,
            material: if right == 1 { sand::EMPTY } else { *material },
        })
    }

    /// A replay of Sand on the hand-written sand (CART.2's second slice), the
    /// brush as `sand_gesture` reads it: the Input sheet's cells as the
    /// replay's rows leave them, since a replay logs a cell only in the frame
    /// it changes; the material and the radius as the State and the Brush keep
    /// them, sand and 3 at the first frame, then a key's pick and the wheel's
    /// notches; the disc the left or the right button paints while the
    /// pointer is over the Screen, empty under the right; and the board, the
    /// opening from the Clock's seed at the first frame. Each frame's Screen
    /// is held to it.
    #[derive(Default)]
    struct SandHand {
        input: std::collections::HashMap<String, Form>,
        material: u8,
        radius: i64,
        board: Vec<u8>,
        painted: usize,
    }

    impl SandHand {
        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            for row in rows {
                if let Form::List(l) = row {
                    if let [Form::Sym(head), Form::Str(sheet), Form::Str(addr), value] =
                        l.items.as_slice()
                    {
                        if head == "cell" && sheet == "Input" {
                            self.input.insert(addr.clone(), value.clone());
                        }
                    }
                }
            }
            let number = |addr: &str| match self.input.get(addr) {
                Some(Form::Sym(n)) => n.parse::<f64>().expect("a number in the Input sheet"),
                _ => 0.0,
            };
            let (col, row, left, right, wheel) = (
                number("B11"),
                number("B12"),
                number("B13"),
                number("B14"),
                number("B16"),
            );
            let key = match self.input.get("B17") {
                Some(Form::Str(k)) => k.clone(),
                _ => String::new(),
            };
            if frame == 1 {
                let seed = value_of(c, "Clock", "B3").parse().expect("the seed");
                (self.material, self.radius) = (sand::SAND, 3);
                self.board = sand::opening(seed);
            } else {
                self.material = match key.as_str() {
                    "1" => sand::SAND,
                    "2" => sand::WALL,
                    "3" => sand::WATER,
                    "0" => sand::EMPTY,
                    _ => self.material,
                };
                self.radius = (self.radius - wheel as i64).clamp(1, 8);
                let brush = (left + right > 0.0 && col > 0.0 && row > 0.0).then_some(sand::Brush {
                    row: row as i64,
                    col: col as i64,
                    radius: self.radius,
                    material: if right == 1.0 {
                        sand::EMPTY
                    } else {
                        self.material
                    },
                });
                self.painted += usize::from(brush.is_some());
                self.board = sand::step(&self.board, brush.as_ref(), self.material).0;
            }
            if let Some(d) = sand_differs(&sand_plane(c, "Screen"), &self.board) {
                panic!("Sand's replay, frame {frame}: {d}");
            }
        }
    }

    /// A session of the brush, frame by frame, each frame held to the
    /// hand-written sand: the left button paints the material picked, the
    /// right paints empty, the wheel sizes the disc from 1 to 8, the keys 1,
    /// 2 and 0 pick sand, wall and empty, the floor shows the pick, and a
    /// button held with the pointer off the Screen paints nothing. A frame with
    /// no paint keeps every grain.
    #[test]
    fn sand_paints_with_the_left_button_erases_with_the_right_and_the_wheel_sizes_the_brush() {
        let Some(text) = sand_text() else {
            return;
        };
        let mut c = Cartridge::load(&text, "sand.vla", text.len()).expect("Sand loads");
        assert!(c.step(0).done, "frame 1, the soup");
        let mut want = sand::opening(1);
        let session: [Gesture; 9] = [
            ((100, 60), 1, 0, 0, ""),
            ((104, 62), 1, 0, -2, ""),
            ((150, 120), 0, 1, 0, ""),
            ((150, 120), 0, 0, 0, "2"),
            ((60, 40), 1, 0, 1, ""),
            ((318, 199), 1, 0, 9, ""),
            ((60, 40), 0, 0, 0, "0"),
            ((200, 100), 1, 0, 0, ""),
            ((0, 0), 1, 0, -20, "1"),
        ];
        let (mut material, mut radius) = (sand::SAND, 3i64);
        let mut painted = 0;
        for (i, gesture) in session.iter().enumerate() {
            let frame = i + 2;
            let brush = sand_gesture(&mut c, frame, gesture, &mut material, &mut radius);
            let before = sand::counts(&want);
            want = sand::step(&want, brush.as_ref(), material).0;
            if let Some(d) = sand_differs(&sand_plane(&c, "Screen"), &want) {
                panic!("frame {frame}, the brush {brush:?}: {d}");
            }
            if brush.is_some() {
                painted += 1;
            } else {
                assert_eq!(
                    sand::counts(&want),
                    before,
                    "frame {frame} keeps every grain"
                );
            }
        }
        assert_eq!(painted, 6, "six frames painted");
    }

    /// Water (CART.2's third slice, decision 21), on a board that opens empty:
    /// Sand's rows with the soup's two thresholds at 0, its rule as it stands.
    /// The key 3 picks water and the floor shows it; a disc of water falls and
    /// spreads along the floor; the right button erases water; and a lone
    /// grain of water painted against the left wall falls to the floor and
    /// shimmers there, out and back each frame, since water never settles.
    /// Every frame the Screen, Stay and Side are the hand-written sand's, and
    /// a frame with no paint keeps every material.
    #[test]
    fn sand_s_water_falls_spreads_is_erased_and_never_settles() {
        let Some(sand_cartridge) = sand_text() else {
            return;
        };
        let (sand_under, water_under) = ("<12582911,2,", "<25165822,3,0");
        assert_eq!(
            (
                sand_cartridge.matches(sand_under).count(),
                sand_cartridge.matches(water_under).count()
            ),
            (1, 1),
            "the opening's two thresholds, once each"
        );
        let text = sand_cartridge
            .replace(sand_under, "<0,2,")
            .replace(water_under, "<0,3,0");
        let mut c = Cartridge::load(&text, "sand.vla", text.len()).expect("the empty Sand loads");
        let (_, mut stay, mut side) = sand::step(&sand::empty(sand::SAND), None, sand::SAND);
        let mut want = sand::empty(sand::SAND);
        assert!(c.step(0).done, "frame 1, the board empty");
        sand_holds(&c, 1, &want, &stay, &side);
        // The pointer on the wall's column B with a radius of 1 covers the one
        // cell of the interior beside it, C197: a lone grain against the wall.
        let session: [Gesture; 22] = [
            ((0, 0), 0, 0, 0, "3"),
            ((160, 194), 1, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((160, 197), 0, 1, 0, ""),
            ((0, 0), 0, 0, 2, ""),
            ((2, 197), 1, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
            ((0, 0), 0, 0, 0, ""),
        ];
        let (mut material, mut radius) = (sand::SAND, 3i64);
        let water = |b: &[u8]| sand::counts(b)[sand::WATER as usize];
        let mut wall = Vec::new();
        for (i, gesture) in session.iter().enumerate() {
            let frame = i + 2;
            let brush = sand_gesture(&mut c, frame, gesture, &mut material, &mut radius);
            let before = sand::counts(&want);
            (want, stay, side) = sand::step(&want, brush.as_ref(), material);
            sand_holds(&c, frame, &want, &stay, &side);
            match (frame, brush) {
                (3, _) => assert!(water(&want) > 20, "frame 3 paints a disc of water"),
                (6, _) => assert!(
                    water(&want) < before[sand::WATER as usize],
                    "frame 6 erases water"
                ),
                (8, _) => assert_eq!(
                    want[sand::at(197, 3)],
                    sand::WATER,
                    "frame 8 paints a lone grain against the wall"
                ),
                (_, None) => assert_eq!(
                    sand::counts(&want),
                    before,
                    "frame {frame} keeps every material"
                ),
                (_, Some(b)) => panic!("frame {frame} paints, unplanned: {b:?}"),
            }
            assert_eq!(
                want[sand::at(sand::H, sand::LEFT)],
                sand::WATER,
                "the floor shows water, picked at frame 2, at frame {frame}"
            );
            wall.push((want[sand::at(199, 3)], want[sand::at(199, 4)]));
        }
        // The lone grain reaches the floor at frame 10 and moves each frame
        // after it: right from the wall, then back, a shimmer with no end.
        let after: Vec<_> = wall[8..].to_vec();
        assert!(
            after.len() >= 8
                && after.iter().enumerate().all(|(k, &cells)| cells
                    == if k % 2 == 0 {
                        (sand::WATER, sand::EMPTY)
                    } else {
                        (sand::EMPTY, sand::WATER)
                    }),
            "the grain against the wall shimmers on the floor: {after:?}"
        );
    }

    // ---- CART.4: Kairos, the stacking game ----

    /// Kairos (CART.4): the stacking game, the first game with a goal, a win
    /// and a loss, read from the repository at run time.
    fn kairos() -> Option<String> {
        crate::repository::read("kairos/kairos.vla")
    }

    use crate::kairos::{self, End, Game, Phase, Settings};

    /// One frame's Input rows as the host writes them: the stop's button, a,
    /// and the minor prize's, b, both player 1's (the Input sheet's B5 and B6).
    fn kairos_inputs(stop: bool, take: bool) -> String {
        let mut held = Vec::new();
        if stop {
            held.push((4, 0));
        }
        if take {
            held.push((5, 0));
        }
        input_rows(&held, (0, 0), [0, 0, 0], 0, ("", ""))
    }

    /// Each cell of a sheet's window by its address: a value cell's value or
    /// a formula's last value, as the record spells it, a text unquoted.
    fn kairos_cells(
        c: &Cartridge,
        sheet: &str,
        window: &str,
    ) -> std::collections::HashMap<String, String> {
        record_cells(c, "grid", sheet, window)
    }

    /// Each cell of a sheet's window by its address through a projection,
    /// `grid` or `values`: a value cell's value or a formula's last value, as
    /// the record spells it, a text unquoted.
    fn record_cells(
        c: &Cartridge,
        projection: &str,
        sheet: &str,
        window: &str,
    ) -> std::collections::HashMap<String, String> {
        let Ok(Viewed::Text(record)) = c.view(projection, sheet, Some(window)) else {
            panic!("the {sheet}'s record");
        };
        let mut out = std::collections::HashMap::new();
        for line in record.lines() {
            for head in [
                format!("(value \"{sheet}\" \""),
                format!("(cell \"{sheet}\" \""),
            ] {
                if let Some((addr, v)) = line
                    .strip_prefix(head.as_str())
                    .and_then(|rest| rest.split_once("\" "))
                {
                    let v = v.trim_end_matches(')').trim_matches('"');
                    out.insert(addr.to_string(), v.to_string());
                }
            }
        }
        out
    }

    /// What the bot does in one game: the level it misses at, the levels it
    /// stops half over the row beneath, whether it takes the minor prize, how
    /// many frames into a place it waits before it presses, and how many
    /// moves a row makes before the bot may stop it, at least one.
    #[derive(Clone, Copy, Default)]
    struct KairosPlan {
        miss_at: Option<usize>,
        partial_at: &'static [usize],
        take_minor: bool,
        late: u32,
        travel: u32,
    }

    /// A player that watches the game by hand after each frame and presses as
    /// a person would, a key down for one frame and up the next: on the place
    /// its plan means, after the row has moved once; at the offer, and after a
    /// game's end, once it has waited.
    struct KairosBot {
        plans: Vec<KairosPlan>,
        game: usize,
        stop: bool,
        take: bool,
        waited: u32,
    }

    impl KairosBot {
        fn new(plans: Vec<KairosPlan>) -> KairosBot {
            KairosBot {
                plans,
                game: 1,
                stop: false,
                take: false,
                waited: 0,
            }
        }

        fn decide(&mut self, g: &Game) -> (bool, bool) {
            let plan = self.plans.get(self.game - 1).copied();
            let (mut stop, mut take) = (false, false);
            match (g.phase, plan) {
                (Phase::Sliding, Some(p)) if g.frame > 0 => {
                    let row = g.row();
                    let over = row & g.beneath;
                    let period = g.settings.period[g.level - 1];
                    let want = if p.miss_at == Some(g.level) {
                        over == 0
                    } else if p.partial_at.contains(&g.level) {
                        over != 0 && over != row
                    } else {
                        over == row
                    };
                    let place = g.since % period;
                    stop = g.since >= period * p.travel.max(1)
                        && want
                        && place >= p.late.min(period - 1)
                        && !self.stop;
                }
                (Phase::Offer, Some(p)) => {
                    self.waited += 1;
                    if self.waited > 30 && !self.stop && !self.take {
                        if p.take_minor {
                            take = true;
                        } else {
                            stop = true;
                        }
                    }
                }
                (Phase::Over, Some(_)) if g.ready() => {
                    self.waited += 1;
                    if self.waited > 20 && !self.stop {
                        stop = true;
                        self.game += 1;
                    }
                }
                _ => {}
            }
            if g.phase == Phase::Sliding || g.phase == Phase::Stopped {
                self.waited = 0;
            }
            (self.stop, self.take) = (stop, take);
            (stop, take)
        }
    }

    /// One frame of Kairos held to the game by hand: the board through the
    /// plane projection, the cells of the State the game keeps, and the four
    /// voices.
    fn kairos_holds(c: &Cartridge, g: &Game, frame: u32, upright: bool) {
        let window = if upright { "A1:G15" } else { "A1:O7" };
        let board = match c.view("plane", "Screen", Some(window)) {
            Ok(Viewed::Bytes(b)) => b,
            other => panic!("the board: {other:?}"),
        };
        let want = if upright {
            g.board_upright()
        } else {
            g.board()
        };
        let width = if upright {
            kairos::COLUMNS
        } else {
            kairos::LEVELS
        };
        if let Some(i) = board.iter().zip(&want).position(|(a, b)| a != b) {
            panic!(
                "frame {frame}: the board's {} reads {} where the game by hand holds {} ({:?}, level {}, {} frames into the phase)",
                address((i / width + 1) as u32, (i % width + 1) as u32),
                board[i],
                want[i],
                g.phase,
                g.level,
                g.since
            );
        }
        let st = kairos_cells(c, "State", "B1:B26");
        let num = |a: &str| {
            st.get(a)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        let mut held = vec![
            ("B1, the phase", num("B1"), f64::from(g.phase.code())),
            (
                "B2, the frames since it began",
                num("B2"),
                f64::from(g.since),
            ),
            ("B3, the level", num("B3"), g.level as f64),
            ("B4, the width", num("B4"), f64::from(g.width)),
            ("B5, the left end", num("B5"), f64::from(g.left)),
            ("B6, the direction", num("B6"), f64::from(g.direction)),
            (
                "B17, what stayed",
                num("B17"),
                f64::from(g.beneath.count_ones()),
            ),
            ("B22, where it stopped", num("B22"), f64::from(g.stopped)),
            ("B25, the result", num("B25"), f64::from(g.end.code())),
            ("B26, the games", num("B26"), f64::from(g.games)),
        ];
        if let Some((first, last)) = kairos::ends(g.beneath) {
            held.push(("B23, the run's first", num("B23"), f64::from(first)));
            held.push(("B24, the run's last", num("B24"), f64::from(last)));
        }
        for (what, got, want) in held {
            assert!(
                got == want,
                "frame {frame}: State!{what} is {got}, the game by hand's {want}"
            );
        }
        let au = kairos_cells(c, "Audio", "B2:D5");
        for (k, v) in g.voices().iter().enumerate() {
            let r = k + 2;
            let wave = au.get(&format!("B{r}")).cloned().unwrap_or_default();
            let number = |col: &str| {
                au.get(&format!("{col}{r}"))
                    .and_then(|x| x.parse::<f64>().ok())
                    .unwrap_or(f64::NAN)
            };
            let (note, volume) = (number("C"), number("D"));
            assert!(
                wave == v.wave && note == v.note && volume == v.volume,
                "frame {frame}: voice {} is {wave} {note} {volume}, the game by hand's {} {} {}",
                k + 1,
                v.wave,
                v.note,
                v.volume
            );
        }
    }

    /// The Tally, the game by hand's counts: at a session's end, or at every
    /// frame of a replay.
    fn kairos_tally_holds(c: &Cartridge, g: &Game) {
        let t = kairos_cells(c, "Tally", "A1:D23");
        let num = |a: &str| {
            t.get(a)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        for lv in 1..=kairos::LEVELS {
            let r = lv + 1;
            let got = [
                num(&format!("B{r}")),
                num(&format!("C{r}")),
                num(&format!("D{r}")),
            ];
            let want = [g.reached[lv - 1], g.stacked[lv - 1], g.fell[lv - 1]].map(f64::from);
            assert_eq!(
                got, want,
                "frame {}: the Tally's level {lv}: reached, stacked, fell",
                g.frame
            );
        }
        let got = ["B18", "B19", "B20", "B21", "B22", "B23"].map(num);
        let want = [g.games, g.presses, g.moves, g.minors, g.majors, g.falls].map(f64::from);
        assert_eq!(
            got, want,
            "frame {}: the Tally's games, presses, moves, minor prizes, major prizes and falls",
            g.frame
        );
    }

    /// A replay of Kairos on the game by hand (CART.4's second slice): the
    /// Input sheet's cells as the replay's rows leave them, since a replay
    /// logs a cell only in the frame it changes; the stop's button held while
    /// a, select or the left button is down (the State's B8, their `MAX`) and
    /// the minor prize's while b is. Each frame's board, State, voices and
    /// Tally are held to the game by hand, and each game's end is kept.
    struct KairosHand {
        input: std::collections::HashMap<String, Form>,
        game: Game,
        ends: Vec<(End, usize)>,
    }

    impl KairosHand {
        fn new() -> KairosHand {
            KairosHand {
                input: std::collections::HashMap::new(),
                game: Game::new(Settings::default()),
                ends: Vec::new(),
            }
        }

        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            for row in rows {
                if let Form::List(l) = row {
                    if let [Form::Sym(head), Form::Str(sheet), Form::Str(addr), value] =
                        l.items.as_slice()
                    {
                        if head == "cell" && sheet == "Input" {
                            self.input.insert(addr.clone(), value.clone());
                        }
                    }
                }
            }
            let down = |addr: &str| matches!(self.input.get(addr), Some(Form::Sym(n)) if n == "1");
            let (held, take) = (down("B5") || down("B10") || down("B13"), down("B6"));
            self.game.step(held, take);
            if self.game.phase == Phase::Over && self.game.since == 0 {
                self.ends.push((self.game.end, self.game.level));
            }
            kairos_holds(c, &self.game, frame, false);
            kairos_tally_holds(c, &self.game);
        }
    }

    /// What a session of Kairos did: each game's end with its level, and how
    /// often a row turned at the board's last column and at its first, so that
    /// a session can say its rows traveled the whole board.
    struct KairosRun {
        cartridge: Cartridge,
        game: Game,
        ends: Vec<(End, usize)>,
        turns: [u32; 2],
    }

    /// Kairos played by the bot over a cartridge's text for a number of
    /// frames, every frame held: a person's edits written before the first
    /// frame, and the Write sheet's rows issued before each frame as the host
    /// issues them.
    fn kairos_session(
        text: &str,
        settings: Settings,
        edits: &[&str],
        plans: Vec<KairosPlan>,
        frames: u32,
        upright: bool,
    ) -> KairosRun {
        let mut c = Cartridge::load(text, "kairos.vla", text.len()).expect("Kairos loads");
        for e in edits {
            assert_eq!(c.write(e), Ok(1), "{e}");
        }
        let mut g = Game::new(settings);
        let mut bot = KairosBot::new(plans);
        let mut pending: Vec<String> = Vec::new();
        let (mut ends, mut turns) = (Vec::new(), [0u32; 2]);
        for frame in 1..=frames {
            let (stop, take) = bot.decide(&g);
            for row in pending.drain(..) {
                c.write(&row)
                    .unwrap_or_else(|e| panic!("frame {frame}: {row}: {e:?}"));
            }
            c.write(&kairos_inputs(stop, take))
                .expect("the Input sheet takes the host's rows");
            assert!(c.step(0).done, "frame {frame} completes");
            pending = derived_rows(&c);
            let was = g.direction;
            g.step(stop, take);
            if g.moved && g.direction != was {
                turns[usize::from(g.direction == 1)] += 1;
            }
            if g.phase == Phase::Over && g.since == 0 {
                ends.push((g.end, g.level));
            }
            kairos_holds(&c, &g, frame, upright);
        }
        KairosRun {
            cartridge: c,
            game: g,
            ends,
            turns,
        }
    }

    /// Four games of Kairos played by the bot, every frame held to the game by
    /// hand (decision 11 of the second scoping): the major prize won, every
    /// row bouncing off both ends of the board before its stop; a fall at
    /// level 6, after stops half over the row beneath at levels 2 and 5; the
    /// minor prize taken; and a fall at level 13 after going on past the minor
    /// prize. Then the Tally is the game's, and the tower cleared after the
    /// last game's hold. The plan is the one the scoping measured.
    #[test]
    fn kairos_plays_four_games_every_frame_the_game_by_hand() {
        let Some(kairos) = kairos() else {
            return;
        };
        let c = Cartridge::load(&kairos, "kairos.vla", kairos.len()).expect("Kairos loads");
        assert_eq!(c.row(1), "(cartridge 1 \"Kairos\" plane 15 7 60)");
        assert_eq!(
            c.machine().formulas(),
            (350, 64),
            "350 formula cells in 64 shapes, the State's 31 cells each its own"
        );
        let plans = vec![
            KairosPlan {
                travel: 13,
                ..KairosPlan::default()
            },
            KairosPlan {
                miss_at: Some(6),
                partial_at: &[2, 5],
                ..KairosPlan::default()
            },
            KairosPlan {
                take_minor: true,
                ..KairosPlan::default()
            },
            KairosPlan {
                miss_at: Some(13),
                partial_at: &[3],
                ..KairosPlan::default()
            },
        ];
        let run = kairos_session(&kairos, Settings::default(), &[], plans, 4_500, false);
        assert_eq!(
            run.ends,
            [
                (End::Major, 15),
                (End::Fell, 6),
                (End::Minor, 11),
                (End::Fell, 13)
            ]
        );
        assert!(
            run.turns[0] >= 15 && run.turns[1] >= 15,
            "every row of the first game turned at the board's last column and at its first: {:?}",
            run.turns
        );
        kairos_tally_holds(&run.cartridge, &run.game);
        assert!(
            run.game.tower.iter().all(|&m| m == 0),
            "the tower cleared after the last game's hold"
        );
    }

    /// The cabinet's rigging, in the open (decision 5): a person's edit sets
    /// level 2's window, and the bot presses a number of frames into a place of
    /// ten, over the row beneath. A press in the window's frames stops the row
    /// where it stands; a press on the frame after them, or later, stops it a
    /// column on, so a light falls. Under the honest window, its period, the
    /// late press stops the row where it stands. Every frame is held to the
    /// game by hand given the same window.
    #[test]
    fn kairos_s_window_rigged_in_the_open_stops_the_row_a_column_on() {
        let Some(kairos) = kairos() else {
            return;
        };
        // (the window, the frames into a place the press comes, the lights that fall)
        let cases: [(u32, u32, u32); 4] = [(1, 4, 1), (2, 2, 1), (2, 1, 0), (10, 4, 0)];
        for (window, late, falls) in cases {
            let mut settings = Settings::default();
            settings.window[1] = window;
            let edit = format!("(cell \"Levels\" \"D3\" {window})");
            let edits: &[&str] = if window == 10 { &[] } else { &[edit.as_str()] };
            let plans = vec![KairosPlan {
                late,
                ..KairosPlan::default()
            }];
            let run = kairos_session(&kairos, settings, edits, plans, 160, false);
            let g = &run.game;
            assert!(
                g.level >= 3,
                "a window of {window}: past level 2 by frame 160, at {}",
                g.level
            );
            assert_eq!(
                g.fell[1], falls,
                "a window of {window}, a press {late} frames into a place: the lights that fell at level 2"
            );
        }
    }

    /// A press stops the row where the person saw it (decision 4): pressed in
    /// the frame the row would move, the stop takes the last frame's place,
    /// and the row does not move. Level 1's period is 10: the row appears in
    /// frame 1, holds its place through frame 10, and would move in frame 11.
    #[test]
    fn kairos_stops_where_the_row_was_seen() {
        let Some(kairos) = kairos() else {
            return;
        };
        let mut c = Cartridge::load(&kairos, "kairos.vla", kairos.len()).expect("Kairos loads");
        let mut g = Game::new(Settings::default());
        for frame in 1..=11u32 {
            let stop = frame == 11;
            c.write(&kairos_inputs(stop, false)).expect("the inputs");
            assert!(c.step(0).done, "frame {frame} completes");
            g.step(stop, false);
            kairos_holds(&c, &g, frame, false);
        }
        assert_eq!(
            (g.phase, g.stopped, g.left),
            (Phase::Stopped, 1, 1),
            "stopped where the row was seen, not a column on"
        );
        let mut idle = Game::new(Settings::default());
        for _ in 1..=11u32 {
            idle.step(false, false);
        }
        assert_eq!(idle.left, 2, "without the press, frame 11 moves the row");
    }

    /// The cabinet stood up (decision 7): the same source with one word and
    /// the manifest's window changed, expanded by the pass, has the same plan
    /// and plays the same games, every frame the board by hand standing up,
    /// and its State, its voices and its Tally the sideways build's. Read off
    /// the folder at run time, as the pass's golden is: a package without the
    /// repository's `cartridges/` has no source to turn.
    #[test]
    fn kairos_stands_up_by_one_word_and_its_window() {
        let Some(source) = crate::repository::read("kairos/kairos.source.vla") else {
            return;
        };
        let Some(library) = crate::repository::read("common.vla") else {
            return;
        };
        assert_eq!(
            (
                source.matches("(board \"sideways\")").count(),
                source.matches("(screen plane 15 7)").count()
            ),
            (1, 1),
            "the word and the window, once each"
        );
        let upright = source
            .replace("(board \"sideways\")", "(board \"upright\")")
            .replace("(screen plane 15 7)", "(screen plane 7 15)");
        let files = [("cartridges/common.vla".to_string(), library)];
        let built = crate::pass::expand(&upright, "cartridges/kairos/kairos.source.vla", &files)
            .unwrap_or_else(|r| panic!("the upright source: line {} {}", r.line, r.refusal.text));
        let c = Cartridge::load(&built.text, "kairos.vla", built.text.len())
            .expect("the upright build loads");
        assert_eq!(c.row(1), "(cartridge 1 \"Kairos\" plane 7 15 60)");
        assert_eq!(
            c.machine().formulas(),
            (350, 64),
            "the sideways build's plan"
        );
        let plans = vec![
            KairosPlan::default(),
            KairosPlan {
                miss_at: Some(6),
                partial_at: &[2, 5],
                ..KairosPlan::default()
            },
        ];
        let run = kairos_session(&built.text, Settings::default(), &[], plans, 800, true);
        assert_eq!(run.ends, [(End::Major, 15), (End::Fell, 6)]);
        kairos_tally_holds(&run.cartridge, &run.game);
    }

    // ---- CART.12: Superposition, the large board ----

    use crate::superposition::{self as sp, Lattice};
    use vla_lang::calc::{Computed, Value, Values};

    /// Superposition's committed replay held to the hand at every frame
    /// (`CART.12`, decision 7): the Input rows as the replay's rows leave
    /// them, a frame with rows an act's and a frame with none a settle step,
    /// before which the engine has released the press and the command; an
    /// edit of the probability read as the lattice reads it. Every frame's
    /// Tally held to the hand's sums of its rows, and the whole lattice at
    /// every act's frame.
    #[derive(Default)]
    struct SuperpositionHand {
        lattice: Option<Lattice>,
        input: sp::Inputs,
        acts: usize,
        settles: usize,
    }

    impl SuperpositionHand {
        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            let lattice = self.lattice.get_or_insert_with(|| {
                let seed = value_of(c, "Clock", "B3").parse().expect("the seed");
                Lattice::new(512, seed, 0.15)
            });
            for row in rows {
                let Form::List(l) = row else { continue };
                let [Form::Sym(head), Form::Str(sheet), Form::Str(addr), value] =
                    l.items.as_slice()
                else {
                    continue;
                };
                if head != "cell" {
                    continue;
                }
                let number = match value {
                    Form::Sym(n) => n.parse::<f64>().unwrap_or(0.0),
                    _ => 0.0,
                };
                let text = match value {
                    Form::Str(t) => t.clone(),
                    _ => String::new(),
                };
                match (sheet.as_str(), addr.as_str()) {
                    ("Input", "B11") => self.input.column = number as u32,
                    ("Input", "B12") => self.input.row = number as u32,
                    ("Input", "B13") => self.input.left = number == 1.0,
                    ("Input", "B14") => self.input.right = number == 1.0,
                    ("Input", "B15") => self.input.middle = number == 1.0,
                    ("Input", "B19") => self.input.sheet = text,
                    ("Input", "B20") => self.input.command = text,
                    ("Constants", "B1") => lattice.probability = number,
                    _ => {}
                }
            }
            if rows.is_empty() {
                self.input = self.input.released();
                self.settles += 1;
            } else {
                self.acts += 1;
            }
            lattice.frame(&self.input);
            if rows.is_empty() {
                for r in 1..=512 {
                    let tallied = number_at(c, "Tally", r, 18);
                    assert!(
                        tallied == lattice.row_sum(r) as f64,
                        "superposition's replay, frame {frame}: the Tally sums row {r} to {tallied}, and the hand to {}",
                        lattice.row_sum(r)
                    );
                }
            } else {
                lattice_holds(
                    c,
                    lattice,
                    &format!("superposition's replay, frame {frame}"),
                );
            }
        }
    }

    /// Superposition built by the pass on a lattice of side n, its one
    /// parameter given another value as the size ladder builds Life
    /// (`ENGINE.9`; a door's value since `ENGINE.30`'s pin to `vla-lang`
    /// 0.15.0); `None` in a package, which holds no `cartridges/`.
    fn superposition_at(n: u32) -> Option<String> {
        let source = crate::repository::read("superposition/superposition.source.vla")?;
        let library = crate::repository::read("common.vla")?;
        let files = [("cartridges/common.vla".to_string(), library)];
        let door = format!("(parameter sites-a-side {n})\r\n");
        let built = crate::pass::expand_given(
            &source,
            "cartridges/superposition/superposition.source.vla",
            &files,
            &door,
        )
        .unwrap_or_else(|r| panic!("the lattice of {n}: line {} {}", r.line, r.refusal.text));
        Some(built.text)
    }

    /// The cartridge loaded and its seed written, as the host writes a
    /// `(seed host)` cartridge's before its first step.
    fn superposition_loaded(text: &str, seed: u64) -> Cartridge {
        let mut c = Cartridge::load(text, "superposition.vla", text.len()).expect("loads");
        c.write(&format!("(cell \"Clock\" \"B3\" {seed})"))
            .expect("the seed");
        c
    }

    /// A cell's computed value as a number, read off the machine.
    fn number_at(c: &Cartridge, sheet: &str, row: u32, col: u32) -> f64 {
        let si = c.machine().find_sheet(sheet).expect("the sheet");
        match c.machine().computed((si, row, col)) {
            Some(Computed::Value(Value::Number(n))) => n,
            Some(Computed::Value(Value::Empty)) | None => 0.0,
            other => panic!("{sheet}!{} holds {other:?}", address(row, col)),
        }
    }

    /// An act's Input rows, as the host writes them before its step at rate 0
    /// (`docs/SPEC.md` section 3.3, version 6).
    fn act_rows(i: &sp::Inputs) -> String {
        format!(
            "(cell \"Input\" \"B11\" {})\n(cell \"Input\" \"B12\" {})\n(cell \"Input\" \"B13\" {})\n(cell \"Input\" \"B14\" {})\n(cell \"Input\" \"B15\" {})\n(cell \"Input\" \"B19\" {})\n(cell \"Input\" \"B20\" {})",
            i.column,
            i.row,
            u8::from(i.left),
            u8::from(i.right),
            u8::from(i.middle),
            quoted(&i.sheet),
            quoted(&i.command)
        )
    }

    /// The lattice held to the hand's, every site and every row's tally.
    fn lattice_holds(c: &Cartridge, hand: &Lattice, at: &str) {
        let n = hand.n;
        for r in 1..=n {
            for col in 1..=n {
                let got = number_at(c, "Field", r, col);
                let want = hand.site(r, col);
                assert!(
                    got == want as f64,
                    "{at}: Field!{} holds {got}, and the hand's {want}",
                    address(r, col)
                );
            }
            let tallied = number_at(c, "Tally", r, n / 32 + 2);
            assert!(
                tallied == hand.row_sum(r) as f64,
                "{at}: the Tally sums row {r} to {tallied}, and the hand to {}",
                hand.row_sum(r)
            );
        }
    }

    /// One act and its settle, stepped to the end: the hand framed with the
    /// act's rows at its frame and the released rows after, the lattice held
    /// to it at every frame when `every` and at the settle's end else. Its
    /// frames.
    fn superposition_act(
        c: &mut Cartridge,
        hand: &mut Lattice,
        i: &sp::Inputs,
        every: bool,
    ) -> u32 {
        c.write(&act_rows(i)).expect("the act's rows");
        let mut frames = 0;
        let mut inputs = i.clone();
        loop {
            let s = loop {
                let s = c.step(0);
                if s.done {
                    break s;
                }
            };
            hand.frame(&inputs);
            inputs = i.released();
            frames += 1;
            let settling = c.settle() == Settle::Settling;
            if every || !settling {
                lattice_holds(c, hand, &format!("frame {}", s.frame));
            }
            if !settling {
                assert_eq!(c.settle(), Settle::Settled, "the act settles inside its K");
                return frames;
            }
        }
    }

    /// The place of an act, on the Field unless said.
    fn at(row: u32, column: u32) -> sp::Inputs {
        sp::Inputs {
            column,
            row,
            sheet: "Field".to_string(),
            ..sp::Inputs::default()
        }
    }

    /// The first site, row by row, the hand says holds.
    fn find(hand: &Lattice, mut holds: impl FnMut(u32, u32) -> bool) -> (u32, u32) {
        for r in 1..=hand.n {
            for c in 1..=hand.n {
                if holds(r, c) {
                    return (r, c);
                }
            }
        }
        panic!("no site of the lattice holds");
    }

    /// The decays and the readings held to the hand's dealing, the law the
    /// counts keep (`CART.12`, decision 7): over lattices of 32 and 64, three
    /// probabilities and two seeds, each site's reading its 3 by 3's decays;
    /// and after a first observation its 3 by 3 is clear and the rest the same.
    #[test]
    fn superposition_s_readings_are_their_decays() {
        for n in [32u32, 64] {
            let Some(text) = superposition_at(n) else {
                return;
            };
            for probability in [0.05, 0.15, 0.3] {
                for seed in [1u64, 2_147_483_646] {
                    let mut c = superposition_loaded(&text, seed);
                    c.write(&format!("(cell \"Constants\" \"B1\" {probability})"))
                        .expect("the probability");
                    let mut hand = Lattice::new(n, seed, probability);
                    let (mid, edge) = (n / 2, n);
                    for (k, i) in [at(1, 1), at(mid, edge)].iter().enumerate() {
                        let mut i = i.clone();
                        i.left = k == 1;
                        superposition_act(&mut c, &mut hand, &i, false);
                        let mut decays = 0;
                        for r in 1..=n {
                            for col in 1..=n {
                                let d = number_at(&c, "Decays", r, col);
                                assert_eq!(
                                    d == 1.0,
                                    hand.decayed(r, col),
                                    "{n}, {probability}, {seed}: Decays!{}",
                                    address(r, col)
                                );
                                assert_eq!(
                                    number_at(&c, "Readings", r, col),
                                    hand.reading(r, col) as f64,
                                    "{n}, {probability}, {seed}: Readings!{}",
                                    address(r, col)
                                );
                                decays += u32::from(d == 1.0);
                            }
                        }
                        let share = f64::from(decays) / f64::from(n * n);
                        assert!(
                            (share - probability).abs() < 0.05,
                            "{n}, {probability}, {seed}: {decays} decays, a share of {share}"
                        );
                    }
                    assert_eq!(
                        hand.first,
                        (mid, edge),
                        "the first observation, at the lattice's edge"
                    );
                    for r in mid - 1..=mid + 1 {
                        for col in edge - 1..=edge {
                            assert!(
                                !hand.decayed(r, col),
                                "the first observation's 3 by 3 is clear"
                            );
                        }
                    }
                }
            }
        }
    }

    /// A session on a lattice of 64 by 64, every frame of every act's settle
    /// held to the hand, site by site and row by row (`CART.12`, decision 7):
    /// the load; a first observation in the middle and its cascade; a box on a
    /// decay beside the opening and a collapse its boxes satisfy, by the
    /// middle button; an observation of a reading, which collapses it; a box
    /// on a site that has not decayed and a collapse that observes a decay
    /// through it; a box taken away again; an observation of a decay, counted;
    /// commands in place of presses; an act on another sheet and one on the
    /// border, touching nothing; and a branch to another world, observed
    /// again, its first observation clear.
    #[test]
    fn superposition_s_lattice_is_its_hand_at_every_frame() {
        let n = 64u32;
        let Some(text) = superposition_at(n) else {
            return;
        };
        let seed = 20_261_018u64;
        let mut c = superposition_loaded(&text, seed);
        let mut hand = Lattice::new(n, seed, 0.15);
        assert_eq!(
            superposition_act(&mut c, &mut hand, &at(1, 1), true),
            2,
            "the load's act and its proof"
        );
        // the first observation, the middle of the lattice: an opening, its cascade a ring a frame
        let mut first = at(32, 32);
        first.left = true;
        let frames = superposition_act(&mut c, &mut hand, &first, true);
        assert!(
            frames > 3,
            "the first observation opens a cascade: {frames} frames"
        );
        assert_eq!(
            hand.site(32, 32),
            sp::NOTHING,
            "the first observation is a reading of nothing"
        );
        // a reading beside the opening, its unobserved neighbors boxed where they decayed, then collapsed
        let (r, col) = find(&hand, |r, col| {
            let s = hand.site(r, col);
            (sp::NOTHING + 1..=sp::NOTHING + 8).contains(&s)
                && sp::AROUND.iter().any(|(dr, dc)| {
                    let (rr, cc) = (i64::from(r) + dr, i64::from(col) + dc);
                    rr >= 1
                        && cc >= 1
                        && rr <= i64::from(n)
                        && cc <= i64::from(n)
                        && hand.site(rr as u32, cc as u32) == sp::UNOBSERVED
                        && !hand.decayed(rr as u32, cc as u32)
                })
        });
        let mut sealed = Vec::new();
        for (dr, dc) in sp::AROUND {
            let (rr, cc) = ((i64::from(r) + dr) as u32, (i64::from(col) + dc) as u32);
            if hand.decayed(rr, cc) && hand.site(rr, cc) == sp::UNOBSERVED {
                let mut b = at(rr, cc);
                b.right = true;
                superposition_act(&mut c, &mut hand, &b, true);
                assert_eq!(hand.site(rr, cc), sp::BOX);
                sealed.push((rr, cc));
            }
        }
        let mut collapse = at(r, col);
        collapse.middle = true;
        superposition_act(&mut c, &mut hand, &collapse, true);
        assert!(
            sp::AROUND.iter().all(|(dr, dc)| hand
                .site((i64::from(r) + dr) as u32, (i64::from(col) + dc) as u32)
                != sp::UNOBSERVED),
            "a collapse its boxes satisfy observes every site around it"
        );
        assert!(
            sealed.iter().all(|&(rr, cc)| hand.site(rr, cc) == sp::BOX),
            "a collapse's boxes stay sealed: its reading trusts them, and is no reading of nothing"
        );
        // an observation of a reading collapses it too, by the command observe
        let (r2, c2) = find(&hand, |r, col| {
            (sp::NOTHING + 1..=sp::NOTHING + 8).contains(&hand.site(r, col))
        });
        let mut again = at(r2, c2);
        again.command = "observe".to_string();
        superposition_act(&mut c, &mut hand, &again, true);
        // a box on a site that has not decayed, beside a reading, and a collapse that observes a decay through it
        let (r3, c3) = find(&hand, |r, col| {
            let s = hand.site(r, col);
            if !(sp::NOTHING + 1..=sp::NOTHING + 8).contains(&s) {
                return false;
            }
            let around: Vec<(u32, u32)> = sp::AROUND
                .iter()
                .map(|(dr, dc)| ((i64::from(r) + dr) as u32, (i64::from(col) + dc) as u32))
                .collect();
            let unobserved_safe = around
                .iter()
                .filter(|&&(rr, cc)| hand.site(rr, cc) == sp::UNOBSERVED && !hand.decayed(rr, cc))
                .count();
            let unobserved_decayed = around
                .iter()
                .filter(|&&(rr, cc)| hand.site(rr, cc) == sp::UNOBSERVED && hand.decayed(rr, cc))
                .count();
            let boxed = around
                .iter()
                .filter(|&&(rr, cc)| hand.site(rr, cc) == sp::BOX)
                .count();
            boxed == 0
                && unobserved_decayed == (s - sp::NOTHING) as usize
                && unobserved_safe >= (s - sp::NOTHING) as usize
        });
        let reading = hand.site(r3, c3) - sp::NOTHING;
        let wrong: Vec<(u32, u32)> = sp::AROUND
            .iter()
            .map(|(dr, dc)| ((i64::from(r3) + dr) as u32, (i64::from(c3) + dc) as u32))
            .filter(|&(rr, cc)| hand.site(rr, cc) == sp::UNOBSERVED && !hand.decayed(rr, cc))
            .take(reading as usize)
            .collect();
        for &(rr, cc) in &wrong {
            let mut b = at(rr, cc);
            b.command = "box".to_string();
            superposition_act(&mut c, &mut hand, &b, true);
        }
        let decays_before = (1..=n).map(|r| hand.row_sum(r) / sp::DECAY).sum::<u64>();
        let mut wrong_collapse = at(r3, c3);
        wrong_collapse.command = "collapse".to_string();
        superposition_act(&mut c, &mut hand, &wrong_collapse, true);
        let decays_after = (1..=n).map(|r| hand.row_sum(r) / sp::DECAY).sum::<u64>();
        assert!(
            decays_after > decays_before,
            "a wrong box observes a decay: {decays_before} then {decays_after}"
        );
        // a box taken away again
        let (rb, cb) = wrong[0];
        let mut unbox = at(rb, cb);
        unbox.right = true;
        let was = hand.site(rb, cb);
        superposition_act(&mut c, &mut hand, &unbox, true);
        assert_eq!(
            (was, hand.site(rb, cb)),
            (sp::BOX, sp::UNOBSERVED),
            "a box opened again"
        );
        // a decay observed, counted, and the experiment goes on
        let (rd, cd) = find(&hand, |r, col| {
            hand.decayed(r, col) && hand.site(r, col) == sp::UNOBSERVED
        });
        let mut decay = at(rd, cd);
        decay.left = true;
        superposition_act(&mut c, &mut hand, &decay, true);
        assert_eq!(hand.site(rd, cd), sp::DECAY);
        // a box on a safe site beside a reading of nothing still in superposition, then that reading
        // observed: nothing has decayed beside nothing, and the box opens (CART.12's hand test)
        let beside_nothing = |hand: &Lattice, r: u32, col: u32| -> Option<(u32, u32)> {
            sp::AROUND
                .iter()
                .map(|(dr, dc)| ((i64::from(r) + dr) as u32, (i64::from(col) + dc) as u32))
                .find(|&(rr, cc)| {
                    (1..=n).contains(&rr)
                        && (1..=n).contains(&cc)
                        && hand.site(rr, cc) == sp::UNOBSERVED
                        && hand.reading(rr, cc) == sp::NOTHING
                })
        };
        let (rx, cx) = find(&hand, |r, col| {
            hand.site(r, col) == sp::UNOBSERVED
                && !hand.decayed(r, col)
                && beside_nothing(&hand, r, col).is_some()
        });
        let mut seal = at(rx, cx);
        seal.right = true;
        superposition_act(&mut c, &mut hand, &seal, true);
        assert_eq!(hand.site(rx, cx), sp::BOX);
        let (nr, nc) =
            beside_nothing(&hand, rx, cx).expect("the reading of nothing beside the box");
        let mut look = at(nr, nc);
        look.left = true;
        superposition_act(&mut c, &mut hand, &look, true);
        assert_eq!(
            hand.site(rx, cx),
            hand.reading(rx, cx),
            "a box beside a reading of nothing opens: nothing has decayed beside nothing"
        );
        // acts that touch nothing: one on another sheet, one past the lattice's last row
        let mut elsewhere = at(10, 10);
        elsewhere.sheet = "Observer".to_string();
        elsewhere.left = true;
        let before: Vec<u64> = (1..=n).map(|r| hand.row_sum(r)).collect();
        superposition_act(&mut c, &mut hand, &elsewhere, true);
        let mut border = at(n + 1, 5);
        border.left = true;
        superposition_act(&mut c, &mut hand, &border, true);
        assert_eq!(
            (1..=n).map(|r| hand.row_sum(r)).collect::<Vec<_>>(),
            before,
            "neither touched the lattice"
        );
        assert_eq!(
            number_at(&c, "Observer", 6, 2),
            (1..=n).map(|r| hand.row_sum(r) / sp::DECAY).sum::<u64>() as f64,
            "the Observer counts the decays observed"
        );
        // a branch to another world: every site back in superposition, the world dealt again, observed again
        let mut branch = at(10, 10);
        branch.command = "branch".to_string();
        assert_eq!(
            superposition_act(&mut c, &mut hand, &branch, true),
            3,
            "a branch, its release and its proof"
        );
        assert_eq!(
            (hand.world, number_at(&c, "Observer", 3, 2)),
            (1, 2.0),
            "the second world"
        );
        assert!((1..=n).all(|r| hand.row_sum(r) == 0));
        let mut first2 = at(19, 39);
        first2.left = true;
        superposition_act(&mut c, &mut hand, &first2, true);
        assert_eq!(hand.first, (19, 39));
        assert!(
            hand.site(19, 39) >= sp::NOTHING && hand.site(19, 39) < sp::BOX,
            "the world's first observation is never a decay"
        );
    }

    /// The lattice of 512 by 512 as committed, its whole lattice held to the
    /// hand after each act's settle (`CART.12`, decision 7): the load, a first
    /// observation, a box, a collapse, a decay observed and a branch; and the
    /// plan the floors' rows are built over.
    #[test]
    fn superposition_s_large_lattice_is_its_hand_after_every_settle() {
        let Some(text) = crate::repository::read("superposition/superposition.vla") else {
            return;
        };
        let seed = 7u64;
        let mut c = superposition_loaded(&text, seed);
        assert_eq!(c.manifest().settle, Some(4096));
        assert_eq!(
            c.machine().formulas().0,
            798_731,
            "the formula cells of the lattice's three layers and the small sheets"
        );
        let mut hand = Lattice::new(512, seed, 0.15);
        superposition_act(&mut c, &mut hand, &at(1, 1), false);
        let mut first = at(256, 256);
        first.left = true;
        superposition_act(&mut c, &mut hand, &first, false);
        let (rd, cd) = find(&hand, |r, col| {
            hand.decayed(r, col) && hand.site(r, col) == sp::UNOBSERVED
        });
        let mut boxed = at(rd, cd);
        boxed.right = true;
        superposition_act(&mut c, &mut hand, &boxed, false);
        let (r2, c2) = find(&hand, |r, col| {
            (sp::NOTHING + 1..=sp::NOTHING + 8).contains(&hand.site(r, col))
        });
        let mut collapse = at(r2, c2);
        collapse.middle = true;
        superposition_act(&mut c, &mut hand, &collapse, false);
        let (rx, cx) = find(&hand, |r, col| {
            hand.decayed(r, col) && hand.site(r, col) == sp::UNOBSERVED
        });
        let mut decay = at(rx, cx);
        decay.left = true;
        superposition_act(&mut c, &mut hand, &decay, false);
        let mut branch = at(2, 2);
        branch.command = "branch".to_string();
        superposition_act(&mut c, &mut hand, &branch, false);
        assert_eq!(
            number_at(&c, "Observer", 7, 2),
            262_144.0,
            "every site back in superposition"
        );
    }

    /// The floors' scripted player (`CART.12`, decision 8) on a lattice of 64,
    /// every frame of every act's settle held to the hand: forty acts drawn
    /// from the lattice as it stands, the deal first, each made by its button
    /// or its command, and the session's moves the player's own mix.
    #[test]
    fn superposition_s_scripted_session_is_its_hand_at_every_frame() {
        let n = 64;
        let Some(text) = superposition_at(n) else {
            return;
        };
        let seed = 5u64;
        let mut c = superposition_loaded(&text, seed);
        let mut hand = Lattice::new(n, seed, 0.15);
        superposition_act(&mut c, &mut hand, &at(1, 1), true);
        let mut player = sp::Player::new(9);
        let mut moves = std::collections::BTreeMap::new();
        let mut commands = 0;
        for _ in 0..40 {
            let (kind, inputs) = player.act(&hand);
            commands += usize::from(!inputs.command.is_empty());
            *moves.entry(kind).or_insert(0) += 1;
            superposition_act(&mut c, &mut hand, &inputs, true);
        }
        assert_eq!(moves.get(&sp::Move::Deal), Some(&1), "one deal: {moves:?}");
        for kind in moves.keys() {
            assert!(
                sp::Move::ALL.contains(kind),
                "the session's move {} is one of the player's",
                kind.words()
            );
        }
        assert!(
            moves.len() >= 5,
            "the session plays at least five of the seven moves: {moves:?}"
        );
        assert!(
            (10..=30).contains(&commands),
            "about half the acts by their command: {commands} of 40"
        );
        assert!(
            number_at(&c, "Observer", 4, 2) > 100.0,
            "the session observes a good part of the lattice"
        );
    }

    /// The deepest deal of a world (`CART.12`, decision 3) on a lattice of 64
    /// at 8%: the site the hand finds at an end of the largest opening's
    /// widest path, observed first, opens the opening a ring a frame, its
    /// settle the rings and two frames, the act's and the one that proves
    /// nothing moved, or three where the far ring's border opens a frame after
    /// it.
    #[test]
    fn superposition_s_deepest_deal_opens_its_rings() {
        let n = 64;
        let Some(text) = superposition_at(n) else {
            return;
        };
        let seed = 1u64;
        let mut c = superposition_loaded(&text, seed);
        c.write("(cell \"Constants\" \"B1\" 0.08)")
            .expect("the probability");
        let mut hand = Lattice::new(n, seed, 0.08);
        superposition_act(&mut c, &mut hand, &at(1, 1), false);
        hand.deal();
        let deal = hand.deepest().expect("a reading of nothing at 8%");
        assert!(
            deal.zeros > 100 && deal.rings > 10,
            "a deep opening at 8%: {deal:?}"
        );
        let mut first = at(deal.row, deal.column);
        first.command = "observe".to_string();
        let frames = superposition_act(&mut c, &mut hand, &first, true);
        assert!(
            (deal.rings + 2..=deal.rings + 3).contains(&(frames as usize)),
            "the cascade's frames from {deal:?}: {frames}"
        );
        assert_eq!(
            hand.deepest(),
            Some(deal),
            "the deal cleared nothing: the world as dealt"
        );
    }

    // ---- CART.14: Seiyaku, the number-placement puzzle ----

    use crate::seiyaku::{self as sy, Seiyaku, Shown};

    /// Seiyaku's cartridge and its source, `None` in a package, which holds no
    /// `cartridges/`.
    fn seiyaku() -> Option<(String, String)> {
        Some((
            crate::repository::read("seiyaku/seiyaku.vla")?,
            crate::repository::read("seiyaku/seiyaku.source.vla")?,
        ))
    }

    /// The cartridge loaded and its seed written, as the host writes a
    /// `(seed host)` cartridge's before its first step.
    fn seiyaku_loaded(text: &str, seed: u64) -> Cartridge {
        let mut c = Cartridge::load(text, "seiyaku.vla", text.len()).expect("loads");
        c.write(&format!("(cell \"Clock\" \"B3\" {seed})"))
            .expect("the seed");
        c
    }

    /// A cell's computed value, a number or a text, read off the machine.
    fn shown_at(c: &Cartridge, sheet: &str, row: u32, col: u32) -> Shown {
        let si = c.machine().find_sheet(sheet).expect("the sheet");
        match c.machine().computed((si, row, col)) {
            Some(Computed::Value(Value::Number(n))) => Shown::Number(n),
            Some(Computed::Value(Value::Text(t))) => Shown::Text(t.clone()),
            Some(Computed::Value(Value::Empty)) | None => Shown::Number(0.0),
            other => panic!("{sheet}!{} holds {other:?}", address(row, col)),
        }
    }

    /// The rules each variable of Seiyaku's Board is lit by, read off the
    /// record of its values view: a `lit` row's priorities by its address.
    fn seiyaku_lit(c: &Cartridge) -> std::collections::HashMap<String, Vec<u32>> {
        let v = c
            .view("values", "Board", Some("B2:J10"))
            .expect("the Board's view");
        let text = String::from_utf8(v.bytes().to_vec()).expect("a record is text");
        let mut lit = std::collections::HashMap::new();
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("(lit \"Board\" \"") else {
                continue;
            };
            let (addr, tail) = rest.split_once('"').expect("a lit row's address");
            let rules: Vec<u32> = tail
                .trim_end_matches(')')
                .split_whitespace()
                .map(|p| p.parse().expect("a rule's priority"))
                .collect();
            lit.insert(addr.to_string(), rules);
        }
        lit
    }

    /// The board held to the hand's: every variable's value or marks, the
    /// givens, the Lab's counts and the Constraints sheet's every value; since
    /// `CART.14.1`'s second slice the ladder's, every variable's strikes and
    /// whether inference assigned it, the inference named and its words; and
    /// since its third the light, every variable's on the Light sheet and the
    /// rules its record's `lit` row names.
    fn seiyaku_holds(c: &Cartridge, hand: &Seiyaku, at: &str) {
        let n = |v: f64| Shown::Number(v);
        let t = |s: &str| Shown::Text(s.to_string());
        let mut want: Vec<(&str, u32, u32, Shown)> = Vec::new();
        for r in 1..=9 {
            for col in 1..=9 {
                let k = ((r - 1) * 9 + col - 1) as usize;
                // the Board stands from B2, a margin row and column before it
                want.push(("Board", r + 1, col + 1, hand.shown(r, col)));
                want.push(("Givens", r, col, n(f64::from(hand.givens[k]))));
                want.push(("Marks", r, col, n(f64::from(hand.marks[k]))));
                want.push(("Struck", r, col, n(f64::from(hand.struck[k]))));
                want.push(("Inferred", r, col, n(f64::from(u8::from(hand.inferred[k])))));
                want.push(("Light", r, col, n(f64::from(hand.light(k)))));
            }
        }
        want.push(("Board", 11, 2, t(&hand.words())));
        let i = &hand.ladder;
        let ladder = [
            (1, f64::from(i.kind)),
            (2, f64::from(i.value)),
            (3, i.place as f64),
            (5, f64::from(i.boxed)),
            (6, f64::from(u8::from(i.down))),
            (7, f64::from(i.line)),
            (9, f64::from(i.stop)),
        ];
        for (row, v) in ladder {
            want.push(("Ladder", row, 2, n(v)));
        }
        want.push(("Ladder", 21, 2, t(&i.words)));
        for (row, on) in [(13, hand.lit), (14, hand.propagating), (18, hand.filtered)] {
            want.push(("Lab", row, 2, n(f64::from(u8::from(on)))));
        }
        let deal = hand.deal.as_ref().expect("a frame dealt");
        let lab = [
            hand.acts as f64,
            hand.instances as f64,
            hand.restarts as f64,
            f64::from(hand.next_grade),
            f64::from(hand.grade),
        ];
        for (k, v) in lab.iter().enumerate() {
            want.push(("Lab", k as u32 + 1, 2, n(*v)));
        }
        want.push(("Lab", 11, 2, n(f64::from(u8::from(hand.satisfied)))));
        want.push(("Lab", 12, 2, n(hand.satisfied_acts as f64)));
        let filled = hand.filled() as f64;
        let givens = hand.given_count() as f64;
        let violated = hand.violated.iter().filter(|&&v| v).count() as f64;
        let constraints = [
            (4, n(hand.instances as f64 + 1.0)),
            (5, n(f64::from(hand.grade))),
            (6, n(deal.puzzle as f64)),
            (7, n(hand.seed as f64)),
            (8, n(f64::from(hand.next_grade))),
            (10, n(givens)),
            (11, n(filled - givens)),
            (12, n(hand.inferred_count() as f64)),
            (13, n(81.0 - filled)),
            (14, n(violated)),
            (15, n(hand.violated_constraints() as f64)),
            (16, n(f64::from(hand.marks_kept()))),
            (17, n(hand.acts as f64)),
            (18, t(&hand.words())),
            (19, t(&hand.satisfied_words())),
            (
                20,
                t(if hand.satisfied {
                    "No search was performed by the cartridge."
                } else {
                    ""
                }),
            ),
        ];
        for (row, v) in constraints {
            want.push(("Constraints", row, 2, v));
        }
        want.push((
            "Constraints",
            5,
            3,
            t(sy::GRADES[usize::from(hand.grade) - 1]),
        ));
        want.push((
            "Constraints",
            8,
            3,
            t(sy::GRADES[usize::from(hand.next_grade) - 1]),
        ));
        for v in 1..=9u8 {
            let placed = hand.grid.iter().filter(|&&x| x == v).count() as f64;
            want.push(("Constraints", 22 + u32::from(v), 2, n(placed)));
        }
        let units = [&hand.row_counts, &hand.col_counts, &hand.box_counts];
        for (u, counts) in units.iter().enumerate() {
            for (j, unit) in counts.iter().enumerate() {
                let row = 34 + 9 * u as u32 + j as u32;
                let state = Seiyaku::state(unit);
                let assigned: u32 = unit.iter().map(|&x| u32::from(x)).sum();
                want.push(("Constraints", row, 2, n(f64::from(assigned))));
                want.push(("Constraints", row, 3, t(state)));
                want.push((
                    "Constraints",
                    row,
                    4,
                    n(f64::from(u8::from(state == "violated"))),
                ));
            }
        }
        for (sheet, row, col, w) in want {
            let got = shown_at(c, sheet, row, col);
            assert!(
                got == w,
                "{at}: {sheet}!{} holds {got:?}, and the hand's {w:?}",
                address(row, col)
            );
        }
        let lit = seiyaku_lit(c);
        for r in 1..=9 {
            for col in 1..=9 {
                let cell = address(r + 1, col + 1);
                let got = lit.get(&cell).cloned().unwrap_or_default();
                let want = hand.lit_rules(r, col);
                assert!(
                    got == want,
                    "{at}: Board!{cell} is lit by the rules {got:?}, and the hand's {want:?}"
                );
            }
        }
        assert!(
            lit.keys().all(|k| {
                let (letter, digits) = k.split_at(1);
                ("B"..="J").contains(&letter)
                    && digits.parse::<u32>().is_ok_and(|n| (2..=10).contains(&n))
            }),
            "{at}: a lit row outside the variables: {:?}",
            lit.keys().collect::<Vec<_>>()
        );
    }

    /// One act and its settle, stepped to the end: the hand framed with the
    /// act's rows at its frame and the released rows after, the board held to
    /// it at every frame. Its frames.
    fn seiyaku_act(c: &mut Cartridge, hand: &mut Seiyaku, i: &sy::Inputs) -> u32 {
        let rows = format!(
            "(cell \"Input\" \"B11\" {})\n(cell \"Input\" \"B12\" {})\n(cell \"Input\" \"B13\" {})\n(cell \"Input\" \"B14\" {})\n(cell \"Input\" \"B15\" {})\n(cell \"Input\" \"B19\" {})\n(cell \"Input\" \"B20\" {})",
            i.column,
            i.row,
            u8::from(i.left),
            u8::from(i.right),
            u8::from(i.middle),
            quoted(&i.sheet),
            quoted(&i.command)
        );
        c.write(&rows).expect("the act's rows");
        let mut frames = 0;
        let mut inputs = i.clone();
        let mut begins = true;
        loop {
            let s = loop {
                let s = c.step(0);
                if s.done {
                    break s;
                }
            };
            hand.frame(&inputs, begins);
            inputs = i.released();
            begins = false;
            frames += 1;
            seiyaku_holds(c, hand, &format!("frame {}", s.frame));
            if c.settle() != Settle::Settling {
                assert_eq!(c.settle(), Settle::Settled, "the act settles inside its K");
                return frames;
            }
        }
    }

    /// Seiyaku's committed replay held to the hand at every frame (`CART.14`,
    /// decision 14): the Input rows as the replay's rows leave them, a frame
    /// with rows an act's and a frame with none a settle step, before which
    /// the engine has released the press and the command; an edit of the seed
    /// read as the board reads it. Every frame's board, givens, marks, Lab and
    /// Constraints held to the hand's.
    #[derive(Default)]
    struct SeiyakuHand {
        board: Option<Seiyaku>,
        input: sy::Inputs,
        settles: usize,
        satisfied_once: bool,
    }

    impl SeiyakuHand {
        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            let board = self.board.get_or_insert_with(|| {
                let seed = value_of(c, "Clock", "B3").parse().expect("the seed");
                let source =
                    crate::repository::read("seiyaku/seiyaku.source.vla").expect("the source");
                Seiyaku::new(sy::book_of(&source), seed)
            });
            for row in rows {
                let Form::List(l) = row else { continue };
                let [Form::Sym(head), Form::Str(sheet), Form::Str(addr), value] =
                    l.items.as_slice()
                else {
                    continue;
                };
                if head != "cell" {
                    continue;
                }
                let number = match value {
                    Form::Sym(n) => n.parse::<f64>().unwrap_or(0.0),
                    _ => 0.0,
                };
                let text = match value {
                    Form::Str(t) => t.clone(),
                    _ => String::new(),
                };
                match (sheet.as_str(), addr.as_str()) {
                    ("Input", "B11") => self.input.column = number as u32,
                    ("Input", "B12") => self.input.row = number as u32,
                    ("Input", "B13") => self.input.left = number == 1.0,
                    ("Input", "B14") => self.input.right = number == 1.0,
                    ("Input", "B15") => self.input.middle = number == 1.0,
                    ("Input", "B19") => self.input.sheet = text,
                    ("Input", "B20") => self.input.command = text,
                    ("Clock", "B3") => board.seed = number as u64,
                    _ => {}
                }
            }
            if rows.is_empty() {
                self.input = self.input.released();
                self.settles += 1;
            }
            board.frame(&self.input, !rows.is_empty());
            self.satisfied_once |= board.satisfied;
            seiyaku_holds(c, board, &format!("seiyaku's replay, frame {frame}"));
        }
    }

    /// An act on a variable of the Board by a command, or by a press when the
    /// command is empty; the variable's row and column from 1, its cell a row
    /// and a column on, the Board standing from B2.
    fn on_board(row: u32, column: u32, command: &str) -> sy::Inputs {
        sy::Inputs {
            column: column + 1,
            row: row + 1,
            left: command.is_empty(),
            sheet: "Board".to_string(),
            command: command.to_string(),
            ..sy::Inputs::default()
        }
    }

    /// The book (`CART.14`, decisions 7 and 8): 128 puzzles, 32 a grade in
    /// the grades' order, each with one solution by both solvers and graded
    /// as its block says, and the block the generator's own bytes, written
    /// again from its seed.
    #[test]
    fn seiyaku_s_book_holds_one_solution_a_puzzle_by_both_solvers() {
        let Some((_, source)) = seiyaku() else {
            return;
        };
        let book = sy::book_of(&source);
        assert_eq!(book.len(), 4 * sy::PER_GRADE, "the book's puzzles");
        for (k, p) in book.iter().enumerate() {
            let block = (k / sy::PER_GRADE) as u8 + 1;
            assert_eq!(
                sy::count_by_bits(p, 2),
                1,
                "puzzle {}: one solution by bits",
                k + 1
            );
            assert_eq!(
                sy::count_by_cover(p, 2),
                1,
                "puzzle {}: one solution by cover",
                k + 1
            );
            assert_eq!(
                sy::grade(p),
                block,
                "puzzle {} stands in the block of grade {block}",
                k + 1
            );
            let solution = sy::solve(p).expect("a solution");
            assert!(
                p.iter()
                    .zip(solution.iter())
                    .all(|(&g, &s)| g == 0 || g == s),
                "puzzle {}: its solution keeps its givens",
                k + 1
            );
        }
        let written = sy::write_book(sy::BOOK_SEED, sy::PER_GRADE);
        assert_eq!(
            sy::with_book(&source, &written).as_deref(),
            Some(source.as_str()),
            "the book's block is the generator's, written again from its seed: cargo run --release --example seiyaku writes it"
        );
    }

    /// The two solvers held to each other where a puzzle has many solutions or
    /// none: givens taken from the book's puzzles until the counts reach their
    /// limit, a contradiction, and the empty board.
    #[test]
    fn seiyaku_s_two_solvers_count_alike() {
        let mut draw = sy::Generator::new(7);
        for _ in 0..12 {
            let solution = draw.full();
            let mut g = solution;
            for (k, v) in g.iter_mut().enumerate() {
                if k % 3 != 0 {
                    *v = 0;
                }
            }
            let (bits, cover) = (sy::count_by_bits(&g, 40), sy::count_by_cover(&g, 40));
            assert_eq!(
                bits,
                cover,
                "{}: {bits} by bits, {cover} by cover",
                sy::spell(&g)
            );
            let full = sy::solve(&g).expect("a solution");
            assert_eq!(
                sy::count_by_bits(&full, 2),
                1,
                "a full grid is its own one solution"
            );
        }
        let mut twice = [0u8; 81];
        twice[0] = 5;
        twice[8] = 5;
        assert_eq!(
            (sy::count_by_bits(&twice, 2), sy::count_by_cover(&twice, 2)),
            (0, 0)
        );
        let empty = [0u8; 81];
        assert_eq!(
            (
                sy::count_by_bits(&empty, 30),
                sy::count_by_cover(&empty, 30)
            ),
            (30, 30)
        );
    }

    /// Every instance a symmetry of its puzzle (`CART.14`, decision 9): over
    /// seeds, instances and grades, the rows a permutation keeping the bands,
    /// the columns one keeping the stacks, the values relabeled one to one,
    /// and the instance's one solution and its grade its puzzle's.
    #[test]
    fn seiyaku_s_instances_keep_their_puzzles_solution_and_grade() {
        let Some((_, source)) = seiyaku() else {
            return;
        };
        let book = sy::book_of(&source);
        let mut transposed = 0;
        for seed in [1u64, 20_261_019, 2_147_483_646] {
            for instance in 0..6u64 {
                for grade in 1..=4u8 {
                    let d = sy::deal(seed, instance, grade);
                    let block = (d.puzzle - 1) / sy::PER_GRADE + 1;
                    assert_eq!(block, usize::from(grade), "{d:?}: the grade's block");
                    for perm in [d.sigma, d.tau] {
                        let mut seen = [false; 10];
                        for (k, &s) in perm.iter().enumerate() {
                            assert!((1..=9).contains(&s) && !seen[s], "{d:?}: a permutation");
                            seen[s] = true;
                            assert_eq!(
                                (s - 1) / 3,
                                perm[3 * (k / 3)].saturating_sub(1) / 3,
                                "{d:?}: a band kept whole"
                            );
                        }
                    }
                    let mut seen = [false; 10];
                    for v in 1..=9 {
                        let p = usize::from(d.pi[v]);
                        assert!((1..=9).contains(&p) && !seen[p], "{d:?}: a relabeling");
                        seen[p] = true;
                    }
                    transposed += usize::from(d.transposed);
                    let g = d.givens(&book);
                    assert_eq!(sy::count_by_bits(&g, 2), 1, "{d:?}: one solution");
                    assert_eq!(sy::grade(&g), grade, "{d:?}: its puzzle's grade");
                }
            }
        }
        assert!(
            (12..=60).contains(&transposed),
            "some instances transposed and some not: {transposed} of 72"
        );
    }

    /// A session held to the hand at every frame (`CART.14`, decision 14):
    /// the load and its settle; a value assigned, one that repeats a given in
    /// its row, violating both, and its retraction; marks kept and struck, on a
    /// given and on an assigned variable touching nothing; a press; an act on
    /// the Constraints sheet, touching nothing; the domains filled; the grade
    /// moved; every assignment retracted; a new instance at the grade moved to;
    /// that instance satisfied value by value, the board turned; and one
    /// retraction after it.
    #[test]
    fn seiyaku_s_board_is_its_hand_at_every_frame() {
        let Some((text, source)) = seiyaku() else {
            return;
        };
        let seed = 20_261_019u64;
        let mut c = seiyaku_loaded(&text, seed);
        let mut hand = Seiyaku::new(sy::book_of(&source), seed);
        let mut load = on_board(1, 1, "");
        load.left = false;
        assert_eq!(
            seiyaku_act(&mut c, &mut hand, &load),
            2,
            "the load's act and its proof"
        );
        assert_eq!(hand.grade, 2, "the first instance's grade");
        let solution = sy::solve(&hand.givens).expect("the instance's solution");
        let free = |hand: &Seiyaku| -> Vec<(u32, u32)> {
            (0..81u32)
                .filter(|&k| hand.givens[k as usize] == 0)
                .map(|k| (k / 9 + 1, k % 9 + 1))
                .collect()
        };
        let (r, col) = free(&hand)[0];
        let right = solution[((r - 1) * 9 + col - 1) as usize];
        assert_eq!(
            seiyaku_act(
                &mut c,
                &mut hand,
                &on_board(r, col, &format!("assign-{right}"))
            ),
            3,
            "an act's three frames"
        );
        // a value its row's given holds: both violated
        let row_given = (1..=9u32)
            .map(|cc| hand.givens[((r - 1) * 9 + cc - 1) as usize])
            .find(|&v| v > 0)
            .expect("a given in the row");
        seiyaku_act(
            &mut c,
            &mut hand,
            &on_board(r, col, &format!("assign-{row_given}")),
        );
        assert!(
            hand.violated[((r - 1) * 9 + col - 1) as usize],
            "the repeated value violates its row"
        );
        assert!(hand.violated_constraints() >= 1);
        seiyaku_act(&mut c, &mut hand, &on_board(r, col, "retract"));
        // marks: kept, struck, and nothing on a given or an assigned variable
        let (r2, c2) = free(&hand)[1];
        for cmd in ["domain-1", "domain-5", "domain-9", "domain-5"] {
            seiyaku_act(&mut c, &mut hand, &on_board(r2, c2, cmd));
        }
        assert_eq!(
            hand.marks[((r2 - 1) * 9 + c2 - 1) as usize],
            1 + 256,
            "1 and 9 kept, 5 struck"
        );
        let given_at = (0..81u32)
            .find(|&k| hand.givens[k as usize] > 0)
            .expect("a given");
        seiyaku_act(
            &mut c,
            &mut hand,
            &on_board(given_at / 9 + 1, given_at % 9 + 1, "domain-3"),
        );
        seiyaku_act(
            &mut c,
            &mut hand,
            &on_board(given_at / 9 + 1, given_at % 9 + 1, "assign-3"),
        );
        let (r3, c3) = free(&hand)[2];
        let v3 = solution[((r3 - 1) * 9 + c3 - 1) as usize];
        seiyaku_act(
            &mut c,
            &mut hand,
            &on_board(r3, c3, &format!("assign-{v3}")),
        );
        seiyaku_act(&mut c, &mut hand, &on_board(r3, c3, "domain-2"));
        assert_eq!(
            hand.marks[((r3 - 1) * 9 + c3 - 1) as usize],
            0,
            "no mark on an assigned variable"
        );
        seiyaku_act(&mut c, &mut hand, &on_board(r2, c2, "retract"));
        assert_eq!(
            hand.marks[((r2 - 1) * 9 + c2 - 1) as usize],
            0,
            "a retraction strikes an unassigned variable's marks"
        );
        // a press, and an act on the Constraints sheet
        seiyaku_act(&mut c, &mut hand, &on_board(5, 5, ""));
        let mut elsewhere = on_board(5, 5, "assign-4");
        elsewhere.sheet = "Constraints".to_string();
        let before = hand.entries;
        seiyaku_act(&mut c, &mut hand, &elsewhere);
        assert_eq!(
            hand.entries, before,
            "an act on another sheet touches no variable"
        );
        // the domains filled with the candidates, every unassigned variable's
        seiyaku_act(&mut c, &mut hand, &on_board(1, 1, "domains"));
        assert!(hand.marks_kept() > 0, "the domains filled");
        for k in 0..81 {
            if hand.grid[k] == 0 {
                assert_eq!(
                    hand.marks[k], hand.candidates[k],
                    "an unassigned variable's domain, its candidates"
                );
            }
        }
        // the grade moved twice, every assignment retracted, a new instance
        seiyaku_act(&mut c, &mut hand, &on_board(1, 1, "grade"));
        seiyaku_act(&mut c, &mut hand, &on_board(1, 1, "grade"));
        assert_eq!((hand.next_grade, hand.grade), (4, 2));
        seiyaku_act(&mut c, &mut hand, &on_board(1, 1, "retract-all"));
        assert_eq!(
            (hand.filled(), hand.marks_kept()),
            (hand.given_count(), 0),
            "every assignment and mark retracted"
        );
        seiyaku_act(&mut c, &mut hand, &on_board(1, 1, "instance"));
        assert_eq!(
            (hand.instances, hand.grade),
            (1, 4),
            "the second instance, at grade 4"
        );
        // the instance satisfied, a value at a time
        let solution = sy::solve(&hand.givens).expect("the second instance's solution");
        for (r, col) in free(&hand) {
            let v = solution[((r - 1) * 9 + col - 1) as usize];
            seiyaku_act(&mut c, &mut hand, &on_board(r, col, &format!("assign-{v}")));
        }
        assert!(hand.satisfied, "the instance satisfied");
        assert_eq!(hand.satisfied_acts, (81 - hand.given_count()) as u64);
        let (r4, c4) = free(&hand)[0];
        seiyaku_act(&mut c, &mut hand, &on_board(r4, c4, "retract"));
        assert!(!hand.satisfied, "a retraction unsatisfies it");
    }

    /// The ladder (`CART.14.1`'s second slice, decision 16), every frame held
    /// to the hand: `I` lit and pressed again, an inference a press; `P` to
    /// the fixed point, a pointing's strikes among its frames; `U` taking back
    /// what inference assigned and the strikes with it; `M` filtering the
    /// marks drawn and not the marks kept; the words put out by another
    /// command; a violation, a wrong value propagated to a contradiction, and
    /// a grade the three techniques do not reach.
    #[test]
    fn seiyaku_s_ladder_is_its_hand_at_every_frame() {
        let Some((text, source)) = seiyaku() else {
            return;
        };
        let seed = 20_261_019u64;
        let mut c = seiyaku_loaded(&text, seed);
        let mut hand = Seiyaku::new(sy::book_of(&source), seed);
        let mut load = on_board(1, 1, "");
        load.left = false;
        seiyaku_act(&mut c, &mut hand, &load);
        let press = |c: &mut Cartridge, hand: &mut Seiyaku, cmd: &str| {
            seiyaku_act(c, hand, &on_board(5, 5, cmd))
        };
        // a grade-3 instance: G from 2 to 3, then N
        press(&mut c, &mut hand, "grade");
        press(&mut c, &mut hand, "instance");
        assert_eq!(hand.grade, 3, "an instance of pointing pairs");
        // I lights the next inference and changes nothing; I again applies it
        press(&mut c, &mut hand, "infer");
        assert!(hand.lit && hand.ladder.kind > 0, "the next inference said");
        assert!(!hand.words().is_empty());
        assert_eq!(hand.filled(), hand.given_count(), "I alone assigns nothing");
        for _ in 0..6 {
            let before = hand.ladder.clone();
            assert_eq!(press(&mut c, &mut hand, "infer"), 3, "an inference a press");
            if before.kind < 3 {
                assert_eq!(
                    hand.grid[before.place - 1],
                    before.value,
                    "the inference applied"
                );
            }
        }
        let by_inference = hand.inferred_count();
        assert!(by_inference > 0, "inference assigned");
        // a command puts the words out
        press(&mut c, &mut hand, "grade");
        assert!(!hand.lit && hand.words().is_empty(), "the light out");
        press(&mut c, &mut hand, "grade");
        press(&mut c, &mut hand, "grade");
        press(&mut c, &mut hand, "grade");
        assert_eq!(hand.next_grade, 3, "the grade round again");
        // P to the fixed point: satisfied, the strikes of a pointing on the way
        let frames = press(&mut c, &mut hand, "propagate");
        assert!(frames <= 165, "inside the settle's K: {frames}");
        assert!(hand.satisfied, "P satisfies a grade-3 instance");
        assert_eq!(hand.ladder.stop, 1);
        assert_eq!(hand.words(), "Satisfied: nothing is left to infer.");
        assert!(
            hand.struck.iter().any(|&s| s > 0),
            "a pointing struck on the way"
        );
        assert_eq!(hand.inferred_count(), 81 - hand.given_count());
        // U takes back what inference assigned, and the strikes with it
        press(&mut c, &mut hand, "retract-inferred");
        assert_eq!(hand.filled(), hand.given_count(), "U retracts inference's");
        assert!(hand.struck.iter().all(|&s| s == 0), "the strikes cleared");
        // a person's assignment kept by U: the solution's value at a free variable
        let solution = sy::solve(&hand.givens).expect("the instance's solution");
        let k = (0..81)
            .find(|&k| hand.givens[k] == 0)
            .expect("a free variable");
        let (r, col) = (k as u32 / 9 + 1, k as u32 % 9 + 1);
        seiyaku_act(
            &mut c,
            &mut hand,
            &on_board(r, col, &format!("assign-{}", solution[k])),
        );
        press(&mut c, &mut hand, "infer");
        press(&mut c, &mut hand, "infer");
        press(&mut c, &mut hand, "retract-inferred");
        assert_eq!(hand.grid[k], solution[k], "U leaves the person's");
        assert_eq!(hand.filled(), hand.given_count() + 1);
        // M: the domains filled, inference narrows them, the filter hides what is no longer allowed
        press(&mut c, &mut hand, "domains");
        for _ in 0..8 {
            press(&mut c, &mut hand, "infer");
        }
        press(&mut c, &mut hand, "filter");
        assert!(hand.filtered);
        let hidden = (0..81)
            .filter(|&k| hand.grid[k] == 0 && hand.drawn(k) != hand.marks[k])
            .count();
        assert!(hidden > 0, "a mark no longer allowed is not drawn");
        let kept = hand.marks_kept();
        press(&mut c, &mut hand, "filter");
        assert!(!hand.filtered && hand.marks_kept() == kept, "kept beneath");
        // a violation: I says so and infers nothing
        press(&mut c, &mut hand, "retract-all");
        let k = (0..81)
            .find(|&k| hand.givens[k] == 0)
            .expect("a free variable");
        let (r, col) = (k as u32 / 9 + 1, k as u32 % 9 + 1);
        let row_given = (0..9)
            .map(|cc| hand.givens[(r as usize - 1) * 9 + cc])
            .find(|&v| v > 0)
            .expect("a given in the row");
        seiyaku_act(
            &mut c,
            &mut hand,
            &on_board(r, col, &format!("assign-{row_given}")),
        );
        press(&mut c, &mut hand, "infer");
        assert_eq!(hand.ladder.stop, 2, "a violated constraint stops it");
        let violations = hand.violated.iter().filter(|&&v| v).count();
        assert_eq!(
            hand.words(),
            format!("Nothing to infer: {violations} variables violate a constraint.")
        );
        press(&mut c, &mut hand, "infer");
        assert_eq!(hand.inferred_count(), 0, "nothing applied");
        // a wrong value the constraints allow, propagated to a contradiction
        let solution = sy::solve(&hand.givens).expect("the instance's solution");
        let mut contradicted = false;
        let free: Vec<usize> = (0..81).filter(|&k| hand.givens[k] == 0).collect();
        'wrong: for k in free {
            let (r, col) = (k as u32 / 9 + 1, k as u32 % 9 + 1);
            press(&mut c, &mut hand, "retract-all");
            let allowed = hand.candidates[k];
            for v in 1..=9u8 {
                if v == solution[k] || allowed & (1 << (v - 1)) == 0 {
                    continue;
                }
                seiyaku_act(&mut c, &mut hand, &on_board(r, col, &format!("assign-{v}")));
                let frames = press(&mut c, &mut hand, "propagate");
                assert!(frames <= 165);
                if matches!(hand.ladder.stop, 3 | 4) {
                    contradicted = true;
                    break 'wrong;
                }
                press(&mut c, &mut hand, "retract-all");
            }
        }
        assert!(contradicted, "a wrong value propagated to a contradiction");
        assert!(hand.words().starts_with("Nothing to infer: "));
        // grade 4: the three techniques stop short
        press(&mut c, &mut hand, "grade");
        press(&mut c, &mut hand, "instance");
        assert_eq!(hand.grade, 4);
        press(&mut c, &mut hand, "propagate");
        assert_eq!(hand.ladder.stop, 5, "beyond the three");
        assert!(!hand.satisfied);
        assert!(hand
            .words()
            .starts_with("Nothing the three techniques can infer: "));
    }

    /// An act's rows written and the act stepped to its settle's end, the
    /// board read off the machine alone: its frames.
    fn seiyaku_press(c: &mut Cartridge, i: &sy::Inputs) -> u32 {
        let rows = format!(
            "(cell \"Input\" \"B11\" {})\n(cell \"Input\" \"B12\" {})\n(cell \"Input\" \"B13\" {})\n(cell \"Input\" \"B19\" {})\n(cell \"Input\" \"B20\" {})",
            i.column,
            i.row,
            u8::from(i.left),
            quoted(&i.sheet),
            quoted(&i.command)
        );
        c.write(&rows).expect("the act's rows");
        let mut frames = 0;
        loop {
            while !c.step(0).done {}
            frames += 1;
            if c.settle() != Settle::Settling {
                assert_eq!(c.settle(), Settle::Settled, "the act settles inside its K");
                return frames;
            }
        }
    }

    /// The book's exam in cells (`CART.14.1`, decision 15): every puzzle of
    /// the book dealt by name, its cartridge's `Deal!B1` written as the
    /// puzzle's number, and `P` pressed once. The three techniques satisfy
    /// every puzzle of the first three grades and none of the fourth, as the
    /// grader says, each inside the settle's K.
    #[test]
    fn seiyaku_s_book_is_propagated_in_cells_as_the_grader_grades_it() {
        let Some((text, source)) = seiyaku() else {
            return;
        };
        let book = sy::book_of(&source);
        let row = "(formula \"Deal\" \"B1\" \"=32*(Lab!$B$5-1)+1+MOD(B10,32)\")";
        assert_eq!(text.matches(row).count(), 1, "Deal!B1's row");
        let mut satisfied = [0usize; 4];
        let mut deepest = 0;
        for (k, puzzle) in book.iter().enumerate() {
            let dealt = text.replacen(row, &format!("(cell \"Deal\" \"B1\" {})", k + 1), 1);
            let mut c = seiyaku_loaded(&dealt, 20_261_019);
            let mut load = on_board(1, 1, "");
            load.left = false;
            seiyaku_press(&mut c, &load);
            let frames = seiyaku_press(&mut c, &on_board(5, 5, "propagate"));
            deepest = deepest.max(frames);
            let grade = usize::from(sy::grade(puzzle));
            assert_eq!(grade, k / sy::PER_GRADE + 1, "the book's block by grade");
            if value_of(&c, "Lab", "B11") == "1" {
                satisfied[grade - 1] += 1;
            } else {
                let words = value_of(&c, "Board", "B11");
                assert!(
                    words.starts_with("\"Nothing the three techniques can infer: "),
                    "puzzle {}: {words}",
                    k + 1
                );
            }
        }
        assert_eq!(satisfied, [32, 32, 32, 0], "the exam by grade");
        assert!(deepest <= 165, "the deepest propagation, {deepest} frames");
    }

    // ---- CART.9: Naught, the bench of gates ----

    use crate::naught as nt;

    /// Naught's cartridge and its source, read from the repository at run
    /// time.
    fn naught() -> Option<(String, String)> {
        Some((
            crate::repository::read("naught/naught.vla")?,
            crate::repository::read("naught/naught.source.vla")?,
        ))
    }

    /// A source of Naught's expanded by the pass, the kit beside it, which the
    /// levels include (`CART.9`'s third slice).
    fn naught_expanded(s: &str) -> String {
        let library = crate::repository::read("common.vla").expect("the kit beside the cartridges");
        let files = [("cartridges/common.vla".to_string(), library)];
        crate::pass::expand(s, "cartridges/naught/naught.source.vla", &files)
            .unwrap_or_else(|r| panic!("the pass: line {}: {}", r.line, r.refusal.text))
            .text
    }

    /// The cartridge of a laid netlist: the committed source, its block the
    /// netlist's and its levels left out (`nt::without_levels`), expanded by
    /// the pass, the bench alone as the bench's tests read it.
    fn naught_built(source: &str, laid: &nt::Laid) -> String {
        let s = nt::with_block(source, &laid.block()).expect("the source holds a block");
        naught_expanded(&nt::without_levels(&s))
    }

    /// The floors' cartridge of a laid netlist: the same, the source's settle,
    /// lesson and levels left out (`nt::floors_source`), as the floors build
    /// their fixtures.
    fn naught_floors(source: &str, laid: &nt::Laid) -> String {
        naught_expanded(
            &nt::floors_source(source, &laid.block()).expect("the source holds a block"),
        )
    }

    fn naught_loaded(text: &str) -> Cartridge {
        Cartridge::load(text, "naught.vla", text.len())
            .unwrap_or_else(|r| panic!("loads: line {}: {}", r.line, r.refusal.text))
    }

    /// Every gate's cell held to the hand's value.
    fn naught_holds(c: &Cartridge, laid: &nt::Laid, gates: &[u8], at: &str) {
        let si = c.machine().find_sheet(nt::SHEET).expect("the Bench");
        for (k, &(r, col)) in laid.cells.iter().enumerate() {
            let cell = nt::a1(r, col, false, false);
            let got = match c.machine().computed((si, r, col)) {
                Some(Computed::Value(Value::Number(x))) => x,
                other => panic!("{at}: the gate {k} at {cell} holds {other:?}"),
            };
            assert!(
                got == f64::from(gates[k]),
                "{at}: the gate {k} at {cell} holds {got}, the hand {}",
                gates[k]
            );
        }
    }

    /// The rows that write each switch whose value `want` changes, as a
    /// person's edit writes a value, `now` following them.
    fn naught_switches(net: &nt::Net, now: &mut [u8], want: &[u8]) -> String {
        let mut rows = Vec::new();
        for (k, (v, &w)) in now.iter_mut().zip(want).enumerate() {
            if *v != w {
                *v = w;
                let (r, col) = net.switches[k];
                rows.push(format!(
                    "(cell \"{}\" \"{}\" {w})",
                    nt::SHEET,
                    nt::a1(r, col, false, false)
                ));
            }
        }
        rows.join("\n")
    }

    /// Every vector of `n` switches.
    fn naught_every_vector(n: usize) -> Vec<Vec<u8>> {
        (0u32..(1 << n))
            .map(|v| (0..n).map(|i| ((v >> i) & 1) as u8).collect())
            .collect()
    }

    /// `count` vectors of `n` switches drawn from the dice.
    fn naught_drawn(n: usize, count: usize, d: &mut nt::Dice) -> Vec<Vec<u8>> {
        (0..count)
            .map(|_| (0..n).map(|_| (d.next() >> 31) as u8).collect())
            .collect()
    }

    /// A laid netlist driven through `vectors`, each written as a person's
    /// edit of the switches it changes and stepped: every gate held to the
    /// hand at every frame, every circuit's outputs to integer + and ×, and
    /// the formula cells the same after every step (`AD-7`).
    fn naught_drive(text: &str, laid: &nt::Laid, vectors: &[Vec<u8>], name: &str) {
        let net = laid.net;
        let mut c = naught_loaded(text);
        let before = formulas(&mut c);
        let mut now = vec![0u8; net.switches.len()];
        assert!(c.step(0).done);
        naught_holds(
            &c,
            laid,
            &net.evaluate(&now),
            &format!("{name}, the first frame"),
        );
        for (i, v) in vectors.iter().enumerate() {
            let rows = naught_switches(net, &mut now, v);
            if !rows.is_empty() {
                c.write(&rows).expect("the switches written");
            }
            assert!(c.step(0).done);
            let gates = net.evaluate(&now);
            naught_holds(&c, laid, &gates, &format!("{name}, vector {i}"));
            net.check(&now, &gates)
                .unwrap_or_else(|e| panic!("{name}, vector {i}: {e}"));
        }
        assert_eq!(
            formulas(&mut c),
            before,
            "{name}: no step wrote a formula (AD-7)"
        );
    }

    /// Each formula of a sheet's record over a window, by its cell.
    fn naught_formulas(c: &Cartridge, window: &str) -> std::collections::HashMap<String, String> {
        let Ok(Viewed::Text(record)) = c.view("grid", nt::SHEET, Some(window)) else {
            panic!("the Bench's record over {window}");
        };
        let head = format!("(formula \"{}\" \"", nt::SHEET);
        record
            .lines()
            .filter_map(|l| l.strip_prefix(head.as_str()))
            .filter_map(|l| l.strip_suffix("\")"))
            .filter_map(|l| l.split_once("\" \""))
            .map(|(cell, text)| (cell.to_string(), text.to_string()))
            .collect()
    }

    /// The committed source's block is the example's, the cartridge the
    /// pass's expansion of the source (`CART.9`, decision 3), and every
    /// gate's formula the generator's text and no other cell a formula.
    #[test]
    fn naught_s_bench_is_the_generator_s_block() {
        let Some((text, source)) = naught() else {
            return;
        };
        let net = nt::Net::shown();
        let laid = nt::Laid::new(&net, nt::Lay::Fill, nt::Switches::Values, nt::Wiring::Now);
        assert_eq!(
            nt::block_of(&source).expect("the source holds a block"),
            laid.block(),
            "the source's block is the example's: cargo run --release --example naught"
        );
        assert_eq!(
            text.replace("\r\n", "\n"),
            naught_expanded(&nt::with_block(&source, &laid.block()).expect("a block"))
                .replace("\r\n", "\n"),
            "the cartridge is its source's expansion, its levels among it"
        );
        let c = naught_loaded(&text);
        // the bench's own extent, its labels' row above it: A1:BI18 for the bench a person loads
        let bottom = net
            .switches
            .iter()
            .chain(&laid.cells)
            .map(|&(r, _)| r)
            .max();
        let right = net
            .switches
            .iter()
            .chain(&laid.cells)
            .map(|&(_, c)| c)
            .max();
        let window = format!(
            "A1:{}",
            nt::a1(bottom.unwrap_or(1), right.unwrap_or(1), false, false)
        );
        assert_eq!(
            window, "A1:BI18",
            "the bench a person loads stands in A1:BI18"
        );
        let formulas = naught_formulas(&c, &window);
        assert_eq!(
            formulas.len(),
            net.gates.len(),
            "a formula a gate, and no other"
        );
        for (k, &(r, col)) in laid.cells.iter().enumerate() {
            let cell = nt::a1(r, col, false, false);
            assert_eq!(
                formulas.get(&cell),
                Some(&laid.formula(k)),
                "the gate {k} at {cell}"
            );
        }
    }

    /// The six gates as the source's macros write them (decision 2), NON-ET
    /// and NEC among them, which neither circuit holds: each a fill down the
    /// four rows of a truth table, its inputs a and b in columns A and B,
    /// every value the hand's and every formula the generator's text.
    #[test]
    fn naught_s_six_gates_are_their_truth_tables() {
        let Some((_, source)) = naught() else {
            return;
        };
        let pairs = [(0u8, 0u8), (0, 1), (1, 0), (1, 1)];
        let mut lines = Vec::new();
        for (i, (a, b)) in pairs.iter().enumerate() {
            lines.push(format!("(cell \"{}\" \"A{}\" {a})", nt::SHEET, i + 1));
            lines.push(format!("(cell \"{}\" \"B{}\" {b})", nt::SHEET, i + 1));
        }
        for (j, kind) in nt::Kind::ALL.iter().enumerate() {
            let col = nt::letters(3 + j as u32);
            let inputs = if kind.arity() == 1 {
                "\"A1\""
            } else {
                "\"A1\" \"B1\""
            };
            lines.push(format!("({} \"{col}1:{col}4\" {inputs})", kind.word()));
        }
        let built = nt::with_block(&source, &lines).expect("the source holds a block");
        let text = naught_expanded(&built);
        let mut c = naught_loaded(&text);
        assert!(c.step(0).done);
        let formulas = naught_formulas(&c, "A1:H4");
        let si = c.machine().find_sheet(nt::SHEET).expect("the Bench");
        for (j, kind) in nt::Kind::ALL.iter().enumerate() {
            let col = 3 + j as u32;
            for (i, &(a, b)) in pairs.iter().enumerate() {
                let r = i as u32 + 1;
                let cell = nt::a1(r, col, false, false);
                let want = kind.apply(a, if kind.arity() == 1 { 0 } else { b });
                match c.machine().computed((si, r, col)) {
                    Some(Computed::Value(Value::Number(x))) => assert!(
                        x == f64::from(want),
                        "{} of {a} and {b} at {cell} is {x}, the hand {want}",
                        kind.word()
                    ),
                    other => panic!("{} at {cell} holds {other:?}", kind.word()),
                }
                assert_eq!(
                    formulas.get(&cell),
                    Some(&kind.formula(&format!("A{r}"), &format!("B{r}"))),
                    "{}'s formula at {cell}",
                    kind.word()
                );
            }
        }
    }

    /// The stimulus by hand (decision 6): every switch a hash of the frame,
    /// held at every frame to `stimulus`, and every gate to the netlist, laid
    /// by fill and shuffled, as the floors' runner holds its two fixtures,
    /// built as it builds them, the settle left out.
    #[test]
    fn naught_s_stimulus_is_its_hand_s() {
        let Some((_, source)) = naught() else {
            return;
        };
        let net = nt::Net::bench(nt::BENCH.0, nt::BENCH.1);
        for lay in [nt::Lay::Fill, nt::Lay::Shuffled] {
            let laid = nt::Laid::new(&net, lay, nt::Switches::Stimulus, nt::Wiring::Now);
            let mut c = naught_loaded(&naught_floors(&source, &laid));
            let si = c.machine().find_sheet(nt::SHEET).expect("the Bench");
            let mut last: Vec<u8> = Vec::new();
            for frame in 1..=12u64 {
                assert!(c.step(0).done);
                let switches: Vec<u8> = net
                    .switches
                    .iter()
                    .map(|&(r, col)| nt::stimulus(r, col, frame))
                    .collect();
                for (k, &(r, col)) in net.switches.iter().enumerate() {
                    match c.machine().computed((si, r, col)) {
                        Some(Computed::Value(Value::Number(x))) => assert!(
                            x == f64::from(switches[k]),
                            "{lay:?}, frame {frame}: the switch at {} is {x}, the hand {}",
                            nt::a1(r, col, false, false),
                            switches[k]
                        ),
                        other => panic!("{lay:?}, frame {frame}: a switch holds {other:?}"),
                    }
                }
                naught_holds(
                    &c,
                    &laid,
                    &net.evaluate(&switches),
                    &format!("{lay:?}, frame {frame}"),
                );
                if !last.is_empty() {
                    let flipped = switches.iter().zip(&last).filter(|(x, y)| x != y).count();
                    assert!(
                        flipped * 4 > switches.len() && flipped * 4 < 3 * switches.len(),
                        "{lay:?}, frame {frame}: {flipped} of {} switches flipped, where about half do",
                        switches.len()
                    );
                }
                last = switches;
            }
        }
    }

    /// The bench a person loads, a 16-bit adder and an 8 by 8 multiplier:
    /// sixty frames of every switch drawn again, sixty of one switch flipped,
    /// and the deepest ripple, the adder's carry-in flipped under a all ones
    /// and b none, every gate held to the hand at every frame.
    #[test]
    fn naught_s_bench_is_its_hand_at_every_frame() {
        let Some((text, _)) = naught() else {
            return;
        };
        let net = nt::Net::shown();
        let laid = nt::Laid::new(&net, nt::Lay::Fill, nt::Switches::Values, nt::Wiring::Now);
        let n = net.switches.len();
        let mut d = nt::Dice(9);
        let mut vectors = naught_drawn(n, 60, &mut d);
        let mut v = vectors[59].clone();
        for _ in 0..60 {
            let k = d.below(n);
            v[k] ^= 1;
            vectors.push(v.clone());
        }
        let nt::Circuit::Adder { a, b, carry, .. } = &net.circuits[0] else {
            panic!("the bench's first circuit is its adder");
        };
        let mut deep = v.clone();
        for &k in a {
            deep[k as usize] = 1;
        }
        for &k in b {
            deep[k as usize] = 0;
        }
        deep[*carry as usize] = 0;
        vectors.push(deep.clone());
        deep[*carry as usize] = 1;
        vectors.push(deep);
        naught_drive(&text, &laid, &vectors, "the bench");
    }

    /// The committed bench settles (slice 1's hand test): the load's act
    /// computes every gate in its own frame and one settle step finds nothing
    /// moved, so the page opens the bench on its values; and an act, a switch
    /// written, is two frames the same way, the Clock counting acts.
    #[test]
    fn naught_s_bench_opens_on_its_values_and_an_act_is_two_frames() {
        let Some((text, _)) = naught() else {
            return;
        };
        let net = nt::Net::shown();
        let laid = nt::Laid::new(&net, nt::Lay::Fill, nt::Switches::Values, nt::Wiring::Now);
        let mut c = naught_loaded(&text);
        assert_eq!(c.manifest().settle, Some(65536));
        let mut switches = vec![0u8; net.switches.len()];
        for act in 0..3usize {
            if act > 0 {
                let k = act * 7;
                switches[k] = 1;
                let (r, col) = net.switches[k];
                let row = format!(
                    "(cell \"{}\" \"{}\" 1)",
                    nt::SHEET,
                    nt::a1(r, col, false, false)
                );
                c.write(&row).expect("a switch written");
            }
            assert!(c.step(0).done);
            assert_eq!(
                c.settle(),
                Settle::Settling,
                "act {act}: its own frame moved the bench"
            );
            naught_holds(&c, &laid, &net.evaluate(&switches), &format!("act {act}"));
            assert!(c.step(0).done);
            assert_eq!(
                c.settle(),
                Settle::Settled,
                "act {act}: one settle step found nothing moved"
            );
            assert_eq!(c.machine().changed(), 0, "act {act}: the settle step");
            assert_eq!(
                value_of(&c, "Clock", "B1"),
                (act + 1).to_string(),
                "the Clock counts acts"
            );
        }
    }

    /// The circuits equal integer + and × over every vector of their
    /// switches where those are few, and a drawn suite where they are many,
    /// laid by fill and shuffled with every gate its own shape (decisions 5
    /// and 14).
    #[test]
    fn naught_s_circuits_are_plus_and_times_laid_by_fill_and_shuffled() {
        let Some((_, source)) = naught() else {
            return;
        };
        let mut d = nt::Dice(17);
        for (adder, multiplier, every) in [
            (4, 0, true),
            (0, 4, true),
            (1, 1, true),
            (2, 3, true),
            (7, 5, false),
            (64, 16, false),
        ] {
            let net = nt::Net::bench(adder, multiplier);
            let vectors = if every {
                naught_every_vector(net.switches.len())
            } else {
                naught_drawn(net.switches.len(), 40, &mut d)
            };
            for lay in [nt::Lay::Fill, nt::Lay::Shuffled] {
                let laid = nt::Laid::new(&net, lay, nt::Switches::Values, nt::Wiring::Now);
                let text = naught_built(&source, &laid);
                naught_drive(
                    &text,
                    &laid,
                    &vectors,
                    &format!("the {adder}-bit adder and the {multiplier} by {multiplier} multiplier, {lay:?}"),
                );
            }
        }
    }

    /// The census `describe` prints is the generator's own count (decision
    /// 6): the plan row, and every shape row's cells, levels, runs and cells
    /// alone, by its first cell; by fill and shuffled, the switches values
    /// or a hash of the frame, every gate reading its inputs in the frame or
    /// in the last.
    #[test]
    fn naught_s_census_is_the_generator_s() {
        let Some((_, source)) = naught() else {
            return;
        };
        for (adder, multiplier) in [(16, 8), (64, 16), (5, 3)] {
            let net = nt::Net::bench(adder, multiplier);
            for lay in [nt::Lay::Fill, nt::Lay::Shuffled] {
                for switches in [nt::Switches::Values, nt::Switches::Stimulus] {
                    for wiring in [nt::Wiring::Now, nt::Wiring::Last] {
                        let laid = nt::Laid::new(&net, lay, switches, wiring);
                        let c = naught_loaded(&naught_built(&source, &laid));
                        let described = c.describe();
                        let at = format!(
                            "the {adder}-bit adder and the {multiplier} by {multiplier} multiplier, {lay:?}, {switches:?}, {wiring:?}"
                        );
                        let plan = described
                            .lines()
                            .find(|l| l.starts_with("(plan "))
                            .expect("a plan row");
                        assert_eq!(plan, laid.census().row(), "{at}: the plan row");
                        if wiring == nt::Wiring::Now {
                            assert_eq!(
                                laid.census().levels,
                                net.depth() + usize::from(switches == nt::Switches::Stimulus),
                                "{at}: the levels, the netlist's depth and the stimulus's own"
                            );
                        }
                        let rows: Vec<(&str, &str)> = described
                            .lines()
                            .filter(|l| l.starts_with("(shape "))
                            .map(|l| {
                                let first = l.split('"').nth(3).expect("a shape's first cell");
                                let facts = &l[l.find(" (cells ").expect("a shape's cells") + 1..];
                                (first, facts)
                            })
                            .collect();
                        let want = laid.shapes();
                        assert_eq!(rows.len(), want.len(), "{at}: the shape rows");
                        for (s, (first, facts)) in want.iter().zip(&rows) {
                            assert_eq!(
                                *first,
                                nt::a1(s.first.0, s.first.1, false, false),
                                "{at}: a shape's first cell"
                            );
                            assert!(
                                facts.starts_with(&s.row()),
                                "{at}: the shape at {first} prints {facts}, the generator counts {}",
                                s.row()
                            );
                        }
                    }
                }
            }
        }
    }

    /// The teacher's rate (decision 8): every gate reading its inputs'
    /// twins, so that each frame is one gate delay of the frame before. Every
    /// frame of every settle held to the hand's delay, the cells changed the
    /// gates the delay changed, until a frame changes nothing; and the
    /// adder's deepest ripple, its carry-in flipped under a all ones and b
    /// none, settles in 2n + 2 frames, the critical path counted in frames.
    #[test]
    fn naught_s_teacher_s_rate_is_its_hand_s_gate_delay() {
        let Some((_, source)) = naught() else {
            return;
        };
        for (adder, multiplier) in [(16, 0), (0, 4), (16, 8)] {
            let net = nt::Net::bench(adder, multiplier);
            for lay in [nt::Lay::Fill, nt::Lay::Shuffled] {
                let laid = nt::Laid::new(&net, lay, nt::Switches::Values, nt::Wiring::Last);
                let mut c = naught_loaded(&naught_built(&source, &laid));
                let at = format!("the {adder}-bit adder and the {multiplier} by {multiplier} multiplier, {lay:?}");
                let mut now = vec![0u8; net.switches.len()];
                let mut seen = now.clone();
                let mut last = vec![0u8; net.gates.len()];
                let settle = |c: &mut Cartridge,
                              now: &[u8],
                              seen: &mut Vec<u8>,
                              last: &mut Vec<u8>,
                              what: &str|
                 -> usize {
                    let mut frames = 0;
                    loop {
                        assert!(c.step(0).done);
                        frames += 1;
                        let next = net.delay(seen, last);
                        naught_holds(c, &laid, &next, &format!("{at}, {what}, frame {frames}"));
                        let moved = next.iter().zip(last.iter()).filter(|(x, y)| x != y).count();
                        // A first value counts as a change (KERNEL.48): the load's first frame gives
                        // every gate one.
                        let counted = if what == "the load" && frames == 1 {
                            net.gates.len()
                        } else {
                            moved
                        };
                        assert_eq!(
                            c.machine().changed(),
                            counted,
                            "{at}, {what}, frame {frames}: the cells changed"
                        );
                        *last = next;
                        *seen = now.to_vec();
                        if moved == 0 && frames > 1 {
                            return frames;
                        }
                        assert!(frames < 10_000, "{at}, {what}: the bench never settles");
                    }
                };
                settle(&mut c, &now, &mut seen, &mut last, "the load");
                let mut d = nt::Dice(23);
                for (i, v) in naught_drawn(net.switches.len(), 12, &mut d)
                    .iter()
                    .enumerate()
                {
                    let rows = naught_switches(&net, &mut now, v);
                    if !rows.is_empty() {
                        c.write(&rows).expect("the switches written");
                    }
                    settle(&mut c, &now, &mut seen, &mut last, &format!("vector {i}"));
                    net.check(&now, &last)
                        .unwrap_or_else(|e| panic!("{at}, vector {i}, settled: {e}"));
                }
                if let Some(nt::Circuit::Adder {
                    a, b, carry, bits, ..
                }) = net.circuits.first()
                {
                    let mut deep = now.clone();
                    for &k in a {
                        deep[k as usize] = 1;
                    }
                    for &k in b {
                        deep[k as usize] = 0;
                    }
                    deep[*carry as usize] = 0;
                    let rows = naught_switches(&net, &mut now, &deep);
                    if !rows.is_empty() {
                        c.write(&rows).expect("the switches written");
                    }
                    settle(&mut c, &now, &mut seen, &mut last, "the ripple's setting");
                    deep[*carry as usize] = 1;
                    let rows = naught_switches(&net, &mut now, &deep);
                    c.write(&rows).expect("the carry-in written");
                    let frames = settle(&mut c, &now, &mut seen, &mut last, "the deepest ripple");
                    assert_eq!(frames, 2 * bits + 2, "{at}: the deepest ripple's frames");
                    net.check(&now, &last)
                        .unwrap_or_else(|e| panic!("{at}, the deepest ripple: {e}"));
                }
            }
        }
    }

    /// Naught's committed replay held to the hand at every frame (`CART.9`,
    /// decisions 14 and 26): the Bench's switches as the replay's rows leave
    /// them, each 0 or 1, every gate the netlist's value at full rate, and the
    /// circuits integer + and ×; and the game by hand, its acts the replay's
    /// Input rows as the recorder logged them, the engine's release of an
    /// act's press and command mirrored after its frame, and a person's rows
    /// into the levels.
    struct NaughtHand<'n> {
        laid: nt::Laid<'n>,
        switches: Vec<u8>,
        frames: usize,
        edits: usize,
        lit: usize,
        game: nt::Game,
        input: nt::Acted,
        written: usize,
    }

    impl<'n> NaughtHand<'n> {
        fn new(net: &'n nt::Net) -> NaughtHand<'n> {
            NaughtHand {
                laid: nt::Laid::new(net, nt::Lay::Fill, nt::Switches::Values, nt::Wiring::Now),
                switches: vec![0; net.switches.len()],
                frames: 0,
                edits: 0,
                lit: 0,
                game: nt::Game::new(),
                input: nt::Acted::default(),
                written: 0,
            }
        }

        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            let net = self.laid.net;
            let at = format!("naught's replay, frame {frame}");
            for row in rows {
                let Form::List(l) = row else {
                    panic!("{at}: the hand models no row {row:?}")
                };
                let [Form::Sym(head), Form::Str(sheet), Form::Str(addr), value] =
                    l.items.as_slice()
                else {
                    panic!("{at}: the hand models no row {row:?}")
                };
                if head == "cell" && sheet == "Input" {
                    let number = |v: &Form| match v {
                        Form::Sym(n) => n
                            .parse::<u32>()
                            .unwrap_or_else(|_| panic!("{at}: Input!{addr} {n}")),
                        other => panic!("{at}: Input!{addr} is written {other:?}"),
                    };
                    let text = |v: &Form| match v {
                        Form::Str(t) => t.clone(),
                        other => panic!("{at}: Input!{addr} is written {other:?}"),
                    };
                    match addr.as_str() {
                        "B11" => self.input.col = number(value),
                        "B12" => self.input.row = number(value),
                        "B13" => self.input.press = number(value) == 1,
                        "B14" | "B15" => {}
                        "B19" => self.input.sheet = text(value),
                        "B20" => self.input.command = text(value),
                        _ => panic!("{at}: the hand models no Input row {addr}"),
                    }
                    continue;
                }
                if head != "cell" || sheet != nt::SHEET {
                    let what = match (head.as_str(), value) {
                        ("formula", Form::Str(f)) => {
                            nt::Written::formula(f).unwrap_or_else(|e| panic!("{at}: {e}"))
                        }
                        ("cell", Form::Sym(n)) => nt::Written::Value(nt::Val::Num(
                            n.parse()
                                .unwrap_or_else(|_| panic!("{at}: {sheet}!{addr} {n}")),
                        )),
                        ("cell", Form::Str(t)) => nt::Written::Value(nt::Val::Text(t.clone())),
                        _ => panic!("{at}: the hand models no row {row:?}"),
                    };
                    self.game
                        .write(sheet, nt::rect(addr), what)
                        .unwrap_or_else(|e| panic!("{at}: {e}"));
                    self.written += 1;
                    continue;
                }
                let k = net
                    .switches
                    .iter()
                    .position(|&(r, col)| nt::a1(r, col, false, false) == *addr)
                    .unwrap_or_else(|| panic!("{at}: {addr} is no switch of the bench"));
                self.switches[k] = match value {
                    Form::Sym(n) if n == "0" => 0,
                    Form::Sym(n) if n == "1" => 1,
                    other => panic!(
                        "{at}: the switch {addr} is written {other:?}, where the hand holds 0 or 1"
                    ),
                };
                self.edits += 1;
            }
            let gates = net.evaluate(&self.switches);
            naught_holds(c, &self.laid, &gates, &at);
            net.check(&self.switches, &gates)
                .unwrap_or_else(|e| panic!("{at}: {e}"));
            // a frame with rows is an act's, and one with none a settle
            // step's, before which the engine released the act's press and
            // command
            if rows.is_empty() {
                self.game.frame(None);
            } else {
                self.game.frame(Some(&self.input));
                self.input.press = false;
                self.input.command.clear();
            }
            naught_game_holds(c, &self.game, &at);
            self.frames += 1;
            self.lit = gates.iter().filter(|&&g| g == 1).count();
        }
    }

    // ---- Naught's levels (CART.9's third slice): the game, each level played as a person plays it ----

    /// A cell's value as the page draws it: a number in its shortest
    /// spelling, a text as itself, and the empty text for an empty cell.
    fn naught_cell(c: &Cartridge, sheet: &str, addr: &str) -> String {
        let (mut col, mut row) = (0u32, 0u32);
        for ch in addr.chars() {
            if ch.is_ascii_alphabetic() {
                col = col * 26 + (ch.to_ascii_uppercase() as u32 - 64);
            } else {
                row = row * 10 + ch.to_digit(10).expect("an address");
            }
        }
        let si = c.machine().find_sheet(sheet).expect("the sheet");
        match c.machine().computed((si, row, col)) {
            Some(Computed::Value(Value::Number(n))) => format!("{n}"),
            Some(Computed::Value(Value::Text(t))) => t.clone(),
            Some(Computed::Value(Value::Empty)) | None => String::new(),
            other => format!("{other:?}"),
        }
    }

    /// The frames of an act and its settle, the host's loop at rate 0: steps
    /// until a frame is done, and again while the grid settles.
    fn naught_settled(c: &mut Cartridge) -> u32 {
        let mut frames = 0;
        loop {
            while !c.step(0).done {}
            frames += 1;
            if c.settle() != Settle::Settling {
                assert_eq!(c.settle(), Settle::Settled, "the act settles inside its K");
                return frames;
            }
            assert!(frames < 70_000, "the act never settles");
            for row in derived_rows(c) {
                c.write(&row).unwrap_or_else(|e| panic!("{row}: {e:?}"));
            }
        }
    }

    /// A person's act on a sheet, as the host makes one at rate 0 for a
    /// version 6 cartridge: the Input rows of its place, its press and its
    /// command, then its frame and its settle; the frames it took.
    fn naught_act(
        c: &mut Cartridge,
        sheet: &str,
        at: (u32, u32),
        press: bool,
        command: &str,
    ) -> u32 {
        let rows = format!(
            "(cell \"Input\" \"B11\" {})\n(cell \"Input\" \"B12\" {})\n(cell \"Input\" \"B13\" {})\n(cell \"Input\" \"B19\" {})\n(cell \"Input\" \"B20\" {})",
            at.0,
            at.1,
            u8::from(press),
            quoted(sheet),
            quoted(command)
        );
        c.write(&rows).expect("the act's rows");
        naught_settled(c)
    }

    /// A person's row, a gate or an output written as the palette writes it,
    /// an act of its own.
    fn naught_wrote(c: &mut Cartridge, sheet: &str, addr: &str, formula: &str) -> u32 {
        c.write(&format!(
            "(formula {} {} {})",
            quoted(sheet),
            quoted(addr),
            quoted(formula)
        ))
        .unwrap_or_else(|e| panic!("{sheet}!{addr} {formula}: {e:?}"));
        naught_settled(c)
    }

    /// Naught as a person loads it, its load's act settled; `None` without
    /// the repository's cartridges.
    fn naught_game() -> Option<Cartridge> {
        let (text, _) = naught()?;
        let mut c = naught_loaded(&text);
        naught_settled(&mut c);
        Some(c)
    }

    /// A level's solution: its sheet's name, its row of the Lab, its inputs,
    /// and its gates, each a cell and its formula.
    type NaughtSolution = (
        &'static str,
        u32,
        u32,
        &'static [(&'static str, &'static str)],
    );

    /// The levels, each with a solution at its least known; XIII's, XIV's and
    /// XV's in the hand's tables.
    const NAUGHT_LEVELS: [NaughtSolution; 15] = [
        ("I NON", 11, 2, &[("J3", "=1-A3*A3")]),
        ("II ET", 12, 4, &[("C3", "=1-A3*A4"), ("J3", "=1-C3")]),
        (
            "III VEL",
            13,
            4,
            &[("C3", "=1-A3"), ("C4", "=1-A4"), ("J3", "=1-C3*C4")],
        ),
        (
            "IV AUT",
            14,
            4,
            &[("C3", "=MAX(A3,A4)"), ("C4", "=1-A3*A4"), ("J3", "=C3*C4")],
        ),
        (
            "V ELIGE",
            15,
            8,
            &[
                ("C3", "=MOD(A3+A4,2)"),
                ("C4", "=A5*C3"),
                ("J3", "=MOD(A3+C4,2)"),
            ],
        ),
        (
            "VI DISTRIBUE",
            16,
            4,
            &[("J4", "=A3*A4"), ("J3", "=MOD(A3+J4,2)")],
        ),
        (
            "VII SEMIS",
            17,
            4,
            &[("J3", "=MOD(A3+A4,2)"), ("J4", "=A3*A4")],
        ),
        (
            "VIII SUMMA",
            18,
            8,
            &[
                ("C3", "=MOD(A3+A4,2)"),
                ("J3", "=MOD(C3+A5,2)"),
                ("C4", "=A3*A4"),
                ("C5", "=C3*A5"),
                ("J4", "=MAX(C4,C5)"),
            ],
        ),
        (
            "IX QUATTUOR",
            19,
            512,
            &[
                ("C3", "=MOD(A3+A7,2)"),
                ("D3", "=A3*A7"),
                ("E3", "=C3*A11"),
                ("F3", "=MAX(D3,E3)"),
                ("J3", "=MOD(C3+A11,2)"),
                ("C4", "=MOD(A4+A8,2)"),
                ("D4", "=A4*A8"),
                ("E4", "=C4*F3"),
                ("F4", "=MAX(D4,E4)"),
                ("J4", "=MOD(C4+F3,2)"),
                ("C5", "=MOD(A5+A9,2)"),
                ("D5", "=A5*A9"),
                ("E5", "=C5*F4"),
                ("F5", "=MAX(D5,E5)"),
                ("J5", "=MOD(C5+F4,2)"),
                ("C6", "=MOD(A6+A10,2)"),
                ("D6", "=A6*A10"),
                ("E6", "=C6*F5"),
                ("J7", "=MAX(D6,E6)"),
                ("J6", "=MOD(C6+F5,2)"),
            ],
        ),
        ("X MORA", 20, 4, &[("J3", "=A3")]),
        ("XI TENE", 21, 8, &[("J3", "=IF(A3,A4,A5)")]),
        (
            "XII MEMORIA",
            22,
            512,
            &[
                ("J3", "=IF($A$3,A4,A8)"),
                ("J4", "=IF($A$3,A5,A9)"),
                ("J5", "=IF($A$3,A6,A10)"),
                ("J6", "=IF($A$3,A7,A11)"),
            ],
        ),
        ("XIII NUMERA", 23, 64, &nt::NUMERA_GATES),
        ("XIV RATIO", 24, 1024, &nt::RATIO_GATES),
        ("XV MACHINA", 25, 2048, &nt::MACHINA_GATES),
    ];

    /// Every level solved at its least known and tested by T to a pass:
    /// every input a frame, the frames the inputs and two, the result 1,
    /// three stars, and the verdict said. Each test stands on its last input,
    /// the switches holding its bits.
    #[test]
    fn naught_s_levels_pass_their_least_known_solutions() {
        let Some(mut c) = naught_game() else {
            return;
        };
        for (k, (sheet, row, inputs, gates)) in NAUGHT_LEVELS.iter().enumerate() {
            let least = nt::LEVELS[k].least;
            for (addr, formula) in gates.iter() {
                naught_wrote(&mut c, sheet, addr, formula);
            }
            let frames = naught_act(&mut c, sheet, (1, 3), false, "test");
            assert_eq!(
                frames,
                inputs + 2,
                "{sheet}: T's frames, an input a frame, its end and the proof"
            );
            let lab = |col: &str| naught_cell(&c, "Lab", &format!("{col}{row}"));
            assert_eq!(lab("B"), "1", "{sheet}: the test passes");
            assert_eq!(
                lab("C"),
                format!("{}", inputs - 1),
                "{sheet}: it stops at its last input"
            );
            assert_eq!(lab("E"), format!("{least}"), "{sheet}: its gates");
            assert_eq!(lab("H"), "★★★", "{sheet}: its stars");
            assert_eq!(
                naught_cell(&c, sheet, "N9"),
                if k == nt::MACHINA {
                    "Probatum: all 2,048 pass, every word at every A. Testing, said Dijkstra, shows the presence of bugs, never their absence.".to_string()
                } else {
                    format!("Quod erat demonstrandum: every one of its {inputs} inputs passes.")
                },
                "{sheet}: its verdict"
            );
            assert_eq!(
                naught_cell(&c, sheet, "N8")
                    .chars()
                    .rev()
                    .take(3)
                    .collect::<String>(),
                "★★★",
                "{sheet}: its reckoning"
            );
            // XV's word is the ROM's after a pass, and its p and its B drawn by lot
            let switches = if k == nt::MACHINA {
                0
            } else {
                inputs.trailing_zeros()
            };
            for i in 0..switches {
                assert_eq!(
                    naught_cell(&c, sheet, &format!("A{}", 3 + i)),
                    "1",
                    "{sheet}: its last input's bit {i}"
                );
            }
            assert_eq!(
                naught_cell(&c, "Lab", "B5"),
                "0",
                "{sheet}: the test is over"
            );
        }
    }

    /// A wrong gate fails at the first input it gets wrong, the board standing
    /// on it: VEL written for ET at II fails at a = 1, b = 0, the second input;
    /// a fix and T again pass; and the stars count the gates, ★★ within the
    /// budget and ★ past it.
    #[test]
    fn naught_s_test_stops_at_the_first_wrong_input_and_counts_the_gates() {
        let Some(mut c) = naught_game() else {
            return;
        };
        naught_wrote(&mut c, "II ET", "J3", "=MAX(A3,A4)");
        let frames = naught_act(&mut c, "II ET", (1, 3), false, "test");
        assert_eq!(frames, 4, "two inputs, the stop and the proof");
        assert_eq!(naught_cell(&c, "Lab", "B12"), "2", "the test fails");
        assert_eq!(
            naught_cell(&c, "Lab", "C12"),
            "1",
            "at the second input, its number 1"
        );
        assert_eq!(
            (
                naught_cell(&c, "II ET", "A3"),
                naught_cell(&c, "II ET", "A4")
            ),
            ("1".to_string(), "0".to_string()),
            "the board stands on a = 1, b = 0"
        );
        assert_eq!(
            (
                naught_cell(&c, "II ET", "J3"),
                naught_cell(&c, "II ET", "M3")
            ),
            ("1".to_string(), "0".to_string()),
            "the output against its due"
        );
        assert_eq!(
            naught_cell(&c, "II ET", "L3"),
            "●",
            "the lamp lit where it should be dark"
        );
        assert_eq!(
            naught_cell(&c, "II ET", "N9"),
            "The test stops at input 2 of 4, standing on the board: a lamp differs from its due.",
            "its verdict"
        );
        assert_eq!(naught_cell(&c, "Lab", "H12"), "☆☆☆", "no star for a fail");
        // three gates, the budget's: ET as NON of NON-ET with a wire to J3
        naught_wrote(&mut c, "II ET", "C3", "=1-A3*A4");
        naught_wrote(&mut c, "II ET", "C4", "=1-C3");
        naught_wrote(&mut c, "II ET", "J3", "=C4");
        naught_act(&mut c, "II ET", (1, 3), false, "test");
        assert_eq!(
            (naught_cell(&c, "Lab", "B12"), naught_cell(&c, "Lab", "E12")),
            ("1".to_string(), "3".to_string()),
            "a pass at three gates"
        );
        assert_eq!(naught_cell(&c, "Lab", "H12"), "★★☆", "within the budget, 3");
        naught_wrote(&mut c, "II ET", "D3", "=C3");
        naught_act(&mut c, "II ET", (1, 3), false, "test");
        assert_eq!(
            naught_cell(&c, "Lab", "H12"),
            "★☆☆",
            "past the budget, a gate idle"
        );
    }

    /// The keys of a level: Space toggles the switch the selection stands
    /// on, 1 and 0 set it, a click toggles it, and nothing else moves; R sets
    /// the level's switches to 0 and forgets its test; N and P name the next
    /// and the previous level in the Camera's third row at their act alone.
    #[test]
    fn naught_s_level_keys_set_switches_and_move_between_levels() {
        let Some(mut c) = naught_game() else {
            return;
        };
        let a3 = |c: &Cartridge| naught_cell(c, "V ELIGE", "A3");
        assert_eq!(
            naught_act(&mut c, "V ELIGE", (1, 3), false, "toggle"),
            3,
            "an act, the step its command is released at, and the proof"
        );
        assert_eq!(a3(&c), "1", "Space toggles a on");
        naught_act(&mut c, "V ELIGE", (1, 3), false, "zero");
        assert_eq!(a3(&c), "0", "0 sets it");
        naught_act(&mut c, "V ELIGE", (1, 3), false, "one");
        assert_eq!(a3(&c), "1", "1 sets it");
        naught_act(&mut c, "V ELIGE", (1, 3), true, "");
        assert_eq!(a3(&c), "0", "a click toggles it");
        naught_act(&mut c, "V ELIGE", (1, 5), false, "toggle");
        assert_eq!(naught_cell(&c, "V ELIGE", "A5"), "1", "s on");
        naught_act(&mut c, "V ELIGE", (3, 3), false, "toggle");
        naught_act(&mut c, "IV AUT", (1, 3), false, "toggle");
        assert_eq!(
            (a3(&c), naught_cell(&c, "V ELIGE", "A5")),
            ("0".to_string(), "1".to_string()),
            "a key elsewhere moves no switch here"
        );
        assert_eq!(
            naught_cell(&c, "IV AUT", "A3"),
            "1",
            "the other level's own switch"
        );
        naught_act(&mut c, "V ELIGE", (1, 3), false, "reset");
        assert_eq!(
            naught_cell(&c, "V ELIGE", "A5"),
            "0",
            "R sets the level's switches to 0"
        );
        assert_eq!(naught_cell(&c, "IV AUT", "A3"), "1", "and no other level's");
        // N and P from the level shown, the Camera naming the sheet at their act and the empty text after
        c.write("(cell \"Input\" \"B11\" 1)\n(cell \"Input\" \"B12\" 3)\n(cell \"Input\" \"B13\" 0)\n(cell \"Input\" \"B19\" \"V ELIGE\")\n(cell \"Input\" \"B20\" \"next\")")
            .expect("N's rows");
        while !c.step(0).done {}
        assert_eq!(
            naught_cell(&c, "Camera", "B3"),
            "VI DISTRIBUE",
            "N shows the next level at its act"
        );
        naught_settled(&mut c);
        assert_eq!(naught_cell(&c, "Camera", "B3"), "", "and names none after");
        assert_eq!(naught_cell(&c, "Lab", "B2"), "6", "the level counted");
        naught_act(&mut c, "I NON", (1, 3), false, "previous");
        assert_eq!(naught_cell(&c, "Lab", "B2"), "1", "P from I stays at I");
        naught_act(&mut c, "IX QUATTUOR", (1, 3), false, "next");
        assert_eq!(naught_cell(&c, "Lab", "B2"), "10", "N from IX moves to X");
        naught_act(&mut c, "XV MACHINA", (1, 3), false, "next");
        assert_eq!(naught_cell(&c, "Lab", "B2"), "15", "N from XV stays at XV");
        // R forgets a level's test
        naught_wrote(&mut c, "I NON", "J3", "=1-A3*A3");
        naught_act(&mut c, "I NON", (1, 3), false, "test");
        assert_eq!(naught_cell(&c, "Lab", "B11"), "1", "passed");
        naught_act(&mut c, "I NON", (1, 3), false, "reset");
        assert_eq!(
            (
                naught_cell(&c, "Lab", "B11"),
                naught_cell(&c, "I NON", "A3")
            ),
            ("0".to_string(), "0".to_string()),
            "R forgets it"
        );
    }

    /// A level's gates read by their formulas (the short slice of
    /// 2026-10-24): every shape of the hand's table written into I's room, each
    /// cell's kind on the Gates sheet the table's and the hand's; its gates
    /// every formula, those outside the set the 30 past NON-ET, the first of
    /// them and the first error named in its reckoning and its verdict.
    #[test]
    fn naught_s_gates_are_read_by_their_formulas() {
        let Some(mut c) = naught_game() else {
            return;
        };
        let place = |i: usize| (4 + i as u32 / 6, 5 + i as u32 % 6);
        for (i, (f, _, _)) in nt::SHAPES.iter().enumerate() {
            let (row, col) = place(i);
            naught_wrote(&mut c, "I NON", &address(row, col), f);
        }
        for (i, (f, at_i, _)) in nt::SHAPES.iter().enumerate() {
            let (row, col) = place(i);
            assert_eq!(
                naught_cell(&c, "Gates", &address(row, col + 10)),
                format!("{at_i}"),
                "{f}, the Gates sheet's kind of I!{}",
                address(row, col)
            );
            assert_eq!(
                nt::kind(&nt::gate_text(f), &nt::inputs_of(0)),
                *at_i,
                "{f}, the hand's kind"
            );
            assert_eq!(
                naught_cell(&c, "Gates", &address(row, col)),
                nt::gate_text(f),
                "{f}, the Gates sheet's text"
            );
        }
        let lab = |col: &str| naught_cell(&c, "Lab", &format!("{col}11"));
        assert_eq!(
            (lab("E"), lab("Q"), lab("R"), lab("S")),
            (
                "35".to_string(),
                "30".to_string(),
                "F4".to_string(),
                "I8".to_string()
            ),
            "I's gates, those outside the set, the first of them and the first error"
        );
        assert_eq!(lab("P"), nt::inputs_of(0), "I's inputs");
        assert_eq!(
            naught_cell(&c, "I NON", "N8"),
            "Gates 35, 30 outside the set given, the first at F4; the budget 2, the least known 1: ☆☆☆"
        );
        assert_eq!(
            naught_cell(&c, "I NON", "N9"),
            "I8 holds #VALUE!: it or a cell it reads takes a text for a number, and an emptied cell holds one. Ex nihilo nihil fit."
        );
    }

    /// An error named, and a test's stars its own: III's input emptied by
    /// Delete makes J3 an error, its lamp a question mark and its verdict the
    /// cell's name, before T and where T stops; VII's idle gates outside the
    /// set hold its pass to one star, which their Delete moves not until T,
    /// three; and a value is no gate, nor a formula past the room's last row,
    /// which a gate reads only from outside the set.
    #[test]
    fn naught_s_errors_are_named_and_a_test_s_stars_are_its_own() {
        let Some(mut c) = naught_game() else {
            return;
        };
        for (addr, f) in [("C3", "=1-A3"), ("C4", "=1-A4"), ("J3", "=1-C3*C4")] {
            naught_wrote(&mut c, "III VEL", addr, f);
        }
        c.write("(cell \"III VEL\" \"C4\" \"\")")
            .expect("Delete's row");
        naught_settled(&mut c);
        assert_eq!(
            naught_cell(&c, "III VEL", "L3"),
            "?",
            "the lamp of an error"
        );
        assert_eq!(
            naught_cell(&c, "III VEL", "N9"),
            "J3 holds #VALUE!: it or a cell it reads takes a text for a number, and an emptied cell holds one. Ex nihilo nihil fit.",
            "named before T"
        );
        let frames = naught_act(&mut c, "III VEL", (1, 3), false, "test");
        assert_eq!(frames, 3, "the first input fails, the stop and the proof");
        assert_eq!(
            (naught_cell(&c, "Lab", "B13"), naught_cell(&c, "Lab", "C13")),
            ("2".to_string(), "0".to_string()),
            "the test fails at its first input"
        );
        assert_eq!(
            naught_cell(&c, "III VEL", "N9"),
            "The test stops at input 1 of 4, standing on the board: J3 holds #VALUE!: it or a cell it reads takes a text for a number, and an emptied cell holds one."
        );
        for (addr, f) in [
            ("J3", "=MOD(A3+A4,2)"),
            ("J4", "=A3*A4"),
            ("E6", "=-A3+INT(A4/2)"),
            ("F10", "=MIN(A3:A4)"),
        ] {
            naught_wrote(&mut c, "VII SEMIS", addr, f);
        }
        naught_act(&mut c, "VII SEMIS", (1, 3), false, "test");
        let vii = |col: &str| naught_cell(&c, "Lab", &format!("{col}17"));
        assert_eq!(
            (vii("B"), vii("E"), vii("Q"), vii("R"), vii("H")),
            (
                "1".to_string(),
                "4".to_string(),
                "2".to_string(),
                "E6".to_string(),
                "★☆☆".to_string()
            ),
            "a pass with two gates outside the set, one low in the room: one star"
        );
        assert_eq!(
            naught_cell(&c, "VII SEMIS", "N8"),
            "Gates 4, 2 outside the set given, the first at E6; the budget 3, the least known 2: ★☆☆"
        );
        c.write(
            "(cell \"VII SEMIS\" \"E6\" \"\")
(cell \"VII SEMIS\" \"F10\" \"\")",
        )
        .expect("Delete's rows");
        naught_settled(&mut c);
        let vii = |col: &str| naught_cell(&c, "Lab", &format!("{col}17"));
        assert_eq!(
            (vii("T"), vii("U"), vii("H")),
            ("4".to_string(), "2".to_string(), "★☆☆".to_string()),
            "the stars the last test's"
        );
        assert_eq!(
            naught_cell(&c, "VII SEMIS", "N8"),
            "Gates 2; the budget 3, the least known 2: ★☆☆"
        );
        naught_act(&mut c, "VII SEMIS", (1, 3), false, "test");
        assert_eq!(naught_cell(&c, "Lab", "H17"), "★★★", "T again, three");
        c.write(
            "(cell \"IV AUT\" \"D5\" \"1\")
(cell \"IV AUT\" \"E5\" 1)",
        )
        .expect("two values");
        naught_settled(&mut c);
        naught_wrote(&mut c, "IV AUT", "C11", "=1-A3*A4");
        assert_eq!(
            naught_cell(&c, "Lab", "E14"),
            "0",
            "a value is no gate, nor a formula past the room"
        );
        naught_wrote(&mut c, "IV AUT", "J3", "=C11");
        assert_eq!(
            (
                naught_cell(&c, "Lab", "E14"),
                naught_cell(&c, "Lab", "Q14"),
                naught_cell(&c, "Lab", "R14")
            ),
            ("1".to_string(), "1".to_string(), "J3".to_string()),
            "a gate reading past the room is outside the set"
        );
    }

    /// A sheet's value cells in a window, as its record holds them: each
    /// `cell` row's value, a text or a number.
    fn naught_values(
        c: &Cartridge,
        sheet: &str,
        window: &str,
    ) -> std::collections::HashMap<(u32, u32), nt::Val> {
        let record = match c.view("grid", sheet, Some(window)) {
            Ok(Viewed::Text(t)) => t,
            other => panic!("{sheet}'s record: {other:?}"),
        };
        let mut out = std::collections::HashMap::new();
        for form in read_forms(&record).expect("the record") {
            let Form::List(l) = form else { continue };
            if !matches!(l.items.first(), Some(Form::Sym(h)) if h == "cell") {
                continue;
            }
            let (Some(Form::Str(addr)), Some(v)) = (l.items.get(2), l.items.get(3)) else {
                continue;
            };
            let (mut col, mut row) = (0u32, 0u32);
            for ch in addr.chars() {
                if ch.is_ascii_alphabetic() {
                    col = col * 26 + (ch.to_ascii_uppercase() as u32 - 64);
                } else {
                    row = row * 10 + ch.to_digit(10).expect("an address");
                }
            }
            let val = match v {
                Form::Str(t) => nt::Val::Text(t.clone()),
                Form::Sym(t) if t == "TRUE" => nt::Val::Bool(true),
                Form::Sym(t) if t == "FALSE" => nt::Val::Bool(false),
                Form::Sym(t) => nt::Val::Num(
                    t.parse()
                        .unwrap_or_else(|_| panic!("{sheet}!{addr} holds {t}")),
                ),
                Form::List(_) => panic!("{sheet}!{addr} holds a list"),
            };
            out.insert((row, col), val);
        }
        out
    }

    /// A cell's value as the hand spells values: a formula's as the machine
    /// computed it, and a value cell's as the record holds it.
    fn naught_val(
        c: &Cartridge,
        sheet: &str,
        row: u32,
        col: u32,
        values: &std::collections::HashMap<(u32, u32), nt::Val>,
    ) -> nt::Val {
        let si = c.machine().find_sheet(sheet).expect("the sheet");
        match c.machine().computed((si, row, col)) {
            Some(Computed::Value(Value::Number(n))) => nt::Val::Num(n),
            Some(Computed::Value(Value::Text(t))) => nt::Val::Text(t),
            Some(Computed::Value(Value::Bool(b))) => nt::Val::Bool(b),
            Some(Computed::Value(Value::Error(k))) => nt::Val::Err(match k {
                vla_lang::calc::ErrorKind::Value => "#VALUE!",
                vla_lang::calc::ErrorKind::Div0 => "#DIV/0!",
                vla_lang::calc::ErrorKind::Num => "#NUM!",
                vla_lang::calc::ErrorKind::Ref => "#REF!",
                vla_lang::calc::ErrorKind::Name => "#NAME?",
                vla_lang::calc::ErrorKind::NA => "#N/A",
                _ => "#NULL!",
            }),
            Some(Computed::Value(Value::Empty)) => nt::Val::Empty,
            None => values.get(&(row, col)).cloned().unwrap_or(nt::Val::Empty),
            Some(other) => panic!("{sheet}!{} holds {other:?}", address(row, col)),
        }
    }

    /// A level's board, its words, the Lab, the ROM and the Camera's sheet held
    /// to the hand's, at a frame (decision 44): at a whole frame, one in 64,
    /// every cell of them; at any other, what the hand computed at this frame,
    /// each level an act, a test, a clock or a person's row could move, and of
    /// the Gates sheet each block a person's row changed.
    fn naught_game_holds(c: &Cartridge, hand: &nt::Game, at: &str) {
        let whole = hand.whole();
        for (k, level) in nt::LEVELS.iter().enumerate() {
            if !(whole || hand.touched[k]) {
                continue;
            }
            let last = 2 + level.rows.max(level.switches());
            let values = naught_values(c, level.sheet, &format!("A1:N{}", last.max(11)));
            for row in 3..=last {
                for col in 1..=13 {
                    let (got, want) = (
                        naught_val(c, level.sheet, row, col, &values),
                        hand.cell(k, row, col),
                    );
                    assert!(
                        got == want,
                        "{at}: {}!{} is {got:?}, where the hand holds {want:?}",
                        level.sheet,
                        address(row, col)
                    );
                }
            }
            let (reckoning, verdict) = hand.words(k);
            assert_eq!(
                naught_val(c, level.sheet, 8, 14, &values),
                reckoning,
                "{at}: {}!N8",
                level.sheet
            );
            assert_eq!(
                naught_val(c, level.sheet, 9, 14, &values),
                verdict,
                "{at}: {}!N9",
                level.sheet
            );
            if level.state > 0 {
                assert_eq!(
                    naught_val(c, level.sheet, 11, 14, &values),
                    hand.clock_words(k),
                    "{at}: {}!N11",
                    level.sheet
                );
            }
        }
        let no_values = std::collections::HashMap::new();
        let lab_values = if whole {
            naught_values(c, "Lab", "A1:W72")
        } else {
            std::collections::HashMap::new()
        };
        for a in hand.lab_held() {
            let (col, row) = a.split_at(1);
            let col = col.as_bytes()[0] as u32 - 64;
            let got = naught_val(c, "Lab", row.parse().expect("a row"), col, &lab_values);
            let want = hand.lab.get(&a).cloned().unwrap_or(nt::Val::Empty);
            assert!(
                got == want,
                "{at}: Lab!{a} is {got:?}, where the hand holds {want:?}"
            );
        }
        let camera = naught_values(c, "Camera", "A1:B3");
        assert_eq!(
            naught_val(c, "Camera", 3, 2, &camera),
            hand.lab.get("B3").cloned().unwrap_or(nt::Val::Empty),
            "{at}: the Camera's sheet"
        );
        let row = hand.write_row();
        for (col, want) in row.iter().enumerate() {
            let got = naught_val(c, "Write", 2, col as u32 + 1, &no_values);
            assert!(
                got == *want,
                "{at}: Write!{} is {got:?}, where the hand holds {want:?}",
                address(2, col as u32 + 1)
            );
        }
        // the ROM, its program, its words' numbers, its mark of p and what it says
        if whole || hand.touched[nt::MACHINA] {
            let rom = naught_values(c, "ROM", "A2:E17");
            for row in 2..=17 {
                for col in 1..=5 {
                    let (got, want) = (
                        naught_val(c, "ROM", row, col, &rom),
                        hand.rom_cell(row, col),
                    );
                    assert!(
                        got == want,
                        "{at}: ROM!{} is {got:?}, where the hand holds {want:?}",
                        address(row, col)
                    );
                }
            }
        }
        // the Gates sheet: each room cell's text and its kind, a level's block 20 rows apart from row 3, every one
        // a formula's value, read from the machine and never from the sheet's record, whose texts are long
        for (k, level) in nt::LEVELS.iter().enumerate() {
            if !(whole || hand.fresh[k]) {
                continue;
            }
            let top = 3 + 20 * k as u32;
            for (i, (text, kind)) in hand.texts[k].iter().zip(&hand.kinds[k]).enumerate() {
                let (row, col) = (top + i as u32 / 8, 3 + i as u32 % 8);
                for (col, want) in [
                    (col, nt::Val::Text(text.clone())),
                    (col + 10, nt::Val::Num(f64::from(*kind))),
                ] {
                    let got = naught_val(c, "Gates", row, col, &no_values);
                    assert!(
                        got == want,
                        "{at}: Gates!{} for {}, is {got:?}, where the hand holds {want:?}",
                        address(row, col),
                        level.sheet
                    );
                }
            }
            assert_eq!(
                hand.texts[k].len(),
                8 * level.rows as usize,
                "{at}: {}'s room",
                level.sheet
            );
        }
    }

    /// One act of the session, as the host makes it at rate 0, its Input rows
    /// beside a person's row if it writes one; then its frame and its
    /// settle's, each held to the hand. The frames it took.
    fn naught_game_act(
        c: &mut Cartridge,
        hand: &mut nt::Game,
        act: &nt::Acted,
        row: Option<&nt::Edit>,
        at: &str,
    ) -> u32 {
        let mut rows = vec![
            format!("(cell \"Input\" \"B11\" {})", act.col),
            format!("(cell \"Input\" \"B12\" {})", act.row),
            format!("(cell \"Input\" \"B13\" {})", u8::from(act.press)),
            format!("(cell \"Input\" \"B19\" {})", quoted(&act.sheet)),
            format!("(cell \"Input\" \"B20\" {})", quoted(&act.command)),
        ];
        if let Some(r) = row {
            rows.push(r.text.clone());
            hand.write(&r.sheet, r.cells, r.what.clone())
                .unwrap_or_else(|e| panic!("{at}: {e}"));
        }
        c.write(&rows.join("\n"))
            .unwrap_or_else(|e| panic!("{at}: the act's rows: {e:?}"));
        let mut frames = 0;
        loop {
            while !c.step(0).done {}
            hand.frame(if frames == 0 { Some(act) } else { None });
            frames += 1;
            naught_game_holds(c, hand, &format!("{at}, frame {frames}"));
            if c.settle() != Settle::Settling {
                assert_eq!(
                    c.settle(),
                    Settle::Settled,
                    "{at}: the act settles inside its K"
                );
                return frames;
            }
            for row in derived_rows(c) {
                c.write(&row)
                    .unwrap_or_else(|e| panic!("{at}: {row}: {e:?}"));
            }
        }
    }

    /// Naught's levels played through, every frame of the engine's held to
    /// the hand's: the boards, a person's gates, the lamps, the due, the
    /// words, the Lab and the Camera's sheet (decision 26).
    #[test]
    fn naught_s_game_is_its_hand_at_every_frame() {
        let Some((text, _)) = naught() else {
            return;
        };
        let mut c = naught_loaded(&text);
        let mut hand = nt::Game::new();
        let load = nt::Acted::default();
        let mut frames = 0;
        loop {
            while !c.step(0).done {}
            hand.frame(if frames == 0 { Some(&load) } else { None });
            frames += 1;
            naught_game_holds(&c, &hand, &format!("the load, frame {frames}"));
            if c.settle() != Settle::Settling {
                break;
            }
        }
        let session = nt::session();
        let mut total = 0;
        for (i, (act, row)) in session.iter().enumerate() {
            total += naught_game_act(
                &mut c,
                &mut hand,
                act,
                row.as_ref(),
                &format!("act {i} {act:?} {:?}", row.as_ref().map(|r| &r.text)),
            );
        }
        assert_eq!(
            hand.lab["B11"],
            nt::Val::Num(2.0),
            "the switch written over fails I's test"
        );
        assert!(
            total > 2048,
            "the session's {total} frames, XV's test among them"
        );
        for (r, want) in [
            (12, 0.0),
            (13, 1.0),
            (14, 1.0),
            (15, 1.0),
            (16, 1.0),
            (17, 1.0),
            (18, 1.0),
            (19, 1.0),
            (20, 1.0),
            (21, 1.0),
            (22, 1.0),
            (23, 1.0),
            (24, 1.0),
            (25, 1.0),
        ] {
            assert_eq!(hand.lab[&format!("B{r}")], nt::Val::Num(want), "Lab!B{r}");
        }
        assert_eq!(
            (hand.lab["H14"].clone(), hand.lab["R14"].clone()),
            (nt::Val::Text("★☆☆".into()), nt::Val::Text("C3".into())),
            "IV's gate outside the set holds its pass to one star"
        );
        assert_eq!(
            hand.lab["H16"],
            nt::Val::Text("★★☆".into()),
            "VI within its budget, two stars"
        );
        assert_eq!(
            (hand.lab["H17"].clone(), hand.lab["T17"].clone()),
            (nt::Val::Text("★★★".into()), nt::Val::Num(2.0)),
            "VII's idle gates deleted and tested again"
        );
        assert_eq!(
            hand.lab["H19"],
            nt::Val::Text("★★★".into()),
            "IX at its least known"
        );
    }

    /// The clock: no flip-flop moves but at a tick, and a tick is an act of
    /// three frames, each flip-flop taking J as J stood at the frame before; G
    /// clears the flip-flops and runs until they stand still, X's wire at its
    /// second tick, or, X's toggle and XIII's counter, until every state is
    /// spent; and a person's acts are never held by a clock left running.
    #[test]
    fn naught_s_clock_ticks_at_an_act_and_a_run_stands_or_never_rests() {
        let Some(mut c) = naught_game() else {
            return;
        };
        let keys = "C ticks the clock once. G clears the flip-flops and runs the clock until they stand still.";
        let cell = |c: &Cartridge, at: &str| naught_cell(c, "X MORA", at);
        naught_wrote(&mut c, "X MORA", "J3", "=A3");
        assert_eq!(cell(&c, "N11"), keys, "its clock's words before a run");
        naught_act(&mut c, "X MORA", (1, 3), false, "one");
        assert_eq!(
            (cell(&c, "A3"), cell(&c, "A4"), cell(&c, "J3")),
            ("1".to_string(), "0".to_string(), "1".to_string()),
            "d is set, its next state beside it, and q holds without a tick"
        );
        assert_eq!(
            naught_act(&mut c, "X MORA", (1, 3), false, "tick"),
            3,
            "a tick: its act, the step its command is released at, and the proof"
        );
        assert_eq!(cell(&c, "A4"), "1", "at a tick q takes J3");
        naught_act(&mut c, "X MORA", (1, 3), false, "zero");
        assert_eq!(cell(&c, "A4"), "1", "and holds as d moves");
        naught_act(&mut c, "X MORA", (1, 3), false, "tick");
        assert_eq!(cell(&c, "A4"), "0", "and follows it a tick late");
        naught_act(&mut c, "X MORA", (1, 4), false, "toggle");
        assert_eq!(cell(&c, "A4"), "1", "a flip-flop is a switch to the hand");
        naught_act(&mut c, "IX QUATTUOR", (1, 3), false, "tick");
        assert_eq!(cell(&c, "A4"), "1", "another level's tick moves none here");
        // G from nothing: d at 1, q takes it at tick 1 and tick 2 moves nothing
        naught_act(&mut c, "X MORA", (1, 3), false, "one");
        assert_eq!(
            naught_act(&mut c, "X MORA", (1, 3), false, "run"),
            5,
            "G, two ticks, the fall and the proof"
        );
        assert_eq!(
            (naught_cell(&c, "Lab", "E4"), naught_cell(&c, "Lab", "E9")),
            ("2".to_string(), "1".to_string()),
            "two ticks, and at rest"
        );
        assert_eq!(cell(&c, "N11"), "Stat, it stands: its last move at tick 1.");
        // a toggle has no rest, and one flip-flop two states
        naught_wrote(&mut c, "X MORA", "J3", "=1-A4");
        naught_act(&mut c, "X MORA", (1, 3), false, "run");
        assert_eq!(naught_cell(&c, "Lab", "E9"), "2", "every state spent");
        assert_eq!(
            cell(&c, "N11"),
            "In aeternum: 2 ticks, no rest. 1 flip-flop holds 2 states, so one came twice: it never halts. A short tape answers Turing."
        );
        // R forgets how a run ended, and another level's run speaks for itself alone
        naught_act(&mut c, "X MORA", (1, 3), false, "reset");
        assert_eq!(cell(&c, "N11"), keys, "R forgets it");
        // a counter
        for (at, f) in nt::NUMERA_GATES {
            naught_wrote(&mut c, "XIII NUMERA", at, f);
        }
        naught_act(&mut c, "XIII NUMERA", (1, 4), false, "one");
        assert_eq!(
            naught_act(&mut c, "XIII NUMERA", (1, 4), false, "run"),
            19,
            "G, sixteen ticks, the fall and the proof"
        );
        assert_eq!(
            naught_cell(&c, "XIII NUMERA", "N11"),
            "In aeternum: 16 ticks, no rest. 4 flip-flops hold 16 states, so one came twice: it never halts. A short tape answers Turing."
        );
        assert_eq!(cell(&c, "N11"), keys, "X says nothing of XIII's run");
        // G on a level with no clock runs nothing
        assert_eq!(
            naught_act(&mut c, "XIV RATIO", (1, 3), false, "run"),
            3,
            "an act, its release and the proof"
        );
        assert_eq!(naught_cell(&c, "Lab", "E3"), "0", "XIV has no clock");
    }

    /// 1 and 0 typed on a cell of a level's room that holds no gate write
    /// themselves (decision 47, the owner's hand test): a value and no gate, which
    /// a gate may read; a value written over; and nothing on a gate, on a lamp, on
    /// a name, past the room or off a level, and a switch set as it was.
    #[test]
    fn naught_s_digits_write_themselves_on_the_room() {
        let Some(mut c) = naught_game() else {
            return;
        };
        // a cell by the record's value or the machine's, as the board draws it
        let typed = |c: &Cartridge, sheet: &str, at: &str| {
            let (row, col) = nt::place(at);
            let values = naught_values(c, sheet, at);
            match naught_val(c, sheet, row, col, &values) {
                nt::Val::Num(n) => format!("{n}"),
                nt::Val::Text(t) => t,
                nt::Val::Empty => String::new(),
                other => format!("{other:?}"),
            }
        };
        let cell = |c: &Cartridge, at: &str| typed(c, "IV AUT", at);
        assert_eq!(
            naught_act(&mut c, "IV AUT", (4, 5), false, "one"),
            3,
            "its act, the write and the proof"
        );
        assert_eq!(cell(&c, "D5"), "1", "1 on an empty cell of the room");
        assert_eq!(naught_cell(&c, "Lab", "E14"), "0", "a value is no gate");
        naught_act(&mut c, "IV AUT", (4, 5), false, "zero");
        assert_eq!(cell(&c, "D5"), "0", "and 0 over it");
        naught_act(&mut c, "IV AUT", (4, 5), false, "one");
        naught_wrote(&mut c, "IV AUT", "J3", "=A3*D5");
        assert_eq!(naught_cell(&c, "Lab", "Q14"), "0", "a gate reads a value");
        naught_act(&mut c, "IV AUT", (1, 3), false, "one");
        assert_eq!(
            (cell(&c, "A3"), cell(&c, "J3")),
            ("1".to_string(), "1".to_string()),
            "1 on a switch sets it, and the gate reads both"
        );
        naught_act(&mut c, "IV AUT", (10, 3), false, "zero");
        assert_eq!(cell(&c, "J3"), "1", "no digit replaces a gate");
        assert_eq!(naught_cell(&c, "Lab", "E14"), "1", "the gate stands");
        for (at, name) in [
            ((12, 3), "L3"),
            ((2, 3), "B3"),
            ((3, 11), "C11"),
            ((14, 3), "N3"),
        ] {
            let was = cell(&c, name);
            assert_eq!(naught_act(&mut c, "IV AUT", at, false, "one"), 3);
            assert_eq!(cell(&c, name), was, "{name} takes no digit");
        }
        naught_act(&mut c, "Bench", (3, 3), false, "one");
        assert_eq!(
            naught_cell(&c, "Lab", "H1"),
            "0",
            "and off the levels no digit lands"
        );
        // a room to its own last row: IX's eleventh, and XV's twenty-first
        naught_act(&mut c, "IX QUATTUOR", (3, 11), false, "one");
        assert_eq!(typed(&c, "IX QUATTUOR", "C11"), "1", "IX's last row");
        naught_act(&mut c, "XV MACHINA", (10, 21), false, "one");
        assert_eq!(typed(&c, "XV MACHINA", "J21"), "1", "XV's last cell");
    }

    /// One row, a fill, writes XII's four gates (its second line's advice), each
    /// a gate of the set by its own text, the room's count four and the test a
    /// pass at three stars.
    #[test]
    fn naught_s_register_is_one_row_over_a_range() {
        let Some(mut c) = naught_game() else {
            return;
        };
        c.write("(formula \"XII MEMORIA\" \"J3:J6\" \"=IF($A$3,A4,A8)\")")
            .expect("a fill");
        naught_settled(&mut c);
        assert_eq!(
            naught_cell(&c, "Gates", "J223"),
            "=IF(A3,A4,A8)",
            "J3's text"
        );
        assert_eq!(
            naught_cell(&c, "Gates", "J226"),
            "=IF(A3,A7,A11)",
            "J6's text"
        );
        assert_eq!(naught_cell(&c, "Gates", "T226"), "7", "J6 an ELIGE");
        naught_act(&mut c, "XII MEMORIA", (1, 3), false, "test");
        assert_eq!(
            naught_cell(&c, "Lab", "H22"),
            "★★★",
            "four gates, the least known"
        );
    }

    /// A number of XV's flip-flops, its four bits from a row.
    fn naught_nibble(c: &Cartridge, from: u32) -> u32 {
        (0..4)
            .map(|i| {
                naught_cell(c, "XV MACHINA", &format!("A{}", from + i))
                    .parse::<u32>()
                    .expect("a bit")
                    << i
            })
            .sum()
    }

    /// The machine: half its gates fail T at an input the board stands on, its
    /// word as it stood until the clock moves or R; whole, it passes, and G runs
    /// the ROM's 3 x 5 to 15 in A at its HLT, seventeen ticks on; a person's line
    /// moves the answer, a word none of the five is HLT, and every state a loop
    /// spends is said at 4,096 ticks, inside the settle's K.
    #[test]
    fn naught_s_machine_runs_its_rom() {
        let Some(mut c) = naught_game() else {
            return;
        };
        assert_eq!(naught_cell(&c, "ROM", "C2"), "24", "LDI 3, op 0 and n 3");
        assert_eq!(naught_cell(&c, "ROM", "D2"), "◄", "p at line 0");
        let word = |c: &Cartridge| -> String {
            (3..=9)
                .map(|r| naught_cell(c, "XV MACHINA", &format!("A{r}")))
                .collect()
        };
        assert_eq!(word(&c), "0001100", "the word of line 0, op then n");
        let half = nt::MACHINA_GATES.len() / 2;
        for (at, f) in &nt::MACHINA_GATES[..half] {
            naught_wrote(&mut c, "XV MACHINA", at, f);
        }
        naught_act(&mut c, "XV MACHINA", (1, 3), false, "test");
        assert_eq!(naught_cell(&c, "Lab", "B25"), "2", "half a machine fails");
        let stopped: u32 = naught_cell(&c, "Lab", "C25").parse().expect("an input");
        let bits: String = (0..7)
            .map(|i| char::from(b'0' + ((stopped >> i) & 1) as u8))
            .collect();
        assert_eq!(word(&c), bits, "its word stands on the input that failed");
        naught_act(&mut c, "XV MACHINA", (1, 3), false, "reset");
        assert_eq!(word(&c), "0001100", "R gives it back to the ROM");
        for (at, f) in &nt::MACHINA_GATES[half..] {
            naught_wrote(&mut c, "XV MACHINA", at, f);
        }
        naught_act(&mut c, "XV MACHINA", (1, 3), false, "test");
        assert_eq!(naught_cell(&c, "Lab", "B25"), "1", "the whole machine");
        assert_eq!(
            naught_act(&mut c, "XV MACHINA", (1, 3), false, "run"),
            21,
            "G, eighteen ticks, the fall and the proof"
        );
        assert_eq!(
            (
                naught_nibble(&c, 10),
                naught_nibble(&c, 14),
                naught_nibble(&c, 18)
            ),
            (15, 7, 0),
            "3 x 5 in A, p at its HLT, and B counted down"
        );
        assert_eq!(
            naught_cell(&c, "XV MACHINA", "N11"),
            "Stat, it stands: its last move at tick 17."
        );
        assert_eq!(naught_cell(&c, "ROM", "D9"), "◄", "p at line 7");
        assert_eq!(naught_cell(&c, "Lab", "H25"), "★★★", "and its stars stand");
        // a line of a person's: 3 x 7 is 21, five in four bits; a word none of the five is HLT, and says so
        c.write("(cell \"ROM\" \"B4\" \"add 7\")\n(cell \"ROM\" \"B9\" \"FOO\")")
            .expect("two lines");
        naught_settled(&mut c);
        assert_eq!(naught_cell(&c, "ROM", "C4"), "57", "ADD 7 is 1 + 8 x 7");
        assert_eq!(naught_cell(&c, "ROM", "E9"), "no such word: HLT");
        assert_eq!(naught_cell(&c, "ROM", "C9"), "4", "HLT's word");
        naught_act(&mut c, "XV MACHINA", (1, 3), false, "run");
        assert_eq!(naught_nibble(&c, 10), 5, "21 in four bits");
        // a loop spends every state, inside K
        c.write("(cell \"ROM\" \"B2\" \"LDI 1\")\n(cell \"ROM\" \"B3\" \"JNZ 0\")")
            .expect("two lines");
        naught_settled(&mut c);
        assert_eq!(
            naught_act(&mut c, "XV MACHINA", (1, 3), false, "run"),
            4099,
            "G, 4,096 ticks, the fall and the proof"
        );
        assert_eq!(
            naught_cell(&c, "XV MACHINA", "N11"),
            "In aeternum: 4096 ticks, no rest. 12 flip-flops hold 4096 states, so one came twice: it never halts. A short tape answers Turing."
        );
    }

    /// A switch written over no longer gains its level the test's input (the
    /// short slice's Found, decision 42): `=Lab!$B$6` hands a room the whole
    /// input as a number, and a value stands still; each fails T at the first
    /// input its bit differs from, and the verdict says which it is. A flip-flop
    /// is held the same.
    #[test]
    fn naught_s_switches_are_held_to_their_inputs_under_test() {
        let Some(mut c) = naught_game() else {
            return;
        };
        let said = "a switch written over does not follow the test. Load restores it, and empties every level.";
        // I NON: y = 1 - a, by a formula that reads the input's number and passes without the switch
        naught_wrote(&mut c, "I NON", "A3", "=Lab!$B$6");
        naught_wrote(&mut c, "I NON", "J3", "=1-A3*A3");
        assert_eq!(naught_act(&mut c, "I NON", (1, 3), false, "test"), 4);
        assert_eq!(
            naught_cell(&c, "Lab", "B11"),
            "1",
            "its one bit is the number, which the hold allows: no gate is saved"
        );
        // II ET: a switch read as the whole number passes no more than its bit
        naught_wrote(&mut c, "II ET", "A3", "=Lab!$B$6");
        naught_wrote(&mut c, "II ET", "C3", "=1-A3*A4");
        naught_wrote(&mut c, "II ET", "J3", "=1-C3");
        assert_eq!(
            naught_act(&mut c, "II ET", (1, 3), false, "test"),
            5,
            "inputs 0 and 1 stand, and input 2's bit 0 is 0 where the number is 2"
        );
        assert_eq!(
            (
                naught_cell(&c, "Lab", "B12"),
                naught_cell(&c, "Lab", "C12"),
                naught_cell(&c, "Lab", "L12")
            ),
            ("2".to_string(), "2".to_string(), "0".to_string()),
            "it stops where the switch leaves its bit"
        );
        assert_eq!(
            naught_cell(&c, "II ET", "N9"),
            format!("The test stops at input 3 of 4, standing on the board: {said}")
        );
        // X MORA: a flip-flop written over stands still
        naught_wrote(&mut c, "X MORA", "J3", "=A3");
        c.write("(cell \"X MORA\" \"A4\" 1)").expect("a value");
        naught_settled(&mut c);
        naught_act(&mut c, "X MORA", (1, 3), false, "test");
        assert_eq!(naught_cell(&c, "Lab", "L20"), "0", "the flip-flop");
        assert_eq!(
            naught_cell(&c, "X MORA", "N9"),
            format!("The test stops at input 1 of 4, standing on the board: {said}")
        );
    }

    /// An error said by its kind (`CART.9`'s fifth slice, `KERNEL.68`'s
    /// `ERROR.TYPE`): each of the language's eight errors a gate can hold,
    /// written into a fresh III's room, gives the Lab's X its number and the
    /// verdict its spelling and its cause, as the hand's table says them; the
    /// page's hand spells the same table, and an emptied cell is no error.
    #[test]
    fn naught_says_each_error_by_its_kind() {
        let Some(mut c) = naught_game() else {
            return;
        };
        let gates = [
            ("=#NULL!", 1),
            ("=A3/0", 2),
            ("=A3+\"one\"", 3),
            ("=#REF!", 4),
            ("=#NAME?", 5),
            ("=1E+308*10", 6),
            ("=NA()", 7),
            ("=FILTER(A3:A4,A3:A4>5)", 14),
        ];
        for (formula, kind) in gates {
            naught_wrote(&mut c, "III VEL", "E5", formula);
            let (_, spelled, cause) = nt::ERRORS
                .iter()
                .find(|e| e.0 == kind)
                .copied()
                .expect("a kind of the table");
            assert_eq!(
                (naught_cell(&c, "Lab", "S13"), naught_cell(&c, "Lab", "X13")),
                ("E5".to_string(), kind.to_string()),
                "{formula}: the room's first error and its kind"
            );
            assert_eq!(
                naught_cell(&c, "III VEL", "N9"),
                format!("E5 holds {spelled}: it or a cell it reads {cause} Ex nihilo nihil fit."),
                "{formula}: the verdict says the error by its kind"
            );
        }
        c.write("(cell \"III VEL\" \"E5\" \"\")").expect("Delete");
        naught_settled(&mut c);
        assert_eq!(
            (naught_cell(&c, "Lab", "S13"), naught_cell(&c, "Lab", "X13")),
            (String::new(), "0".to_string()),
            "an emptied cell holds the empty text, no error"
        );
        let Some(hand) = crate::repository::read("naught/naught.hand.js") else {
            return;
        };
        for (kind, spelled, cause) in nt::ERRORS {
            let row = format!("[{kind}, '{spelled}', '{cause}']");
            assert!(
                hand.contains(&row),
                "the page's hand spells the error the hand's table does: {row}"
            );
        }
    }

    // ---- CART.3: Brickwork, the falling-block game ----

    /// Brickwork (CART.3): the falling-block game on a spreadsheet's grid,
    /// read from the repository at run time.
    fn brickwork() -> Option<String> {
        crate::repository::read("brickwork/brickwork.vla")
    }

    use crate::brickwork as bw;
    use bw::Bot as BrickworkBot;

    /// One frame's Input rows as the host writes them at a rate to a
    /// cartridge of version 6: the buttons player 1 holds, the pointer, the
    /// keys, the sheet shown and the command run.
    fn brickwork_inputs(k: &bw::Keys) -> String {
        let mut held = Vec::new();
        for (on, button) in [
            (k.up, 0),
            (k.down, 1),
            (k.left, 2),
            (k.right, 3),
            (k.a, 4),
            (k.b, 5),
            (k.start, 8),
            (k.select, 9),
        ] {
            if on {
                held.push((button, 0));
            }
        }
        let mut rows = input_rows(&held, (0, 0), [0, 0, 0], 0, ("", ""));
        rows.push_str("(cell \"Input\" \"B19\" \"Wall\")\n");
        rows.push_str(&format!("(cell \"Input\" \"B20\" {})\n", quoted(k.command)));
        rows
    }

    /// One frame of Brickwork's State held to the game by hand: every cell the
    /// game by hand computes, the place, the phase, the pace, the deal and the
    /// settings in use.
    fn brickwork_state_holds(c: &Cartridge, g: &bw::Game, frame: u32) {
        let st = record_cells(c, "values", "State", "B1:B106");
        let num = |a: &str| {
            st.get(a)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        let held = [
            ("B5, paused", num("B5"), f64::from(u8::from(g.paused))),
            ("B12, left held", num("B12"), f64::from(g.held_left)),
            ("B13, right held", num("B13"), f64::from(g.held_right)),
            ("B18, starts", num("B18"), f64::from(u8::from(g.starts))),
            ("B25, topout", num("B25"), f64::from(u8::from(g.topout))),
            ("B27, dealt", num("B27"), f64::from(g.dealt)),
            ("B29, the bag's number", num("B29"), f64::from(g.bag_number)),
            ("B30, the generator", num("B30"), g.generator as f64),
            ("B31, the kind", num("B31"), g.kind as f64),
            ("B35, turned", num("B35"), f64::from(u8::from(g.turned))),
            ("B40, moved", num("B40"), f64::from(u8::from(g.moved))),
            ("B45, fell", num("B45"), f64::from(u8::from(g.fell))),
            (
                "B46, placed, the course",
                num("B46"),
                f64::from(g.placed.course),
            ),
            (
                "B47, placed, the column",
                num("B47"),
                f64::from(g.placed.column),
            ),
            ("B48, placed, the turn", num("B48"), g.placed.turn as f64),
            ("B50, resting", num("B50"), f64::from(u8::from(g.resting))),
            ("B51, since the fall", num("B51"), f64::from(g.since_fall)),
            ("B52, resting for", num("B52"), f64::from(g.resting_for)),
            ("B53, the landing", num("B53"), f64::from(g.landing)),
            ("B54, lay", num("B54"), f64::from(u8::from(g.lay))),
            (
                "B56, the brick's course",
                num("B56"),
                f64::from(g.brick.course),
            ),
            ("B57, its column", num("B57"), f64::from(g.brick.column)),
            ("B58, its turn", num("B58"), g.brick.turn as f64),
            ("B60, the phase", num("B60"), f64::from(g.phase.code())),
            ("B61, since the phase", num("B61"), f64::from(g.since)),
            ("B42, the period", num("B42"), f64::from(g.period)),
            ("B62, full courses", num("B62"), f64::from(g.full_count)),
            ("B63, the level", num("B63"), f64::from(g.level)),
            ("B65, the pace", num("B65"), g.pace),
            ("B66, clearing", num("B66"), f64::from(u8::from(g.clearing))),
            ("B67, courses laid", num("B67"), f64::from(g.laid_courses)),
            ("B70, since the lay", num("B70"), f64::from(g.since_lay)),
            (
                "B77, the bag's size",
                num("B77"),
                f64::from(g.counts.iter().sum::<u32>()),
            ),
            (
                "B78, the counts changed",
                num("B78"),
                f64::from(u8::from(g.recount)),
            ),
            (
                "B79, dealt afresh",
                num("B79"),
                f64::from(u8::from(g.redeal)),
            ),
            ("B81, the deal's start", num("B81"), f64::from(g.deal_start)),
            ("B82, the beat's length", num("B82"), f64::from(g.beat_now)),
            (
                "B83, the pace a game begins at",
                num("B83"),
                g.settings.start_pace,
            ),
            ("B84, the quickening", num("B84"), g.settings.quickening),
            (
                "B85, the fewest frames",
                num("B85"),
                f64::from(g.settings.fastest),
            ),
            (
                "B86, the lay's delay",
                num("B86"),
                f64::from(g.settings.lay_delay),
            ),
            (
                "B87, the repeat's delay",
                num("B87"),
                f64::from(g.settings.repeat_delay),
            ),
            (
                "B88, the repeat's period",
                num("B88"),
                f64::from(g.settings.repeat_period),
            ),
            (
                "B89, the soft fall",
                num("B89"),
                f64::from(g.settings.soft_fall),
            ),
            ("B90, the beat", num("B90"), f64::from(g.settings.beat)),
            ("B91, the hold", num("B91"), f64::from(g.settings.hold)),
            ("B96, cut", num("B96"), f64::from(u8::from(g.cut))),
            (
                "B97, a cut refused",
                num("B97"),
                f64::from(u8::from(g.cut_refused)),
            ),
            ("B99, the serial", num("B99"), f64::from(g.serial)),
            ("B100, the Clipboard", num("B100"), g.clip_kind as f64),
            (
                "B101, a cut this brick",
                num("B101"),
                f64::from(u8::from(g.cut_used)),
            ),
            (
                "B102, since a cut refused",
                num("B102"),
                f64::from(g.refused_since),
            ),
            ("B103, slid", num("B103"), f64::from(u8::from(g.slid))),
            ("B106, dropped", num("B106"), f64::from(u8::from(g.dropped))),
        ];
        for (what, got, want) in held {
            assert!(
                got == want,
                "frame {frame}: State!{what} is {got}, the game by hand's {want}"
            );
        }
    }

    /// One frame of Brickwork held to the game by hand: the wall's words, the
    /// panel (each course's count, the next three, the words and the score),
    /// the Laid wall's serials, the State's cells and the four voices.
    fn brickwork_holds(c: &Cartridge, g: &bw::Game, frame: u32) {
        let (w, h) = (bw::WIDTH as u32, bw::HEIGHT as u32);
        let (wall, lit) = brickwork_wall(c);
        let laid = record_cells(c, "values", "Laid", "B2:O25");
        let shown = |addr: &str| wall.get(addr).cloned().unwrap_or_default();
        for course in 1..=h {
            for column in 1..=w {
                let addr = address(course + 1, column + 1);
                let want = g.word(course as i32, column as i32);
                assert!(
                    shown(&addr) == want,
                    "frame {frame}: Wall!{addr} shows {:?}, the game by hand's {want:?} ({:?}, kind {}, at {:?}, landing {})",
                    shown(&addr),
                    g.phase,
                    g.kind,
                    g.brick,
                    g.landing
                );
                let serial = laid.get(&addr).cloned().unwrap_or_default();
                let held = g.wall[(course - 1) as usize][(column - 1) as usize].to_string();
                assert!(
                    serial == held,
                    "frame {frame}: Laid!{addr} holds {serial}, the game by hand's {held}"
                );
            }
            let n = g.count(course as usize);
            let want = if n == 0 {
                String::new()
            } else {
                format!("{n} / {w}")
            };
            let addr = address(course + 1, w + 3);
            assert_eq!(
                shown(&addr),
                want,
                "frame {frame}: the count at Wall!{addr}"
            );
        }
        for (i, kind) in g.next().iter().enumerate() {
            let cells = bw::cells(*kind, 0);
            for r in 0..3u32 {
                for col in 0..3u32 {
                    let addr = address(2 + 4 * i as u32 + r, w + 5 + col);
                    let want = if cells.contains(&(r as i32, col as i32)) {
                        "queued"
                    } else {
                        ""
                    };
                    assert_eq!(
                        shown(&addr),
                        want,
                        "frame {frame}: the next brick {} at Wall!{addr}",
                        i + 1
                    );
                }
            }
        }
        assert_eq!(
            shown(&address(2, w + 9)),
            g.words(),
            "frame {frame}: the words"
        );
        assert_eq!(
            shown(&address(3, w + 9)),
            g.hint(),
            "frame {frame}: the words below them"
        );
        assert_eq!(
            shown(&address(4, w + 10)),
            g.level.to_string(),
            "frame {frame}: the level"
        );
        let serials = record_cells(c, "values", "Serials", "B2:O25");
        let serial = |r: i32, col: i32| {
            if r < 1 || r > h as i32 || col < 1 || col > w as i32 {
                0
            } else {
                g.serial(r, col)
            }
        };
        for course in 1..=h as i32 {
            for column in 1..=w as i32 {
                let addr = address(course as u32 + 1, column as u32 + 1);
                let held = serials.get(&addr).cloned().unwrap_or_default();
                assert_eq!(
                    held,
                    serial(course, column).to_string(),
                    "frame {frame}: Serials!{addr}"
                );
                let sides = [(-1, 0), (0, 1), (1, 0), (0, -1)];
                let mut want: Vec<u32> = Vec::new();
                for (i, (dr, dc)) in sides.iter().enumerate() {
                    let me = serial(course, column);
                    if me > 0 && me != serial(course + dr, column + dc) {
                        want.push(i as u32 + 1);
                    }
                }
                let got = lit.get(&addr).cloned().unwrap_or_default();
                assert_eq!(got, want, "frame {frame}: the rules lit at Wall!{addr}");
            }
            let addr = address(course as u32 + 1, w + 3);
            assert!(
                !lit.contains_key(&addr),
                "frame {frame}: no rule lights the count at Wall!{addr}"
            );
        }
        brickwork_state_holds(c, g, frame);
        // the Clipboard's box, its brick queued, and no rule lighting it (its marquee withdrawn at the second slice's
        // hand test)
        let clip_cells = if g.clip_kind > 0 {
            bw::cells(g.clip_kind, 0)
        } else {
            Vec::new()
        };
        for r in 0..3u32 {
            for col in 0..3u32 {
                let addr = address(15 + r, w + 5 + col);
                let want = if clip_cells.contains(&(r as i32, col as i32)) {
                    "queued"
                } else {
                    ""
                };
                assert_eq!(
                    shown(&addr),
                    want,
                    "frame {frame}: the Clipboard at Wall!{addr}"
                );
                assert!(
                    !lit.contains_key(&addr),
                    "frame {frame}: no rule lights the Clipboard at Wall!{addr}"
                );
            }
        }
        let bag = record_cells(c, "values", "Bag", "I1:I9");
        for (i, &n) in g.counts.iter().enumerate() {
            let addr = format!("I{}", i + 1);
            assert_eq!(
                bag.get(&addr).cloned().unwrap_or_default(),
                n.to_string(),
                "frame {frame}: Bag!{addr}, the {} in use",
                bw::BRICKS[i].0
            );
        }
        let au = record_cells(c, "values", "Audio", "B2:D5");
        for (k, v) in g.voices().iter().enumerate() {
            let r = k + 2;
            let wave = au.get(&format!("B{r}")).cloned().unwrap_or_default();
            let number = |col: &str| {
                au.get(&format!("{col}{r}"))
                    .and_then(|x| x.parse::<f64>().ok())
                    .unwrap_or(f64::NAN)
            };
            let (note, volume) = (number("C"), number("D"));
            assert!(
                wave == v.wave && note == v.note && volume == v.volume,
                "frame {frame}: voice {} is {wave} {note} {volume}, the game by hand's {} {} {}",
                k + 1,
                v.wave,
                v.note,
                v.volume
            );
        }
    }

    /// The Wall's window read once from the values record: each cell's
    /// value by address, as `record_cells` reads it, and the rules each cell
    /// lights, in priority order, as its `lit` row names them.
    #[allow(clippy::type_complexity)]
    fn brickwork_wall(
        c: &Cartridge,
    ) -> (
        std::collections::HashMap<String, String>,
        std::collections::HashMap<String, Vec<u32>>,
    ) {
        let Ok(Viewed::Text(record)) = c.view("values", "Wall", Some("A1:X25")) else {
            panic!("the Wall's record");
        };
        let (mut cells, mut lit) = (
            std::collections::HashMap::new(),
            std::collections::HashMap::new(),
        );
        for line in record.lines() {
            if let Some((addr, rest)) = line
                .strip_prefix("(lit \"Wall\" \"")
                .and_then(|r| r.split_once("\" "))
            {
                let rules = rest
                    .trim_end_matches(')')
                    .split_whitespace()
                    .filter_map(|n| n.parse().ok())
                    .collect();
                lit.insert(addr.to_string(), rules);
                continue;
            }
            for head in ["(value \"Wall\" \"", "(cell \"Wall\" \""] {
                if let Some((addr, v)) = line
                    .strip_prefix(head)
                    .and_then(|rest| rest.split_once("\" "))
                {
                    let v = v.trim_end_matches(')').trim_matches('"');
                    cells.insert(addr.to_string(), v.to_string());
                }
            }
        }
        (cells, lit)
    }

    /// The seed a replay's header names, `(seed N)`.
    fn replay_seed(name: &str, replay: &str) -> u64 {
        let forms = read_forms(replay).unwrap_or_else(|e| panic!("{name}'s replay reads: {e:?}"));
        let header = match forms.first() {
            Some(Form::List(l)) => l.items.clone(),
            _ => panic!("{name}: the replay's header"),
        };
        header
            .iter()
            .find_map(|d| match d {
                Form::List(l) => match l.items.as_slice() {
                    [Form::Sym(k), Form::Sym(n)] if k == "seed" => n.parse().ok(),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or_else(|| panic!("{name}: the header's seed"))
    }

    /// Brickwork's committed replay held to the game by hand (CART.3's third
    /// slice (c), decision 27's design (b)), as the page's hand,
    /// `cartridges/brickwork/brickwork.hand.js`, holds it: the Input sheet's
    /// cells as the replay's rows leave them, player 1's buttons B1 to B10 and
    /// the command B20, and a number typed into the Pace's column B the game's
    /// at once; at every frame the State's cells and the Tally; and the whole,
    /// the wall's words and joints, its counts, the panel, the Clipboard, the
    /// serials, the laid wall, the bag in use and the voices
    /// (`brickwork_holds`), at every frame that moves the wall, a lay, a clear,
    /// a start or a top-out, at the first and at every 64th.
    struct BrickworkHand {
        game: bw::Game,
        input: std::collections::HashMap<String, String>,
        wholes: u32,
    }

    impl BrickworkHand {
        fn new(seed: u64) -> BrickworkHand {
            BrickworkHand {
                game: bw::Game::load(bw::Settings::default(), seed),
                input: std::collections::HashMap::new(),
                wholes: 0,
            }
        }

        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            for r in rows {
                let items = match r {
                    Form::List(l) => l.items.as_slice(),
                    _ => panic!("frame {frame}: a row: {}", write_datum(r)),
                };
                match items {
                    [Form::Sym(h), Form::Str(sheet), Form::Str(addr), Form::Sym(v) | Form::Str(v)]
                        if h == "cell" && sheet == "Input" =>
                    {
                        self.input.insert(addr.clone(), v.clone());
                    }
                    [Form::Sym(h), Form::Str(sheet), Form::Str(addr), v]
                        if h == "cell" && sheet == "Pace" =>
                    {
                        let row = addr
                            .strip_prefix('B')
                            .and_then(|n| n.parse().ok())
                            .unwrap_or_else(|| {
                                panic!("frame {frame}: Pace!{addr}, no row of a setting")
                            });
                        let typed = match v {
                            Form::Sym(n) => n.parse().ok(),
                            _ => None,
                        };
                        self.game.settings.type_into(row, typed);
                    }
                    _ => panic!(
                        "frame {frame}: a row the hand does not read: {}",
                        write_datum(r)
                    ),
                }
            }
            let on = |a: &str| self.input.get(a).is_some_and(|v| v == "1");
            let command = match self.input.get("B20").map_or("", String::as_str) {
                "" => "",
                "pause" => "pause",
                "slide-left" => "slide-left",
                "slide-right" => "slide-right",
                "to-the-bottom" => "to-the-bottom",
                "cut" => "cut",
                other => panic!("frame {frame}: a command the hand does not know: {other}"),
            };
            let keys = bw::Keys {
                up: on("B1"),
                down: on("B2"),
                left: on("B3"),
                right: on("B4"),
                a: on("B5"),
                b: on("B6"),
                start: on("B9"),
                select: on("B10"),
                command,
            };
            let before = self.game.wall;
            self.game.step(keys);
            let g = &self.game;
            assert_eq!(g.frame, frame, "the hand's frame is the replay's");
            let shifted = !g.lay && !g.starts && g.wall != before;
            if frame == 1 || g.lay || shifted || g.starts || g.topout || frame % 64 == 0 {
                brickwork_holds(c, g, frame);
                self.wholes += 1;
            } else {
                brickwork_state_holds(c, g, frame);
            }
            brickwork_tally_holds(c, g);
        }
    }

    /// The Tally, the game by hand's counts.
    fn brickwork_tally_holds(c: &Cartridge, g: &bw::Game) {
        let t = record_cells(c, "values", "Tally", "A1:B21");
        let num = |a: &str| {
            t.get(a)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        for kind in 1..=bw::KINDS {
            assert_eq!(
                num(&format!("B{}", kind + 1)),
                f64::from(g.tally_kinds[kind - 1]),
                "frame {}: the Tally's bricks of kind {kind}",
                g.frame
            );
        }
        for n in 1..=4 {
            assert_eq!(
                num(&format!("B{}", n + 11)),
                f64::from(g.tally_at_once[n - 1]),
                "frame {}: the Tally's lays clearing {n}",
                g.frame
            );
        }
        assert_eq!(
            [num("B17"), num("B18")],
            [f64::from(g.games), f64::from(g.topouts)],
            "frame {}: the Tally's games and top-outs",
            g.frame
        );
        assert_eq!(
            [num("B19"), num("B20"), num("B21")],
            [
                f64::from(g.tally_slides),
                f64::from(g.tally_dropped),
                f64::from(g.tally_cuts)
            ],
            "frame {}: the Tally's slides, bricks to the bottom and cuts",
            g.frame
        );
    }

    /// What a session of Brickwork did, beyond the game by hand's counts:
    /// the turns that kicked, the steps an arrow held repeated, the pauses,
    /// the highest level and the fewest frames a course reached, the frames
    /// the counts changed at, and the longest beat.
    struct BrickworkRun {
        game: bw::Game,
        kicks: u32,
        repeats: u32,
        pauses: u32,
        level: u32,
        period: u32,
        recounts: u32,
        longest_beat: u32,
        swaps: u32,
        refused: u32,
    }

    /// What a person types into a cell: a number, or a text.
    #[derive(Clone, Copy, Debug)]
    enum Typed {
        Number(f64),
        Text(&'static str),
    }

    impl Typed {
        /// The number the cell holds, or none.
        fn number(self) -> Option<f64> {
            match self {
                Typed::Number(x) => Some(x),
                Typed::Text(_) => None,
            }
        }

        /// The row a person's typing writes into a cell of the Pace.
        fn pace_row(self, row: u32) -> String {
            let value = match self {
                Typed::Number(x) => format!("{x}"),
                Typed::Text(t) => quoted(t),
            };
            format!("(cell \"Pace\" \"B{row}\" {value})")
        }
    }

    /// What a person types into the Pace before a frame, by the frame and the
    /// game as the last frame left it: each a row of the Pace and its value.
    type BrickworkTyping<'a> = &'a dyn Fn(u32, &bw::Game) -> Vec<(u32, Typed)>;

    /// Brickwork played by the bot over a cartridge's text for a number of
    /// frames, the host's seed written at the load, what a person types into
    /// the Pace written before its frame, every frame held to the game by
    /// hand, each brick entering one the counts held, and the Tally at the
    /// end.
    fn brickwork_session(
        text: &str,
        seed: u64,
        frames: u32,
        bot: &mut BrickworkBot,
        typing: BrickworkTyping,
    ) -> BrickworkRun {
        let mut c = Cartridge::load(text, "brickwork.vla", text.len()).expect("Brickwork loads");
        assert_eq!(
            c.write(&format!("(cell \"Clock\" \"B3\" {seed})")),
            Ok(1),
            "the host's seed"
        );
        let mut g = bw::Game::load(bw::Settings::default(), seed);
        let mut run = BrickworkRun {
            game: g.clone(),
            kicks: 0,
            repeats: 0,
            pauses: 0,
            level: 0,
            period: u32::MAX,
            recounts: 0,
            longest_beat: 0,
            swaps: 0,
            refused: 0,
        };
        let mut beat = 0u32;
        for frame in 1..=frames {
            for (row, typed) in typing(frame, &g) {
                c.write(&typed.pace_row(row)).unwrap_or_else(|e| {
                    panic!("frame {frame}: {typed:?} typed into Pace!B{row}: {e:?}")
                });
                g.settings.type_into(row, typed.number());
            }
            let keys = bot.decide(&g);
            c.write(&brickwork_inputs(&keys))
                .expect("the Input sheet takes the host's rows");
            assert!(c.step(0).done, "frame {frame} completes");
            let before = g.counts;
            let clip_before = g.clip_kind;
            g.step(keys);
            run.swaps += u32::from(g.cut && clip_before > 0);
            run.refused += u32::from(g.cut_refused);
            // a brick of the deal, one the counts held; one back from the Clipboard was dealt before
            if g.entered && !(g.cut && clip_before > 0) {
                assert!(
                    (1..=bw::KINDS).contains(&g.kind) && before[g.kind - 1] > 0,
                    "frame {frame}: a brick of kind {} entered, the counts in use {before:?}",
                    g.kind
                );
            }
            run.recounts += u32::from(g.recount);
            beat = if g.phase == bw::Phase::Beat {
                beat + 1
            } else {
                0
            };
            run.longest_beat = run.longest_beat.max(beat);
            run.kicks += u32::from(g.kicked);
            if g.moved
                && (g.held_left > g.settings.repeat_delay || g.held_right > g.settings.repeat_delay)
            {
                run.repeats += 1;
            }
            run.pauses += u32::from(keys.command == "pause");
            run.level = run.level.max(g.level);
            if g.phase == bw::Phase::Falling {
                run.period = run.period.min(g.period);
            }
            brickwork_holds(&c, &g, frame);
        }
        brickwork_tally_holds(&c, &g);
        run.game = g;
        run
    }

    /// The Bricks sheet draws each brick's four turns as the hand turns its
    /// first picture in its box: the Turns sheet's three masks a row, read
    /// from the pictures, held to the hand's cells.
    #[test]
    fn the_bricks_sheet_draws_each_turn_the_hand_turns() {
        let Some(text) = brickwork() else {
            return;
        };
        let mut c = Cartridge::load(&text, "brickwork.vla", text.len()).expect("Brickwork loads");
        assert_eq!(c.write("(cell \"Clock\" \"B3\" 1)"), Ok(1));
        c.write(&brickwork_inputs(&bw::Keys::default()))
            .expect("the Input rows");
        assert!(c.step(0).done);
        let t = kairos_cells(&c, "Turns", "A2:M37");
        for kind in 1..=bw::KINDS {
            for turn in 0..4 {
                let row = (kind - 1) * 4 + turn + 2;
                let cells = bw::cells(kind, turn);
                for (i, col) in ["C", "D", "E"].iter().enumerate() {
                    let want: i32 = cells
                        .iter()
                        .filter(|&&(r, _)| r == i as i32)
                        .map(|&(_, c)| 1 << c)
                        .sum();
                    assert_eq!(
                        t.get(&format!("{col}{row}")).cloned().unwrap_or_default(),
                        want.to_string(),
                        "the Turns' {col}{row}: {} turned {turn}, box row {i}",
                        bw::BRICKS[kind - 1].0
                    );
                }
            }
        }
    }

    /// A session of Brickwork, every frame held to the game by hand: a first
    /// game played well for forty bricks, each laid by a key, by the soft
    /// fall and the lay's delay, or carried by a held arrow, paused now and
    /// then; then laid at once where each enters until the wall tops out; and
    /// a second game begun once the wall has stood.
    #[test]
    fn a_session_of_brickwork_holds_every_frame_to_the_game_by_hand() {
        let Some(text) = brickwork() else {
            return;
        };
        let run = brickwork_session(&text, 12345, 3000, &mut BrickworkBot::new(40), &|_, _| {
            Vec::new()
        });
        let g = &run.game;
        assert!(
            g.games == 2 && g.topouts >= 1,
            "two games and a top-out: {} and {}",
            g.games,
            g.topouts
        );
        assert!(g.tally_at_once.iter().sum::<u32>() > 0, "courses cleared");
        assert!(run.level >= 3, "levels gained: {}", run.level);
        assert!(
            run.period < 60,
            "the pace quickened: {} frames a course",
            run.period
        );
        assert!(run.kicks > 0, "a turn that kicked");
        assert!(run.repeats > 0, "a held arrow repeating");
        assert!(run.pauses >= 4, "pauses, each resumed");
        assert!(
            g.tally_kinds.iter().all(|&n| n > 0),
            "every kind laid: {:?}",
            g.tally_kinds
        );
        assert!(g.tally_slides > 0, "a slide");
        assert!(g.tally_dropped > 0, "a brick to the bottom");
        assert!(
            g.tally_cuts >= 2 && run.swaps >= 1,
            "cuts into an empty Clipboard and from a full one: {} cuts, {} swaps",
            g.tally_cuts,
            run.swaps
        );
    }

    /// A cut whose brick has no room is refused, never a top-out: flues alone
    /// dealt and one cut to the Clipboard; then headers alone, the flue
    /// falling laid at once, and headers laid in column H, the wall's eighth,
    /// up to course 3, where the Clipboard's flue, three by three at the top
    /// center, no longer fits; then a header cut there, refused, the words
    /// saying so, the header falling on and the flue kept. Every frame held to
    /// the game by hand.
    #[test]
    fn a_cut_whose_brick_has_no_room_is_refused() {
        let Some(text) = brickwork() else {
            return;
        };
        let mut c = Cartridge::load(&text, "brickwork.vla", text.len()).expect("Brickwork loads");
        assert_eq!(c.write("(cell \"Clock\" \"B3\" 777)"), Ok(1));
        let mut g = bw::Game::load(bw::Settings::default(), 777);
        let mut frame = 0u32;
        let mut step =
            |c: &mut Cartridge, g: &mut bw::Game, keys: bw::Keys, typed: &[(u32, f64)]| {
                frame += 1;
                for &(row, v) in typed {
                    c.write(&format!("(cell \"Pace\" \"B{row}\" {v})"))
                        .expect("a count typed");
                    g.settings.type_into(row, Some(v));
                }
                c.write(&brickwork_inputs(&keys)).expect("the Input rows");
                assert!(c.step(0).done, "frame {frame} completes");
                g.step(keys);
                brickwork_holds(c, g, frame);
                frame
            };
        let flues: Vec<(u32, f64)> = (12..=20)
            .map(|r| (r, if r == 20 { 1.0 } else { 0.0 }))
            .collect();
        step(&mut c, &mut g, bw::Keys::default(), &flues);
        while g.phase != bw::Phase::Falling {
            let start = g.frame == 3;
            step(
                &mut c,
                &mut g,
                bw::Keys {
                    start,
                    ..bw::Keys::default()
                },
                &[],
            );
        }
        assert_eq!(g.kind, 9, "a flue falls");
        step(
            &mut c,
            &mut g,
            bw::Keys {
                command: "cut",
                ..bw::Keys::default()
            },
            &[],
        );
        assert!(
            g.cut && g.clip_kind == 9 && g.kind == 9,
            "the flue cut to the Clipboard and another dealt"
        );
        let headers: Vec<(u32, f64)> = (12..=20)
            .map(|r| (r, if r == 12 { 1.0 } else { 0.0 }))
            .collect();
        step(
            &mut c,
            &mut g,
            bw::Keys {
                select: true,
                ..bw::Keys::default()
            },
            &headers,
        );
        let mut last = bw::Keys::default();
        while g.wall[2][7] == 0 {
            assert!(g.frame < 2000, "the column of headers grows");
            let mut k = bw::Keys::default();
            if g.phase == bw::Phase::Falling {
                if g.brick.column < 8 {
                    k.right = !last.right;
                } else {
                    k.select = !last.select;
                }
            }
            step(&mut c, &mut g, k, &[]);
            last = k;
        }
        while g.phase != bw::Phase::Falling || g.brick.course > 2 {
            assert!(g.frame < 2100, "a header falls at the top");
            step(&mut c, &mut g, bw::Keys::default(), &[]);
        }
        let falling = (g.kind, g.serial);
        step(
            &mut c,
            &mut g,
            bw::Keys {
                command: "cut",
                ..bw::Keys::default()
            },
            &[],
        );
        assert!(g.cut_refused && !g.cut, "the cut refused");
        assert_eq!((g.kind, g.serial), falling, "the header falls on");
        assert_eq!(g.clip_kind, 9, "the flue kept in the Clipboard");
        assert_eq!(
            g.words(),
            "Ctrl+X: no room at the top for the brick it brings."
        );
        assert_eq!(g.topouts, 0, "a cut never tops out");
    }

    /// A person types into the Pace while the wall waits, while it is built
    /// and after it tops out, and the game reads each value held inside its
    /// bounds: a count changed deals the bags again, so no brick of none
    /// enters; a count grown, none counted, a bag of one and of two, a text
    /// and a number past its bounds; the settings likewise; and the beat's
    /// length typed while a beat that clears runs, which waits for the next.
    /// Every frame held to the game by hand.
    #[test]
    fn what_a_person_types_into_the_pace_never_stops_the_wall() {
        let Some(text) = brickwork() else {
            return;
        };
        use Typed::{Number as N, Text as T};
        let defaults = [60.0, 0.03, 1.0, 30.0, 10.0, 2.0, 2.0, 12.0, 60.0];
        let counts = [2.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        let beat_typed = std::cell::Cell::new(0u32);
        let over_typed = std::cell::Cell::new(false);
        let typing = |frame: u32, g: &bw::Game| -> Vec<(u32, Typed)> {
            match frame {
                2 => return vec![(19, N(0.0))],
                150 => return vec![(20, N(0.0))],
                300 => return vec![(12, N(4.0))],
                450 => return vec![(13, N(-3.0)), (14, N(2.9)), (15, T("two"))],
                600 => return (12..=20).map(|r| (r, N(0.0))).collect(),
                750 => return vec![(12, N(1.0))],
                900 => return vec![(16, N(1.0))],
                1050 => {
                    return vec![
                        (6, N(0.0)),
                        (2, N(-0.2)),
                        (3, N(0.5)),
                        (1, T("brisk")),
                        (13, N(9.0)),
                    ]
                }
                1800 => {
                    let mut v: Vec<(u32, Typed)> =
                        (1..=9).map(|r| (r, N(defaults[r as usize - 1]))).collect();
                    v.extend((12..=20).map(|r| (r, N(counts[r as usize - 12]))));
                    return v;
                }
                _ => {}
            }
            if frame > 1100
                && beat_typed.get() == 0
                && g.phase == bw::Phase::Beat
                && g.clearing
                && g.since == 4
            {
                beat_typed.set(frame);
                return vec![(8, N(1.0))];
            }
            if g.phase == bw::Phase::Over && g.since == 5 && !over_typed.get() {
                over_typed.set(true);
                return vec![(17, N(4.0))];
            }
            Vec::new()
        };
        let mut bot = BrickworkBot::new(u32::MAX);
        bot.reckless_frame = 1900;
        let run = brickwork_session(&text, 4242, 2600, &mut bot, &typing);
        let g = &run.game;
        assert!(
            run.recounts == 10,
            "the counts changed at {} frames",
            run.recounts
        );
        assert!(
            beat_typed.get() > 0,
            "a beat's length typed while a beat ran"
        );
        assert!(
            run.longest_beat <= 12,
            "the longest beat ran {} frames",
            run.longest_beat
        );
        assert!(over_typed.get(), "a count typed after the wall topped out");
        assert!(
            g.games == 2 && g.topouts >= 1,
            "{} games, {} top-outs",
            g.games,
            g.topouts
        );
        assert_eq!(g.settings.beat, 12, "the beat's length typed back");
    }

    /// A lay key held as the wall loads begins no game at the first frame,
    /// which deals the bags; pressed again, the game begins with the first
    /// brick the wall showed next.
    #[test]
    fn a_key_held_as_the_wall_loads_begins_no_game() {
        let Some(text) = brickwork() else {
            return;
        };
        let mut c = Cartridge::load(&text, "brickwork.vla", text.len()).expect("Brickwork loads");
        assert_eq!(c.write("(cell \"Clock\" \"B3\" 99)"), Ok(1));
        let mut g = bw::Game::load(bw::Settings::default(), 99);
        let held = bw::Keys {
            start: true,
            ..bw::Keys::default()
        };
        let mut shown = 0;
        for (frame, keys) in [held, held, bw::Keys::default(), held]
            .into_iter()
            .enumerate()
        {
            let frame = frame as u32 + 1;
            c.write(&brickwork_inputs(&keys)).expect("the Input rows");
            assert!(c.step(0).done);
            g.step(keys);
            brickwork_holds(&c, &g, frame);
            if frame < 4 {
                assert_eq!(g.phase, bw::Phase::Waiting, "frame {frame}: the wall waits");
                shown = g.next()[0];
            }
        }
        assert_eq!(g.phase, bw::Phase::Falling, "the press begins the game");
        assert_eq!(g.kind, shown, "the first brick is the one shown next");
        brickwork_tally_holds(&c, &g);
        assert_eq!(g.games, 1);
    }

    // ---- CART.17: Cycles, one person against the house ----

    /// Cycles (CART.17): the duel on one sheet and the house's Mind, read
    /// from the repository at run time.
    fn cycles() -> Option<String> {
        crate::repository::read("cycles/cycles.vla")
    }

    use crate::cycles as cy;

    /// One frame's Input rows as the host writes them at a rate to a
    /// cartridge of version 7: the arrows, Enter and Space player 1 holds,
    /// the sheet shown and the command run.
    fn cycles_inputs(k: &cy::Keys) -> String {
        let mut held = Vec::new();
        for (on, button) in [
            (k.up, 0),
            (k.down, 1),
            (k.left, 2),
            (k.right, 3),
            (k.start, 8),
            (k.select, 9),
        ] {
            if on {
                held.push((button, 0));
            }
        }
        let mut rows = input_rows(&held, (0, 0), [0, 0, 0], 0, ("", ""));
        rows.push_str("(cell \"Input\" \"B19\" \"Arena\")\n");
        rows.push_str(&format!("(cell \"Input\" \"B20\" {})\n", quoted(k.command)));
        rows
    }

    /// A truth as the cells hold it, 1 or 0.
    fn bit(b: bool) -> f64 {
        f64::from(u8::from(b))
    }

    /// One frame of Cycles held to the game by hand: every cell of the State
    /// the hand computes; every cell of the sheet and its frame, with the
    /// rules lit at each; the words beside it; the Mind's three rows, every
    /// count and working, and its choice; and the Tally.
    fn cycles_holds(c: &Cartridge, g: &cy::Game, frame: u32) {
        let st = record_cells(c, "values", "State", "B1:B58");
        let text = |a: &str| st.get(a).cloned().unwrap_or_default();
        let num = |a: &str| text(a).parse::<f64>().unwrap_or(f64::NAN);
        let held = [
            ("B7, begin held", num("B7"), bit(g.begin_held)),
            ("B8, the begin key", num("B8"), bit(g.begin_key)),
            ("B9, paused", num("B9"), bit(g.paused)),
            ("B10, go", num("B10"), bit(g.go())),
            ("B11, playing", num("B11"), bit(g.playing)),
            ("B16, the way pressed", num("B16"), f64::from(g.pressed_way)),
            ("B17, judged against", num("B17"), f64::from(g.aimed)),
            ("B18, the press counts", num("B18"), bit(g.press_counts)),
            (
                "B19, the turn kept, after the press",
                num("B19"),
                f64::from(g.kept_now),
            ),
            (
                "B20, the one behind it",
                num("B20"),
                f64::from(g.behind_now),
            ),
            ("B21, starts", num("B21"), bit(g.starts)),
            ("B22, fresh", num("B22"), bit(g.fresh)),
            ("B23, step", num("B23"), bit(g.step)),
            ("B24, the turn kept", num("B24"), f64::from(g.turn_kept)),
            (
                "B25, the one behind it",
                num("B25"),
                f64::from(g.turn_behind),
            ),
            ("B26, since the step", num("B26"), f64::from(g.since_step)),
            ("B27, the phase", num("B27"), f64::from(g.phase.code())),
            ("B28, since the phase", num("B28"), f64::from(g.since_phase)),
            ("B29, the round", num("B29"), f64::from(g.round)),
            ("B30, the round's step", num("B30"), f64::from(g.round_step)),
            ("B31, the waves' serial", num("B31"), g.serial as f64),
            ("B32, the stamp", num("B32"), g.stamp() as f64),
            ("B33, your heading", num("B33"), f64::from(g.heading)),
            (
                "B34, the house's heading",
                num("B34"),
                f64::from(g.house_heading),
            ),
            ("B35, your next row", num("B35"), f64::from(g.next.0)),
            ("B36, your next column", num("B36"), f64::from(g.next.1)),
            (
                "B37, the house's next row",
                num("B37"),
                f64::from(g.house_next.0),
            ),
            (
                "B38, the house's next column",
                num("B38"),
                f64::from(g.house_next.1),
            ),
            ("B39, your way is written", num("B39"), bit(g.blocked)),
            (
                "B40, the house's way is written",
                num("B40"),
                bit(g.house_blocked),
            ),
            ("B41, one cell for both", num("B41"), bit(g.same_cell)),
            ("B42, you close a circle", num("B42"), bit(g.closes)),
            (
                "B43, the house closes a circle",
                num("B43"),
                bit(g.house_closes),
            ),
            ("B44, you move", num("B44"), bit(g.moves)),
            ("B45, the house moves", num("B45"), bit(g.house_moves)),
            ("B46, your row", num("B46"), f64::from(g.cursor.0)),
            ("B47, your column", num("B47"), f64::from(g.cursor.1)),
            ("B48, the house's row", num("B48"), f64::from(g.house.0)),
            ("B49, the house's column", num("B49"), f64::from(g.house.1)),
            ("B50, the result", num("B50"), f64::from(g.result)),
            ("B51, the circle's row", num("B51"), f64::from(g.circle.0)),
            (
                "B52, the circle's column",
                num("B52"),
                f64::from(g.circle.1),
            ),
            ("B53, the first die", num("B53"), g.dice[0] as f64),
            ("B54, the second die", num("B54"), g.dice[1] as f64),
            ("B55, the third die", num("B55"), g.dice[2] as f64),
        ];
        for (what, got, want) in held {
            assert!(
                got == want,
                "frame {frame}: State!{what} is {got}, the game by hand's {want}"
            );
        }
        assert_eq!(text("B56"), g.words(), "frame {frame}: the words");
        assert_eq!(text("B57"), g.hint(), "frame {frame}: the hint");
        assert_eq!(
            text("B58"),
            g.verdict(),
            "frame {frame}: whose round it was"
        );

        // the cell the page keeps in view (ENGINE.55): your cursor, the sheet the
        // Camera shows being the Arena
        let camera = record_cells(c, "values", "Camera", "A1:B5");
        let seen = |a: &str| camera.get(a).cloned().unwrap_or_default();
        assert_eq!(
            (seen("A4"), seen("A5")),
            ("follow-row".to_string(), "follow-column".to_string()),
            "frame {frame}: the Camera's fourth and fifth labels"
        );
        assert_eq!(
            (seen("B4"), seen("B5")),
            (g.cursor.0.to_string(), g.cursor.1.to_string()),
            "frame {frame}: the cell the Camera asks to be kept in view is your cursor's"
        );
        assert_eq!(
            seen("B3"),
            "Arena",
            "frame {frame}: the sheet the game shows"
        );

        // the sheet and its frame, a cell at a time, and the rules lit at each
        let window = format!("A1:AS{}", cy::ROWS);
        let Ok(Viewed::Text(record)) = c.view("values", "Arena", Some(&window)) else {
            panic!("the Arena's record");
        };
        let (mut cells, mut lit) = (
            std::collections::HashMap::new(),
            std::collections::HashMap::new(),
        );
        for line in record.lines() {
            if let Some((addr, rest)) = line
                .strip_prefix("(lit \"Arena\" \"")
                .and_then(|r| r.split_once("\" "))
            {
                let rules: Vec<u32> = rest
                    .trim_end_matches(')')
                    .split_whitespace()
                    .filter_map(|n| n.parse().ok())
                    .collect();
                lit.insert(addr.to_string(), rules);
                continue;
            }
            for head in ["(value \"Arena\" \"", "(cell \"Arena\" \""] {
                if let Some((addr, v)) = line
                    .strip_prefix(head)
                    .and_then(|rest| rest.split_once("\" "))
                {
                    let v = v.trim_end_matches(')').trim_matches('"');
                    cells.insert(addr.to_string(), v.to_string());
                }
            }
        }
        for row in 1..=cy::ROWS {
            for column in 1..=cy::COLUMNS {
                let addr = address(row as u32, column as u32);
                // The frame's word and a wall's are two, a look each: the hand
                // holds one marker for both, and the place tells which.
                let inside = (2..cy::ROWS).contains(&row) && (2..cy::COLUMNS).contains(&column);
                let want = match g.sheet[row][column] {
                    cy::DATA if inside => "wall".to_string(),
                    cy::DATA => "#".to_string(),
                    n => n.to_string(),
                };
                let got = cells.get(&addr).cloned().unwrap_or_default();
                assert!(
                    got == want,
                    "frame {frame}: Arena!{addr} holds {got:?}, the game by hand's {want:?} (you at {:?}, the house at {:?}, step {})",
                    g.cursor,
                    g.house,
                    g.round_step
                );
                let want = if inside {
                    g.lit(row, column)
                } else {
                    Vec::new()
                };
                let got = lit.get(&addr).cloned().unwrap_or_default();
                assert!(
                    got == want,
                    "frame {frame}: Arena!{addr} is lit by {got:?}, the game by hand's {want:?}"
                );
            }
        }
        let shown = |addr: &str| cells.get(addr).cloned().unwrap_or_default();
        assert_eq!(
            shown("AR4"),
            g.words(),
            "frame {frame}: the words beside the sheet"
        );
        assert_eq!(
            shown("AR5"),
            g.verdict(),
            "frame {frame}: whose round it was, under them"
        );
        assert_eq!(shown("AR6"), g.hint(), "frame {frame}: the hint under that");

        // the Mind: a row a door, a column a sentence, and the choice
        let mind = record_cells(c, "values", "Mind", "A1:AA10");
        let at = |a: &str| {
            mind.get(a)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        for (place, door) in g.doors.iter().enumerate() {
            let row = place + 2;
            let mut held = vec![
                ("B, its heading", format!("B{row}"), f64::from(door.heading)),
                ("C, its cell's row", format!("C{row}"), f64::from(door.row)),
                (
                    "D, its cell's column",
                    format!("D{row}"),
                    f64::from(door.column),
                ),
                (
                    "E, a written cell is the end",
                    format!("E{row}"),
                    bit(door.open),
                ),
                ("F, keep a way ahead", format!("F{row}"), door.way as f64),
                (
                    "G, keep a wall beside you",
                    format!("G{row}"),
                    door.wall as f64,
                ),
                (
                    "H, do not cut your own room in two",
                    format!("H{row}"),
                    bit(door.split),
                ),
                (
                    "I, take the door with the most room",
                    format!("I{row}"),
                    door.room as f64,
                ),
                ("J, hold your course", format!("J{row}"), bit(place == 0)),
                (
                    "K, leave the other's cell alone",
                    format!("K{row}"),
                    bit(door.others),
                ),
                ("L, points", format!("L{row}"), door.points as f64),
                ("M, order", format!("M{row}"), door.order as f64),
                ("N, chosen", format!("N{row}"), bit(door.chosen)),
                ("W, to its left", format!("W{row}"), bit(door.left)),
                ("X, to its right", format!("X{row}"), bit(door.right)),
                (
                    "Y, the left corner",
                    format!("Y{row}"),
                    bit(door.left_corner),
                ),
                (
                    "Z, the right corner",
                    format!("Z{row}"),
                    bit(door.right_corner),
                ),
                ("AA, its whim", format!("AA{row}"), door.whim as f64),
            ];
            for (index, cell) in door.past.iter().enumerate() {
                held.push((
                    "P to V, the cells past it",
                    address(row as u32, 16 + index as u32),
                    bit(*cell),
                ));
            }
            for (what, addr, want) in held {
                let got = at(&addr);
                assert!(
                    got == want,
                    "frame {frame}: Mind!{addr} ({what}) is {got}, the game by hand's {want} (the house at {:?} heading {}, you at {:?}, the wave's reach {})",
                    g.house,
                    g.house_heading,
                    g.cursor,
                    g.reach()
                );
            }
        }
        for (addr, want) in [
            ("F6", 3.0),
            ("G6", 2.0),
            ("H6", -60.0),
            ("I6", 10.0),
            ("J6", 1.0),
        ] {
            assert!(
                at(addr) == want,
                "frame {frame}: Mind!{addr}, a sentence's weight, is {}, the hand's {want}",
                at(addr)
            );
        }
        assert!(
            at("B8") == f64::from(cy::SIGHT),
            "frame {frame}: the sight is {}, the hand's {}",
            at("B8"),
            cy::SIGHT
        );
        assert!(
            at("B9") == g.choice_row as f64 && at("B10") == f64::from(g.choice),
            "frame {frame}: the Mind chooses row {} and heading {}, the game by hand's {} and {}",
            at("B9"),
            at("B10"),
            g.choice_row,
            g.choice
        );

        // the Tally
        let tally = record_cells(c, "values", "Tally", "B1:B5");
        for (index, want) in g.tally.iter().enumerate() {
            let addr = format!("B{}", index + 1);
            let got = tally.get(&addr).cloned().unwrap_or_default();
            assert!(
                got == want.to_string(),
                "frame {frame}: Tally!{addr} is {got}, the game by hand's {want}"
            );
        }
    }

    /// What a person types into the Layout before a frame, by the frame:
    /// each a cell's row and column, filled.
    type CyclesTyping<'a> = &'a dyn Fn(u32) -> Vec<(usize, usize)>;

    /// Cycles played over a cartridge's text for a number of frames, the
    /// host's seed written at the load, what a person types into the Layout
    /// written before its frame, the keys those a player gives for each
    /// frame, and every frame held to the game by hand.
    fn cycles_session(
        text: &str,
        seed: u64,
        frames: u32,
        player: &mut dyn FnMut(&cy::Game) -> cy::Keys,
        typing: CyclesTyping,
    ) -> cy::Game {
        let mut c = Cartridge::load(text, "cycles.vla", text.len()).expect("Cycles loads");
        assert_eq!(
            c.write(&format!("(cell \"Clock\" \"B3\" {seed})")),
            Ok(1),
            "the host's seed"
        );
        let mut g = cy::Game::load(seed);
        for frame in 1..=frames {
            for (row, column) in typing(frame) {
                let addr = address(row as u32, column as u32);
                c.write(&format!("(cell \"Layout\" \"{addr}\" \"x\")"))
                    .unwrap_or_else(|e| panic!("frame {frame}: Layout!{addr} typed: {e:?}"));
                g.layout[row][column] = true;
            }
            let keys = player(&g);
            c.write(&cycles_inputs(&keys))
                .expect("the Input sheet takes the host's rows");
            assert!(c.step(0).done, "frame {frame} completes");
            g.step(keys);
            cycles_holds(&c, &g, frame);
        }
        g
    }

    /// A session of Cycles, every frame held to the game by hand: a player
    /// who reads room and fumbles as a person does, the way back pressed and
    /// the way already headed, a second turn kept behind the first, P
    /// pressed and pressed again; rounds begun by Enter and by Space; and
    /// rounds lost to the house.
    #[test]
    fn a_session_of_cycles_holds_every_frame_to_the_game_by_hand() {
        let Some(text) = cycles() else {
            return;
        };
        let mut reader = cy::Reader::new(31);
        reader.quirks = true;
        let mut pauses = 0u32;
        let g = cycles_session(
            &text,
            12345,
            2400,
            &mut |g| {
                let keys = reader.decide(g);
                pauses += u32::from(keys.command == "pause");
                keys
            },
            &|_| Vec::new(),
        );
        assert!(g.tally[0] >= 3, "rounds begun: {:?}", g.tally);
        assert!(g.tally[2] >= 1, "a round the house took: {:?}", g.tally);
        assert!(g.two_kept >= 1, "a second turn kept behind the first");
        assert!(pauses >= 2, "a pause, and its resume: {pauses}");
    }

    /// A round the player takes, every frame held to the game by hand. The
    /// house wins most rounds against the reader of room, so the hand alone
    /// first finds a reader whose first round the house loses, the game the
    /// same whether the room is searched at every frame or where it is read;
    /// then that round is played over the cartridge.
    #[test]
    fn a_round_the_house_loses_holds_every_frame_too() {
        let Some(text) = cycles() else {
            return;
        };
        let seed = 2026;
        let found = (1..400u64).find_map(|reader_seed| {
            let mut g = cy::Game::load(seed);
            g.every_frame = false;
            let mut reader = cy::Reader::new(reader_seed);
            while g.tally[1] + g.tally[2] + g.tally[3] == 0 && g.frame < 1200 {
                let keys = reader.decide(&g);
                g.step(keys);
            }
            (g.tally[1] == 1).then_some((reader_seed, g.frame))
        });
        let (reader_seed, frames) = found.expect("a reader of room that takes its first round");
        let mut reader = cy::Reader::new(reader_seed);
        let g = cycles_session(&text, seed, frames + 10, &mut |g| reader.decide(g), &|_| {
            Vec::new()
        });
        assert_eq!(g.result, 2, "the house closed a circle: {:?}", g.tally);
        assert_eq!(&g.tally[..4], &[1, 1, 0, 0], "the player's round");
    }

    /// Data already in the sheet, and both cursors into one cell: walls typed
    /// into the Layout before the round leave the house one way, along its
    /// own row, and the player steers down, across and up to enter the cell
    /// the house enters at the same step. Both close a circle, the round is
    /// nobody's, and every frame is held to the game by hand.
    #[test]
    fn both_into_one_cell_is_nobody_s_round() {
        let Some(text) = cycles() else {
            return;
        };
        let walls = |frame: u32| {
            if frame != 2 {
                return Vec::new();
            }
            // the row above the house's, 21, and the player's own, 22, past its first cell
            let above = (13..=31).map(|column| (20, column));
            let below = (14..=31).map(|column| (22, column));
            above.chain(below).collect()
        };
        // the player's steps of the round: eight down, one right, then up
        let way_at = |step: i32| match step {
            1..=8 => cy::DOWN,
            9 => cy::RIGHT,
            _ => cy::UP,
        };
        let g = cycles_session(
            &text,
            77,
            320,
            &mut |g| match g.phase {
                cy::Phase::Waiting => cy::Keys {
                    start: g.frame == 3,
                    ..cy::Keys::default()
                },
                cy::Phase::Running if g.since_step == 0 => {
                    let way = way_at(g.round_step);
                    if way == g.heading {
                        cy::Keys::default()
                    } else {
                        cy::Keys::arrow(way)
                    }
                }
                _ => cy::Keys::default(),
            },
            &walls,
        );
        assert_eq!(g.sheet[20][13], cy::DATA, "a wall typed into the Layout");
        assert_eq!(g.result, 3, "both closed a circle: {:?}", g.tally);
        assert_eq!(g.circle, (21, 13));
        assert_eq!(g.words(), "Both closed a circle at M21.");
        assert_eq!(g.verdict(), "The round is nobody's.");
        assert_eq!(&g.tally[..4], &[1, 0, 0, 1]);
    }

    // ---- CART.16: Afterlife's sheet ----

    use crate::afterlife as af;

    /// Afterlife's cartridge, its source and its golden, Walter Alder's reel,
    /// read from the repository at run time.
    fn afterlife() -> Option<(String, String, String)> {
        Some((
            crate::repository::read("afterlife/afterlife.vla")?,
            crate::repository::read("afterlife/afterlife.source.vla")?,
            crate::repository::read("afterlife/walter.prolog")?.replace("\r\n", "\n"),
        ))
    }

    /// The reel a grid's tabs say by the first slice's hand: each tab's `values`
    /// record read by the hand's reader and written by its writer.
    fn afterlife_by_hand(c: &Cartridge) -> Result<String, String> {
        let records: Vec<String> = af::TABS
            .iter()
            .map(|tab| match c.view("values", tab.name, None) {
                Ok(Viewed::Text(record)) => record,
                other => panic!("{}'s values: {other:?}", tab.name),
            })
            .collect();
        af::write(&af::of_records(&records)?)
    }

    /// The reel a grid's tabs say: the engine's act, the Format sheet's
    /// templates over the tabs (the second slice), which the page's Save and the
    /// door at the command line take; a refusal by its words.
    fn afterlife_written(c: &Cartridge) -> Result<String, String> {
        c.file_text().map_err(|r| format!("{}: {}", r.id, r.text))
    }

    /// The golden's round trip (`CART.16`'s oracle): Walter Alder's reel, 934
    /// lines and 559 facts, is written back byte for byte by the reader and
    /// the writer alone; by the cartridge that holds it, loaded and its tabs
    /// read; and by a save of that cartridge, loaded in its turn. And the
    /// source's block is the reel's rows, as the door writes them.
    #[test]
    fn afterlife_s_golden_comes_back_from_the_tabs_byte_for_byte() {
        let Some((text, source, walter)) = afterlife() else {
            return;
        };
        let reel = af::read(&walter).expect("the golden reads");
        assert_eq!((reel.lines(), reel.facts()), (934, 559));
        assert_eq!(
            af::write(&reel).as_deref(),
            Ok(walter.as_str()),
            "the reader and the writer alone"
        );
        assert_eq!(
            af::with_block(&source, &af::block(&reel)).as_deref(),
            Some(source.as_str()),
            "the source's block is the golden's rows: cargo run --release --example afterlife writes it"
        );
        let c = Cartridge::load(&text, "afterlife.vla", text.len()).expect("Afterlife loads");
        assert_eq!(
            afterlife_written(&c).as_deref(),
            Ok(walter.as_str()),
            "the cartridge's tabs, by its Format sheet"
        );
        assert_eq!(
            afterlife_by_hand(&c).as_deref(),
            Ok(walter.as_str()),
            "the cartridge's tabs, by the hand"
        );
        let save = save_of(&c, &text);
        let resumed =
            Cartridge::load(&save, "afterlife-0.vla", save.len()).expect("the save loads");
        assert_eq!(
            afterlife_written(&resumed).as_deref(),
            Ok(walter.as_str()),
            "a save's tabs"
        );
        // The second slice: the golden opened under the cartridge is the cartridge
        // the pass wrote, every sheet's fills, and so is the golden opened under a
        // cartridge that held another reel; and the hand's rows are the templates'.
        let opened = Cartridge::opened(&text, &walter).expect("the golden opens");
        let again = Cartridge::load(&opened, "walter.prolog", opened.len()).expect("it loads");
        assert_eq!(fills_of(&again), fills_of(&c), "a file opened");
        assert_eq!(afterlife_written(&again).as_deref(), Ok(walter.as_str()));
        let other = "% another reel\nreel(1).\nopening(hi).\n\nresponse(hi, \"Hi.\").\nunknown(hi).   % a note\n";
        let under = Cartridge::opened(&text, other).expect("another reel opens");
        let small = Cartridge::load(&under, "other.prolog", under.len()).expect("it loads");
        assert_eq!(
            afterlife_written(&small).as_deref(),
            Ok("% another reel\nreel(1).\nopening(hi).\n\nresponse(hi, \"Hi.\").\nunknown(hi).                                    % a note\n"),
            "Walter's rows gone from every tab, and the comment at its column"
        );
        let back = Cartridge::opened(&under, &walter).expect("the golden opens over it");
        let walter_again = Cartridge::load(&back, "walter.prolog", back.len()).expect("it loads");
        assert_eq!(
            fills_of(&walter_again),
            fills_of(&c),
            "the golden over another reel"
        );
        let format = c.format().expect("the Format sheet reads");
        assert_eq!(
            (
                format.kind.as_str(),
                format.comment.as_str(),
                format.first_row
            ),
            (".prolog", "%", 2)
        );
        let read = crate::lines::read(&format, &walter).expect("the templates read the golden");
        assert_eq!(read.lines(), reel.lines());
        for ((tab, rows), hand) in format.tabs.iter().zip(&read.tabs).zip(&reel.tabs) {
            assert_eq!(rows.len(), hand.len(), "{}", tab.name);
            for (i, (row, hand)) in rows.iter().zip(hand).enumerate() {
                let mut cells = vec![String::new(); hand.len()];
                for (column, cell) in row {
                    cells[*column as usize - 1] = match cell {
                        crate::lines::Laid::Text(t) => t.clone(),
                        crate::lines::Laid::Number(n) => n.to_string(),
                    };
                }
                assert_eq!(&cells, hand, "{}, row {}", tab.name, i + 2);
            }
        }
    }

    /// What a person does in the tabs is what the file says (`CART.16`): a
    /// response reworded, a line added under the last of its tab, a comment
    /// typed and a cell emptied are each their line, and no other line moves;
    /// and a row no line can say is refused by its tab and its row.
    #[test]
    fn afterlife_s_edits_are_the_file_s_lines() {
        let Some((text, _, walter)) = afterlife() else {
            return;
        };
        let reel = af::read(&walter).expect("the golden reads");
        let mut c = Cartridge::load(&text, "afterlife.vla", text.len()).expect("Afterlife loads");
        let greeting = "response(hello, \"Hello, kiddo. I'm glad you came by. Sit down a minute. What would you like to know?\").\n";
        assert_eq!(
            walter.matches(greeting).count(),
            1,
            "the greeting's line, once"
        );

        // A response reworded: its line alone.
        assert_eq!(
            c.write("(cell \"Responses\" \"B7\" \"Hello again.\\\\n\\\\nSit down.\")"),
            Ok(1)
        );
        c.step(0);
        let reworded = walter.replace(
            greeting,
            "response(hello, \"Hello again.\\n\\nSit down.\").\n",
        );
        assert_eq!(afterlife_written(&c).as_deref(), Ok(reworded.as_str()));

        // A line added under the last of the Follows, a comment under it, and a comment at its end.
        let row = reel.tabs[3].len() + 2;
        let added = format!(
            "(cell \"Follows\" \"A{row}\" \"hello\")\n(cell \"Follows\" \"B{row}\" \"Are you there?\")\n(cell \"Follows\" \"C{row}\" \"keeping\")\n(cell \"Follows\" \"D{row}\" \"a line of the test's\")\n(cell \"Follows\" \"A{}\" \"% and a comment under it\")",
            row + 1
        );
        assert_eq!(c.write(&added), Ok(5));
        c.step(0);
        let last = walter
            .lines()
            .rfind(|l| l.starts_with("follow("))
            .expect("a follow");
        // Its second argument at column 23 and its third at 64, as the file keeps a follow's;
        // its comment one space after it, the line standing past column 49.
        let line = format!(
            "follow(hello,{}\"Are you there?\",{}keeping). % a line of the test's",
            " ".repeat(9),
            " ".repeat(24)
        );
        let grown = reworded.replace(
            &format!("{last}\n"),
            &format!("{last}\n{line}\n% and a comment under it\n"),
        );
        assert_ne!(grown, reworded);
        assert_eq!(afterlife_written(&c).as_deref(), Ok(grown.as_str()));

        // The comment emptied, as Delete empties a cell: its line is gone.
        assert_eq!(
            c.write(&format!("(cell \"Follows\" \"A{}\" \"\")", row + 1)),
            Ok(1)
        );
        c.step(0);
        let emptied = grown.replace("% and a comment under it\n", "");
        assert_eq!(afterlife_written(&c).as_deref(), Ok(emptied.as_str()));

        // A name that is no name: refused by its cell, nothing written; the hand by its tab and its row.
        assert_eq!(c.write("(cell \"Responses\" \"A7\" \"Hello\")"), Ok(1));
        c.step(0);
        let refused = afterlife_written(&c).expect_err("a name with a capital");
        assert!(
            refused.starts_with("cart-file-unwritten: The file was not written: Responses!A7 holds \"Hello\", which is not a name"),
            "{refused}"
        );
        let refused = afterlife_by_hand(&c).expect_err("a name with a capital");
        assert!(
            refused.starts_with("Responses, row 7: its File Name, \"Hello\", is not a name"),
            "{refused}"
        );
    }

    // ---- CART.16's second slice: version 9, a file's lines on the Format sheet ----

    /// A card of one sheet at rate 0, written to a version, with rows after its headers.
    fn pairs(spec: u32, rows: &str) -> String {
        format!(
            "(cartridge \"pairs\"\n  (spec {spec})\n  (title \"Pairs\")\n  (rate 0)\n  (screen grid 4 3)\n  (seed 1))\n(sheet \"Pairs\" visible)\n(cell \"Pairs\" \"A1\" \"Key\")\n(cell \"Pairs\" \"B1\" \"Value\")\n{rows}"
        )
    }

    /// Its Format sheet: a file of settings, a word, an equals sign and a whole
    /// number or the rest, its comments led by a number sign, from row 2.
    const PAIRS_FORMAT: &str = "(cell \"Format\" \"A1\" \"type\")\n(cell \"Format\" \"B1\" \".env\")\n(cell \"Format\" \"A2\" \"comment\")\n(cell \"Format\" \"B2\" \"#\")\n(cell \"Format\" \"A3\" \"first row\")\n(cell \"Format\" \"B3\" 2)\n(cell \"Format\" \"A6\" \"Pairs\")\n(cell \"Format\" \"B6\" \"{A:word}={B:whole|rest}\")\n";

    fn record_of(c: &Cartridge, sheet: &str) -> String {
        match c.view("values", sheet, None) {
            Ok(Viewed::Text(record)) => record,
            other => panic!("{sheet}'s values: {other:?}"),
        }
    }

    /// Version 9's sheet (`CART.16`'s second slice): the Format sheet is a device
    /// of a (spec 9) cartridge alone, held to `A1:B105` and to values, described
    /// after the others, and read by `crate::lines` at the load, a defect refused
    /// by its cell at its row's line. For a cartridge written to 1 to 8 a sheet
    /// of that name is its own, and it says no file's lines.
    #[test]
    fn version_nine_s_sheet_is_a_version_nine_cartridge_s_alone() {
        let nine = pairs(9, PAIRS_FORMAT);
        let mut c = load(&nine).expect("a (spec 9) Format sheet loads");
        assert!(
            c.describe()
                .contains("(device \"Format\" \"A1:B105\" effect)\n(budget "),
            "{}",
            c.describe()
        );
        let format = c.format().expect("the Format sheet reads");
        assert_eq!(
            (
                format.kind.as_str(),
                format.comment.as_str(),
                format.first_row,
                format.crlf
            ),
            (".env", "#", 2, false)
        );
        assert_eq!(format.tabs[0].columns, [1, 2]);
        // Written to 8, the sheet is the cartridge's own: any cell, no device row, no file.
        let eight = pairs(
            8,
            &format!("{PAIRS_FORMAT}(formula \"Format\" \"C200\" \"=1\")\n"),
        );
        let c8 = load(&eight).expect("a (spec 8) sheet named Format loads");
        assert!(!c8.describe().contains("(device \"Format\""));
        let refused = c8
            .file_text()
            .expect_err("a (spec 8) cartridge says no file");
        assert_eq!(refused.id, "cart-format-invalid");
        assert!(
            refused
                .text
                .starts_with("The cartridge is written to (spec 8), which says no file's lines."),
            "{}",
            refused.text
        );
        assert_eq!(
            Cartridge::opened(&eight, "A=1\n")
                .expect_err("nor reads one")
                .refusal
                .id,
            "cart-format-invalid"
        );
        // And a (spec 9) cartridge with no Format sheet says none either.
        let bare = load(&pairs(9, "")).expect("loads");
        assert!(bare
            .file_text()
            .expect_err("no Format sheet")
            .text
            .starts_with("The cartridge holds no Format sheet"));
        assert!(Cartridge::opened(&pairs(9, ""), "A=1\n")
            .expect_err("no Format sheet")
            .refusal
            .text
            .starts_with("The cartridge says no file's lines"));
        // A cell outside the layout, as any device's.
        let past = load(&pairs(
            9,
            &format!("{PAIRS_FORMAT}(cell \"Format\" \"C6\" 1)\n"),
        ))
        .expect_err("a cell past the Format sheet's layout");
        assert_eq!(past.refusal.id, "cart-device-cell-outside");
        assert!(
            past.refusal.text.contains("Format!A1:B105"),
            "{}",
            past.refusal.text
        );
        // A defect at the load, by its cell, at its row's line.
        for (was, with, why) in [
            (
                "\"{A:word}={B:whole|rest}\"",
                "\"{A:wrod}={B:rest}\"",
                "The Format sheet's B6, \"{A:wrod}={B:rest}\", holds the hole {A:wrod}, which names the kind \"wrod\"",
            ),
            (
                "(cell \"Format\" \"B6\" \"{A:word}={B:whole|rest}\")",
                "(formula \"Format\" \"B6\" \"=A6\")",
                "The Format sheet's B6 holds a formula",
            ),
            (
                "(cell \"Format\" \"A6\" \"Pairs\")",
                "(cell \"Format\" \"A6\" \"Nowhere\")",
                "The Format sheet's A6 names \"Nowhere\", a sheet the cartridge does not hold",
            ),
            (
                "(cell \"Format\" \"A6\" \"Pairs\")",
                "(cell \"Format\" \"A6\" \"Clock\")",
                "The Format sheet's A6 names \"Clock\", a device sheet",
            ),
            (
                "(cell \"Format\" \"B1\" \".env\")",
                "(cell \"Format\" \"B1\" \"env\")",
                "The Format sheet's B1 holds \"env\", where the file's type belongs",
            ),
            (
                "(cell \"Format\" \"B3\" 2)",
                "(cell \"Format\" \"B3\" 0)",
                "The Format sheet's B3 holds 0, where the row a sheet's first line stands on belongs",
            ),
        ] {
            let text = pairs(9, &PAIRS_FORMAT.replacen(was, with, 1));
            let at = text
                .lines()
                .position(|l| l.contains(with))
                .expect("the row is written")
                + 1;
            let r = load(&text).expect_err(why);
            assert_eq!(r.refusal.id, "cart-format-invalid", "{why}");
            assert_eq!(r.line as usize, at, "{why}: its row's line");
            assert!(r.refusal.text.starts_with(why), "{}", r.refusal.text);
            assert!(
                r.refusal.text.ends_with("(docs/SPEC.md section 3.11)."),
                "{}",
                r.refusal.text
            );
        }
        // A formula is no line: refused at a write too. A value is written, and a
        // wrong one is refused when the lines are next read.
        let formula = c
            .write("(formula \"Format\" \"B6\" \"=A6\")")
            .expect_err("a formula into the Format sheet");
        assert_eq!(formula.refusal.id, "cart-format-invalid");
        assert!(
            formula
                .refusal
                .text
                .starts_with("A formula cannot go into Format!B6"),
            "{}",
            formula.refusal.text
        );
        assert_eq!(c.write("(cell \"Format\" \"B6\" \"{A:word\")"), Ok(1));
        let refused = c.file_text().expect_err("a hole not closed");
        assert_eq!(refused.id, "cart-format-invalid");
        assert!(
            refused
                .text
                .starts_with("The Format sheet's B6, \"{A:word\", holds a hole that is not closed"),
            "{}",
            refused.text
        );
    }

    /// A file opened (`CART.16`'s second slice): the cartridge's text with the
    /// file's lines in the place of the cells its sheets held in the lines'
    /// columns, the sheet's other cells as its rows wrote them; a cartridge's
    /// text, at frame 0, whose grid says the file back byte for byte, its line
    /// ends kept; a person's edit its line; a line no template reads refused by
    /// its number; and a second file opened over the first replaces it.
    #[test]
    fn a_file_opened_is_the_cartridge_with_the_file_s_rows() {
        let rows = format!(
            "{PAIRS_FORMAT}(cell \"Pairs\" \"A2\" \"old\")\n(cell \"Pairs\" \"B2\" \"was\")\n(cell \"Pairs\" \"A5:B6\" \"older\")\n(formula \"Pairs\" \"C2:C4\" \"=LEN(B2)\")\n(cell \"Pairs\" \"D5\" \"the sheet's own\")\n"
        );
        let cart = pairs(9, &rows);
        let file = "# settings\r\nPORT=8080\r\nNAME=a b\r\n";
        let opened = Cartridge::opened(&cart, file).expect("the file is read");
        let mut c = Cartridge::load(&opened, "settings.env", opened.len()).expect("it loads");
        assert_eq!(c.machine().frame(), 0, "a cartridge at frame 0");
        let record = record_of(&c, "Pairs");
        for row in [
            "(cell \"Pairs\" \"A1\" \"Key\")\n",
            "(cell \"Pairs\" \"A2\" \"# settings\")\n",
            "(cell \"Pairs\" \"A3\" \"PORT\")\n",
            "(cell \"Pairs\" \"B3\" 8080)\n",
            "(cell \"Pairs\" \"A4\" \"NAME\")\n",
            "(cell \"Pairs\" \"B4\" \"a b\")\n",
            "(cell \"Pairs\" \"D5\" \"the sheet's own\")\n",
        ] {
            assert!(record.contains(row), "{row}: {record}");
        }
        for gone in [
            "\"old\"",
            "\"was\"",
            "\"older\"",
            "\"B2\"",
            "\"A5\"",
            "\"B6\"",
        ] {
            assert!(!record.contains(gone), "{gone}: {record}");
        }
        assert!(
            record_of(&c, "Format").contains("(cell \"Format\" \"B4\" \"CRLF\")\n"),
            "the file's line end is the Format sheet's"
        );
        assert_eq!(c.file_text().as_deref(), Ok(file), "the file comes back");
        // The sheet's own formula stands beside the file's rows, and computes over them.
        c.step(0);
        assert!(record_of(&c, "Pairs").contains("(value \"Pairs\" \"C3\" 4)\n"));
        // A person's edit is its line, and a row added is a line added.
        assert_eq!(
            c.write("(cell \"Pairs\" \"B3\" 9090)\n(cell \"Pairs\" \"A6\" \"LAST\")"),
            Ok(2)
        );
        c.step(0);
        assert_eq!(
            c.file_text().as_deref(),
            Ok("# settings\r\nPORT=9090\r\nNAME=a b\r\n\r\nLAST=\r\n")
        );
        // A row no line says is refused by its cell, and nothing is written.
        assert_eq!(c.write("(cell \"Pairs\" \"A6\" \"TWO WORDS\")"), Ok(1));
        c.step(0);
        let unwritten = c.file_text().expect_err("a word with a space");
        assert_eq!(unwritten.id, "cart-file-unwritten");
        assert!(
            unwritten.text.starts_with(
                "The file was not written: Pairs!A6 holds \"TWO WORDS\", which is not a word"
            ),
            "{}",
            unwritten.text
        );
        // A line no template reads: refused by its number, the record's line the file's.
        let unread = Cartridge::opened(&cart, "PORT=1\n\nno equals sign\n").expect_err("a line");
        assert_eq!(
            (unread.refusal.id.as_str(), unread.line),
            ("cart-file-unread", 3)
        );
        assert!(
            unread
                .refusal
                .text
                .starts_with("The file was not read: line 3 is no line the Format sheet says"),
            "{}",
            unread.refusal.text
        );
        // A second file opened over the first replaces it, its line end with it.
        let second = Cartridge::opened(&opened, "ONLY=1\n").expect("a second file");
        let c2 = Cartridge::load(&second, "only.env", second.len()).expect("it loads");
        let record = record_of(&c2, "Pairs");
        assert!(
            record.contains("(cell \"Pairs\" \"A2\" \"ONLY\")\n"),
            "{record}"
        );
        assert!(
            !record.contains("PORT") && !record.contains("NAME"),
            "{record}"
        );
        assert!(record_of(&c2, "Format").contains("(cell \"Format\" \"B4\" \"LF\")\n"));
        assert_eq!(c2.file_text().as_deref(), Ok("ONLY=1\n"));
    }

    // ---- CART.5: Fragments, a generative piece patched from a rack of modules ----

    use crate::fragments as fr;

    /// Fragments (CART.5): the patch, its modules' tabs and its Roll, read
    /// from the repository at run time.
    fn fragments() -> Option<String> {
        crate::repository::read("fragments/fragments.vla")
    }

    /// A number as a record spells it, the shortest that reads back to the
    /// same bits, or NaN for a cell that holds none.
    fn spelled_number(v: Option<&String>) -> f64 {
        v.and_then(|t| t.parse::<f64>().ok()).unwrap_or(f64::NAN)
    }

    /// A lane's cell of the MIDI port's two sheets held to the hand: a number
    /// to the bit, or nothing, an empty cell or the empty text a formula gives.
    fn lane_holds(frame: u32, cell: &str, got: Option<&String>, want: Option<f64>) {
        match want {
            Some(n) => {
                let g = spelled_number(got);
                assert!(g == n, "frame {frame}: {cell} is {g}, and the rack's {n}");
            }
            None => assert!(
                got.is_none_or(String::is_empty),
                "frame {frame}: {cell} is {got:?}, and the rack's is empty"
            ),
        }
    }

    /// One frame of Fragments held to the rack by hand: every row of the
    /// Patch sheet the rack computes, a value to the bit, the voices' waves and
    /// the filters' modes; the Audio sheet's four voices; the MIDI port's
    /// lanes, the keyboard's seven of the MidiIn sheet, each its kind, its
    /// channel and its number, and the instruments' eight of the MidiOut
    /// sheet, each with its value; and, when asked, every cell of the Roll.
    fn fragments_holds(c: &Cartridge, rack: &fr::Rack, roll: bool) {
        let frame = rack.frame;
        let patch = record_cells(c, "values", "Patch", &format!("B1:B{}", fr::PATCH_ROWS - 1));
        for (row, want) in rack.patch_rows() {
            let got = spelled_number(patch.get(&format!("B{row}")));
            assert!(
                got == want,
                "frame {frame}: Patch!B{row} is {got}, and the rack's {want}"
            );
        }
        for (f, mode) in rack.modes.iter().enumerate() {
            let row = fr::FILTERS + 1 + 3 * f;
            assert_eq!(
                patch.get(&format!("B{row}")).map(String::as_str),
                Some(mode.as_str()),
                "frame {frame}: Patch!B{row}, filter {}'s mode",
                f + 1
            );
        }
        let audio = record_cells(c, "values", "Audio", "B2:D5");
        for (v, (wave, note, level)) in rack.voice_rows().iter().enumerate() {
            let row = v + 2;
            let wave_row = fr::VOICES + 2 + 5 * v;
            assert_eq!(
                patch.get(&format!("B{wave_row}")).map(String::as_str),
                Some(wave.as_str()),
                "frame {frame}: Patch!B{wave_row}, voice {}'s wave",
                v + 1
            );
            assert_eq!(
                audio.get(&format!("B{row}")).map(String::as_str),
                Some(wave.as_str()),
                "frame {frame}: Audio!B{row}"
            );
            let (n, l) = (
                spelled_number(audio.get(&format!("C{row}"))),
                spelled_number(audio.get(&format!("D{row}"))),
            );
            assert!(
                n == *note && l == *level,
                "frame {frame}: Audio!C{row}:D{row} is {n} and {l}, and the rack's {note} and {level}"
            );
        }
        let heard = record_cells(c, "values", "MidiIn", "A2:C8");
        for (r, (kind, channel, number)) in rack.midi_in_rows().iter().enumerate() {
            let row = r + 2;
            assert_eq!(
                heard.get(&format!("A{row}")).map(String::as_str),
                Some(*kind),
                "frame {frame}: MidiIn!A{row}"
            );
            lane_holds(
                frame,
                &format!("MidiIn!B{row}"),
                heard.get(&format!("B{row}")),
                *channel,
            );
            lane_holds(
                frame,
                &format!("MidiIn!C{row}"),
                heard.get(&format!("C{row}")),
                *number,
            );
        }
        let sent = record_cells(c, "values", "MidiOut", "A2:D9");
        for (r, (kind, channel, number, value)) in rack.midi_out_rows().iter().enumerate() {
            let row = r + 2;
            assert_eq!(
                sent.get(&format!("A{row}")).map(String::as_str),
                Some(*kind),
                "frame {frame}: MidiOut!A{row}"
            );
            lane_holds(
                frame,
                &format!("MidiOut!B{row}"),
                sent.get(&format!("B{row}")),
                Some(*channel),
            );
            lane_holds(
                frame,
                &format!("MidiOut!C{row}"),
                sent.get(&format!("C{row}")),
                Some(*number),
            );
            lane_holds(
                frame,
                &format!("MidiOut!D{row}"),
                sent.get(&format!("D{row}")),
                *value,
            );
        }
        if roll {
            let cells = record_cells(c, "values", "Roll", "B3:BM62");
            for (r, line) in rack.roll.iter().enumerate() {
                for (s, &want) in line.iter().enumerate() {
                    let addr = address((r + fr::ROLL_TOP) as u32, (s + 2) as u32);
                    let got = spelled_number(cells.get(&addr));
                    assert!(
                        got == f64::from(want),
                        "frame {frame}: Roll!{addr} is {got}, and the rack's {want}"
                    );
                }
            }
        }
    }

    /// Fragments played over a cartridge's text for a number of frames, the
    /// host's seed written at the load, what a person types written before its
    /// frame into the cartridge and the rack alike, as the rows the page
    /// writes, and every frame held to the rack by hand, the Roll whole at
    /// every so many frames and at the last.
    fn fragments_session(
        text: &str,
        seed: u64,
        frames: u32,
        typed: &[(u32, &str)],
        roll_every: u32,
    ) -> fr::Rack {
        let mut c = Cartridge::load(text, "fragments.vla", text.len()).expect("Fragments loads");
        assert_eq!(
            c.write(&format!("(cell \"Clock\" \"B3\" {seed})")),
            Ok(1),
            "the host's seed"
        );
        let mut rack = fr::Rack::load(seed);
        for frame in 1..=frames {
            for (_, row) in typed.iter().filter(|(f, _)| *f == frame) {
                c.write(row)
                    .unwrap_or_else(|e| panic!("frame {frame}: {row}: {e:?}"));
                rack.write(&read_forms(row).expect("a row reads"));
            }
            assert!(c.step(0).done, "frame {frame} completes");
            rack.step();
            fragments_holds(&c, &rack, frame % roll_every == 0 || frame == frames);
        }
        rack
    }

    /// Fragments' beat (`IDE.1`'s first slice, the rack's `bar-ends` handed to
    /// the kit's `beat`): the Clock's fourth row is true at the frame before
    /// each downbeat of the master clock and at no other, so that a change of
    /// the patch written at the frame after a beat is heard from the top of a
    /// bar; at the tempo as patched, at a quicker one typed, and in bars of
    /// seven steps. The rule is said a second way here, by the hand's downbeat
    /// a frame later, and the label is the engine's.
    #[test]
    fn fragments_marks_the_frame_before_each_downbeat() {
        let Some(text) = fragments() else {
            return;
        };
        let mut c = Cartridge::load(&text, "fragments.vla", text.len()).expect("Fragments loads");
        assert_eq!(
            cell_text(&c, "Clock", "A4"),
            "(cell \"Clock\" \"A4\" \"beat\")"
        );
        assert_eq!(c.write("(cell \"Clock\" \"B3\" 12345)"), Ok(1));
        let mut rack = fr::Rack::load(12345);
        // Each knob typed at a frame in the middle of a step, where no bar ends.
        let typed = [
            (100, "(cell \"Tempo\" \"B4\" 5)"),
            (203, "(cell \"Tempo\" \"B5\" 7)"),
        ];
        let (mut marked, mut beats, mut downbeats) = (None, 0, Vec::new());
        for frame in 1..=1200_u32 {
            for (_, row) in typed.iter().filter(|(f, _)| *f == frame) {
                c.write(row)
                    .unwrap_or_else(|e| panic!("frame {frame}: {row}: {e:?}"));
                rack.write(&read_forms(row).expect("a row reads"));
            }
            assert!(c.step(0).done, "frame {frame} completes");
            rack.step();
            let down = rack.get("downbeat") == 1.0;
            if let Some(was) = marked {
                assert_eq!(
                    was,
                    down,
                    "frame {frame}: the beat at the frame before is {was}, and the downbeat here {down}"
                );
            }
            if down {
                downbeats.push(frame);
            }
            let cells = record_cells(&c, "values", "Clock", "B4");
            let now = match cells.get("B4").map(String::as_str) {
                Some("true") => true,
                Some("false") => false,
                other => panic!("frame {frame}: Clock!B4 is {other:?}, where true or false"),
            };
            beats += u32::from(now);
            marked = Some(now);
        }
        // The first bar ends early, its last steps at the quicker tempo; then
        // bars of 80 frames, and of 35 once a bar is seven steps: a beat before
        // every downbeat but the first, which no frame comes before.
        assert_eq!(downbeats[..5], [1, 125, 205, 240, 275], "{downbeats:?}");
        assert_eq!(
            (beats, downbeats.len()),
            (30, 31),
            "the beats and the downbeats of 1,200 frames"
        );
    }

    /// A patch of two modules, the rack's clock at four frames a step and a
    /// module of the patch's own, said in the patch as its rows (the rack's
    /// `module`): a divider, a pulse out at every third pulse in.
    const DIVIDER: &str = r#"(cartridge "divider"
    (spec 12)
    (title "Divider")
    (rate 60)
    (screen grid 8 8)
    (seed 1)
    (bound "Tempo" "Divider" "Patch")
    (read "Patch"))

(include "../common.vla")
(include "../modular.vla")

(sheets "Tempo" "Divider" "Patch")
(parameter rack-zoom 1)
(rack-looks)

(clock (tab "Tempo") (block 1) (pulse-jack pulse) (step-jack step) (steps-jack steps) (downbeat-jack downbeat) (bars-jack bars) (frames-a-step 4))

(module "Divider" 13 "Divider" "A pulse out at every so many pulses in."
    (knob every "every" (whole 1 64 3) 3 "1 to 64: a pulse out at every so many in")
    (knob pulse-in "pulse in" trigger (cable pulse) "a trigger: a pulse in at each 1")
    (keep counted "pulses counted" count
        (if (the-start) 0 (if (= pulse-in 1) (if (>= (+ (was counted) 1) every) 0 (+ (was counted) 1)) (was counted))))
    (jack divided "a pulse out" count "1 at every so many pulses in, else 0"
        (if (and (= pulse-in 1) (= counted 0)) 1 0)))
"#;

    /// A module said as its rows (CART.5, the `module` form): a module of a
    /// patch's own plays. The patch names no row of the Patch sheet and no
    /// cell of its tab but the block's first: the rack lays the panel out, the
    /// knobs from line 4 and the jack under them, and wires each word to its
    /// row, `(was counted)` to the row as the frame before left it. The rule
    /// is said a second way here, by counting the clock's pulses. A knob is
    /// held inside its bounds and takes its usual value for a word; a word
    /// that is no row's and a row of no kind are each refused by name.
    #[test]
    fn a_module_of_a_patch_s_own_plays() {
        let (Some(kit), Some(rack)) = (
            crate::repository::read("common.vla"),
            crate::repository::read("modular.vla"),
        ) else {
            return;
        };
        let files = [
            ("cartridges/common.vla".to_string(), kit),
            ("cartridges/modular.vla".to_string(), rack),
        ];
        let path = "cartridges/divider/divider.source.vla";
        let built = crate::pass::expand(DIVIDER, path, &files)
            .unwrap_or_else(|r| panic!("the patch: line {} {}", r.line, r.refusal.text));
        let mut c =
            Cartridge::load(&built.text, "divider.vla", built.text.len()).expect("the patch loads");
        // The panel: a knob a line from 4, its label, its cell and what it
        // takes; the jacks under them, a line each.
        for (addr, want) in [
            ("A1", "(cell \"Divider\" \"A1\" \"Divider\")"),
            ("A4", "(cell \"Divider\" \"A4\" \"every\")"),
            ("B4", "(cell \"Divider\" \"B4\" 3)"),
            ("A5", "(cell \"Divider\" \"A5\" \"pulse in\")"),
            ("A7", "(cell \"Divider\" \"A7\" \"jacks\")"),
            ("B8", "(cell \"Divider\" \"B8\" \"divided\")"),
            (
                "C8",
                "(cell \"Divider\" \"C8\" \"1 at every so many pulses in, else 0\")",
            ),
        ] {
            assert_eq!(cell_text(&c, "Divider", addr), want, "Divider!{addr}");
        }
        // The block: its title at the row the patch gives, then a row a row
        // of the module, a jack's name beside its value.
        for (addr, want) in [
            ("A13", "(cell \"Patch\" \"A13\" \"Divider\")"),
            ("A14", "(cell \"Patch\" \"A14\" \"every\")"),
            ("A15", "(cell \"Patch\" \"A15\" \"pulse in\")"),
            ("A16", "(cell \"Patch\" \"A16\" \"pulses counted\")"),
            ("A17", "(cell \"Patch\" \"A17\" \"a pulse out\")"),
            ("C17", "(cell \"Patch\" \"C17\" \"divided\")"),
        ] {
            assert_eq!(cell_text(&c, "Patch", addr), want, "Patch!{addr}");
        }
        // 120 frames: the clock's pulse, its block's fourth row, counted here,
        // and the divider's jack beside it.
        let (mut pulses, mut outs) = (0_u32, Vec::new());
        for frame in 1..=120_u32 {
            assert!(c.step(0).done, "frame {frame} completes");
            let pulse = number_at(&c, "Patch", 5, 2) == 1.0;
            let out = number_at(&c, "Patch", 17, 2) == 1.0;
            assert_eq!(
                out,
                pulse && pulses % 3 == 0,
                "frame {frame}: {pulses} pulses before it, a pulse {pulse}, the divider's {out}"
            );
            pulses += u32::from(pulse);
            if out {
                outs.push(frame);
            }
        }
        assert_eq!(pulses, 30, "a pulse every four frames");
        assert_eq!(
            outs,
            [1, 13, 25, 37, 49, 61, 73, 85, 97, 109],
            "a pulse out at every third"
        );
        // The knob as its circuit reads it: held inside its bounds, a whole
        // number, and its usual value where its cell holds a word.
        for (typed, read) in [("1000", 64.0), ("0", 1.0), ("2.9", 2.0), ("\"often\"", 3.0)] {
            c.write(&format!("(cell \"Divider\" \"B4\" {typed})"))
                .unwrap_or_else(|e| panic!("{typed}: {e:?}"));
            assert!(c.step(0).done, "the frame after {typed}");
            assert_eq!(number_at(&c, "Patch", 14, 2), read, "every, typed {typed}");
        }
        // A word under (was ...) that is no row's is refused by the word, at
        // the module's line; and a row of no kind is a form no load takes.
        let slip = DIVIDER.replace("(was counted))))", "(was conted))))");
        assert_ne!(slip, DIVIDER);
        let r = crate::pass::expand(&slip, path, &files).expect_err("a word that is no row's");
        assert_eq!(
            (r.refusal.id.as_str(), r.line),
            ("vla-reference-expected", 19)
        );
        assert!(r.refusal.text.contains("'conted'"), "{}", r.refusal.text);
        let slip = DIVIDER.replace("(keep counted", "(kep counted");
        assert_ne!(slip, DIVIDER);
        let built = crate::pass::expand(&slip, path, &files).expect("a row of no kind expands");
        let r = Cartridge::load(&built.text, "divider.vla", built.text.len())
            .expect_err("and no load takes it");
        assert_eq!(r.refusal.id, "grid-row-unknown");
        assert!(
            r.refusal
                .text
                .contains("a-row-of-a-module-is-a-knob-a-keep-or-a-jack"),
            "{}",
            r.refusal.text
        );
    }

    /// Two minutes of Fragments as patched, and a person at the knobs, every
    /// frame held to the rack by hand: a cable typed into the bells' level,
    /// the tempo quickened, the chords transposed and then two of them alone
    /// in use, a chance raised in the tracker, the drone's wave changed and
    /// then given a word that is no wave, the loop locked, the weather's speed
    /// typed past its bound and then patched from an oscillator the frame
    /// reaches after it, a word typed into a number's knob, a cable into a
    /// decay, a pasted row of levels, an emptied cell, and the master turned
    /// down; and at the modules of sound (the third slice), a filter's mode
    /// typed with capitals, a cable into the bells' echo, the space's size typed
    /// past its bound, a word that is no mode, and a word in the echo's time;
    /// and at the form (the fourth slice), a glide of five seconds, a mark past
    /// its bound and a word in a mark, two sections in use and the opening a bar.
    /// Every voice sounds, and the Roll draws each of them.
    #[test]
    fn a_performance_of_fragments_holds_every_frame_to_the_rack_by_hand() {
        let Some(text) = fragments() else {
            return;
        };
        let c = Cartridge::load(&text, "fragments.vla", text.len()).expect("Fragments loads");
        assert_eq!(c.row(1), "(cartridge 1 \"Fragments\" grid 64 48 60)");
        let typed = [
            (1500, "(formula \"Voices\" \"D7\" \"=0.7*env_3\")"),
            (2000, "(cell \"Tempo\" \"B4\" 6)"),
            (2400, "(cell \"Scenes\" \"B6\" 5)"),
            (2500, "(cell \"Harmony\" \"B6\" -3)"),
            (3000, "(cell \"Steps\" \"F11\" 100)"),
            (3500, "(cell \"Voices\" \"B5\" \"triangle\")"),
            (3600, "(cell \"Voices\" \"B5\" \"sinus\")"),
            (4000, "(cell \"Random\" \"B5\" 0)"),
            (4400, "(cell \"Scenes\" \"C10\" 3)"),
            (4500, "(cell \"Chaos\" \"B4\" 5)"),
            (4600, "(cell \"Scenes\" \"D10\" \"bright\")"),
            (4800, "(formula \"Chaos\" \"B4\" \"=0.001+0.003*lfo_4\")"),
            (5000, "(cell \"LFOs\" \"C5\" \"fast\")"),
            (5500, "(formula \"Envelopes\" \"D7\" \"=MAX(0.5,2*lfo_1)\")"),
            (5600, "(cell \"Scenes\" \"B5\" 2)"),
            (5800, "(cell \"LFOs\" \"B7:E7\" 0.2)"),
            (5900, "(empty \"Envelopes\" \"E6\")"),
            (6000, "(cell \"Harmony\" \"B5\" 2)"),
            (6200, "(cell \"Filters\" \"C5\" \"Bandpass\")"),
            (6300, "(formula \"Mixer\" \"D7\" \"=0.9*env_3\")"),
            (6400, "(cell \"Space\" \"B4\" 3)"),
            (6500, "(cell \"Voices\" \"B10\" 0.5)"),
            (6600, "(cell \"Filters\" \"E5\" \"hipass\")"),
            (6700, "(cell \"Echo\" \"B4\" \"slow\")"),
            (6900, "(cell \"Scenes\" \"B9\" 1)"),
        ];
        let rack = fragments_session(&text, 12345, 7200, &typed, 97);
        assert_eq!(rack.waves[0], "sine", "a word that is no wave plays a sine");
        assert_eq!(
            [rack.modes[1].as_str(), rack.modes[3].as_str()],
            ["bandpass", "lowpass"],
            "a mode typed with capitals, and a word that is no mode a lowpass"
        );
        assert_eq!(
            rack.now[fr::SPACE + 1],
            2.0,
            "the space's size held at its bound"
        );
        assert_eq!(
            rack.now[fr::ECHO + 1],
            0.45,
            "a word in the echo's time, its fallback"
        );
        assert_eq!(
            rack.now[fr::MIXER + 1 + 4 * 2 + 2],
            0.9 * rack.get("env_3"),
            "the bells' echo patched from their envelope"
        );
        assert_eq!(
            (rack.now[fr::SCENES + 2], rack.now[fr::SCENES + 3]),
            (2.0, 300.0),
            "two sections in use, and a glide of five seconds"
        );
        assert_eq!(
            rack.now[fr::LFOS + 8],
            10.0,
            "a word in a number's knob, its fallback"
        );
        assert_eq!(
            rack.now[fr::CHAOS + 1],
            0.001 + 0.003 * rack.get("lfo_4"),
            "the weather's speed patched from the fourth oscillator"
        );
        let mut drawn = [0usize; 4];
        for row in &rack.roll {
            for &code in row {
                if code > 0 {
                    drawn[code as usize / 10 - 1] += 1;
                }
            }
        }
        assert!(
            drawn.iter().all(|&n| n > 0),
            "the Roll draws every voice: {drawn:?}"
        );
    }

    /// The MIDI port's two modules (`CART.5`'s fifth slice, version 14): what a
    /// keyboard says, written into the MidiIn sheet's lanes as the host writes
    /// it, moves the piece, and the four voices go out as the MidiOut sheet's
    /// lanes, every frame held to the rack by hand. A key struck transposes
    /// the chords by its distance from the middle key, is a gate while it is
    /// held and a trigger at its frame, and stays the key once let go; a key
    /// changed while another is held is struck too; the wheel opens the
    /// filters; the bend is semitones by its range. Out, the drone's gate is
    /// held, so its note is on from the first frame and its key moves with the
    /// root and the transposition with never a frame off, a tie; the bells are
    /// struck at their gate for their hold, a gate that opens while a note
    /// sounds letting it go for one frame, which a thick tracker and a hold of
    /// two seconds bring about; and a controller is sent only where
    /// its level holds a number. A channel typed past its bound is held there,
    /// a word in a hold is the module's half second, and the key's cell emptied
    /// is the middle key again, a key struck where one is held.
    #[test]
    fn a_keyboard_moves_the_piece_and_the_instruments_play_it() {
        let Some(text) = fragments() else {
            return;
        };
        let typed = [
            (
                200,
                "(cell \"MidiIn\" \"D2\" 67)\n(cell \"MidiIn\" \"D3\" 100)",
            ),
            (230, "(cell \"MidiIn\" \"D3\" 0)"),
            (400, "(cell \"MidiIn\" \"D5\" 127)"),
            (500, "(cell \"MidiIn\" \"D4\" -8192)"),
            (
                600,
                "(cell \"MidiIn\" \"D2\" 48)\n(cell \"MidiIn\" \"D3\" 64)",
            ),
            (601, "(cell \"MidiIn\" \"D2\" 50)"),
            (700, "(cell \"Keyboard\" \"B5\" 48)"),
            (800, "(cell \"Keyboard\" \"B4\" 3)"),
            (900, "(cell \"Instruments\" \"D7\" 1)"),
            (1000, "(formula \"Instruments\" \"D7\" \"=gate_3\")"),
            (1100, "(cell \"Instruments\" \"E11\" 0.5)"),
            (1200, "(cell \"Instruments\" \"B5\" 20)"),
            (1300, "(cell \"Instruments\" \"C8\" \"long\")"),
            (1400, "(empty \"MidiIn\" \"D2\")"),
            (
                1500,
                "(cell \"Steps\" \"B4\" 4)\n(cell \"Instruments\" \"D8\" 2)",
            ),
        ];
        let mut c = Cartridge::load(&text, "fragments.vla", text.len()).expect("Fragments loads");
        assert_eq!(
            c.write("(cell \"Clock\" \"B3\" 12345)"),
            Ok(1),
            "the host's seed"
        );
        let mut rack = fr::Rack::load(12345);
        // What each frame leaves: the keyboard's jacks, and each instrument's note.
        let (mut struck, mut held, mut offsets) = (Vec::new(), 0u32, Vec::new());
        let mut notes: Vec<[(f64, f64); 4]> = Vec::new();
        let mut cutoff = 0.0;
        for frame in 1..=2100_u32 {
            for (_, row) in typed.iter().filter(|(f, _)| *f == frame) {
                assert!(c.write(row).is_ok(), "frame {frame}: {row}");
                rack.write(&read_forms(row).expect("a row reads"));
            }
            assert!(c.step(0).done, "frame {frame} completes");
            rack.step();
            fragments_holds(&c, &rack, false);
            if rack.get("key_trigger") == 1.0 {
                struck.push(frame);
            }
            held += u32::from(rack.get("key_gate") == 1.0);
            offsets.push(rack.get("key_offset"));
            let out = rack.midi_out_rows();
            notes.push(std::array::from_fn(|i| {
                (out[2 * i].2, out[2 * i].3.expect("a note's value"))
            }));
            match frame {
                199 => assert_eq!(
                    (
                        rack.get("key_note"),
                        rack.get("key_offset"),
                        rack.get("tone_1")
                    ),
                    (60.0, 0.0, 57.0),
                    "no key yet: the middle key, and the piece as written"
                ),
                200 => assert_eq!(
                    (
                        rack.get("key_note"),
                        rack.get("key_offset"),
                        rack.get("tone_1")
                    ),
                    (67.0, 7.0, 64.0),
                    "G4 struck: the chords a fifth up at its frame"
                ),
                210 => assert_eq!(rack.get("key_velocity"), 100.0 / 127.0),
                231 => assert_eq!(
                    (rack.get("key_gate"), rack.get("key_note")),
                    (0.0, 67.0),
                    "let go: the key stays"
                ),
                399 => cutoff = rack.now[fr::FILTERS + 2],
                400 => {
                    let opened = rack.now[fr::FILTERS + 2] - cutoff;
                    assert_eq!(rack.get("knob_1"), 1.0, "the wheel up");
                    assert!(
                        (23.0..25.0).contains(&opened),
                        "the wheel opens the drone's filter two octaves: {opened}"
                    );
                }
                500 => assert_eq!(rack.get("key_bend"), -2.0, "the bend down, its range"),
                700 => assert_eq!(
                    (rack.get("key_note"), rack.get("key_offset")),
                    (50.0, 2.0),
                    "the middle key moved to 48"
                ),
                800 => assert_eq!(
                    rack.midi_in_rows()[0].1,
                    Some(3.0),
                    "the lanes hear channel 3"
                ),
                1100 => assert_eq!(
                    out[7],
                    ("control", 4.0, 1.0, Some(64.0)),
                    "a level typed: the controller's value"
                ),
                1200 => assert_eq!(out[0].1, 16.0, "a channel past its bound"),
                1300 => assert_eq!(
                    rack.now[fr::INSTRUMENTS + 1 + 11 + 3],
                    30.0,
                    "a word in a hold"
                ),
                1400 => assert_eq!(
                    (rack.get("key_note"), rack.get("key_offset")),
                    (48.0, 0.0),
                    "the key's cell emptied: the middle key"
                ),
                _ => {}
            }
        }
        assert_eq!(
            struck,
            [200, 600, 601, 1400],
            "a key struck, a key changed while one is held, and the key's cell emptied under a held key"
        );
        assert_eq!(
            held,
            30 + 1501,
            "a gate while a key is held: frames 200 to 229, and from 600"
        );
        // The drone: on at every frame, its key the root an octave down and the
        // transposition, moved with never a frame off.
        assert!(
            notes.iter().all(|n| n[0].1 == 76.0),
            "the drone's note never lets go"
        );
        assert_eq!(
            (notes[0][0].0, notes[198][0].0, notes[199][0].0),
            (45.0, 45.0, 52.0)
        );
        let keys: std::collections::BTreeSet<u64> = notes.iter().map(|n| n[0].0 as u64).collect();
        assert!(
            keys.len() >= 4,
            "the drone's key moves with the chords and the keys: {keys:?}"
        );
        // The bells: a note at each gate; one that opens while a note sounds lets
        // it go for one frame; and while the gate was held, 900 to 999, one note.
        let bells: Vec<f64> = notes.iter().map(|n| n[2].1).collect();
        let (mut begun, mut let_go) = (0, 0);
        for f in 1..bells.len() {
            begun += u32::from(bells[f] > 0.0 && bells[f - 1] == 0.0);
            let_go += u32::from(
                f + 1 < bells.len() && bells[f] == 0.0 && bells[f - 1] > 0.0 && bells[f + 1] > 0.0,
            );
        }
        assert!(
            begun >= 10 && let_go >= 3,
            "the bells: {begun} notes, {let_go} struck while sounding"
        );
        assert!(
            bells[899..999].iter().all(|&v| v > 0.0),
            "a held gate holds its note"
        );
        // The pad and the plucks sound too, and a pluck is a quarter of a second.
        assert!(notes.iter().any(|n| n[1].1 > 0.0) && notes.iter().any(|n| n[3].1 > 0.0));
        let plucks: Vec<f64> = notes.iter().map(|n| n[3].1).collect();
        let longest = plucks
            .split(|&v| v == 0.0)
            .map(<[f64]>::len)
            .max()
            .unwrap_or(0);
        assert!(
            (1..=15).contains(&longest),
            "a pluck's fifteen frames at the most: {longest}"
        );
        // No offset but the keys': 0, a fifth, and what the second sitting played.
        offsets.dedup();
        assert_eq!(offsets, [0.0, 7.0, -12.0, -10.0, 2.0, 0.0]);
    }

    /// Another seed, another performance, no hand at the knobs: a minute held
    /// frame by frame, its notes not the first seed's.
    #[test]
    fn another_seed_plays_another_performance() {
        let Some(text) = fragments() else {
            return;
        };
        let a = fragments_session(&text, 2_147_483_646, 3600, &[], 211);
        let mut b = fr::Rack::load(12345);
        for _ in 0..3600 {
            b.step();
        }
        assert_ne!(a.roll, b.roll, "two seeds, two performances");
    }

    /// Fragments' replay held by the rack by hand (CART.5's second slice):
    /// each frame's rows written into the rack's knobs as the player writes
    /// them into the cartridge, the frame stepped and held, the Roll whole at
    /// every 64th frame.
    struct FragmentsHand {
        rack: fr::Rack,
        frames: u32,
        turned: u32,
    }

    impl FragmentsHand {
        fn new(seed: u64) -> FragmentsHand {
            FragmentsHand {
                rack: fr::Rack::load(seed),
                frames: 0,
                turned: 0,
            }
        }

        fn holds(&mut self, c: &Cartridge, frame: u32, rows: &[Form]) {
            self.rack.write(rows);
            self.turned += rows
                .iter()
                .filter(|r| match r {
                    Form::List(l) => !matches!(l.items.get(1), Some(Form::Str(s)) if s == "Input"),
                    _ => false,
                })
                .count() as u32;
            self.rack.step();
            assert_eq!(self.rack.frame, frame, "the rack's frame is the replay's");
            fragments_holds(c, &self.rack, frame % 64 == 0);
            self.frames += 1;
        }
    }
}
