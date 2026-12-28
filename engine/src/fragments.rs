//! Fragments by hand (`CART.5`): the patch of `cartridges/fragments/` and the
//! modules of `cartridges/modular.vla` it calls, written again in Rust, frame
//! by frame, so that the engine's tests hold every frame of the cartridge to
//! it: every row of the Patch sheet, the four voices of the Audio sheet, and
//! the Roll. Since the third slice the Patch sheet's blocks of the modules of
//! sound too, the filters, the mixer, the echo and the space, whose rows the
//! Nodes and Cables sheets read (version 12, the patch as a sheet). Since the
//! fifth the MIDI port's two modules: the keyboard, whose rows read what the
//! port wrote in the MidiIn sheet's lanes, a knob's cell as any other, and
//! the four instruments, whose rows the MidiOut sheet's lanes read (version
//! 14).
//!
//! The hand keeps the Patch sheet's column B as the cartridge does, a value a
//! row, and computes each row from this frame's rows and the frame before's.
//! A knob is the cell a person types into, kept as the person left it: a
//! number, a word, or a cable, a formula the hand reads itself, sums,
//! differences, products and quotients of numbers and jacks, a sign, and
//! `MIN`, `MAX` and `ABS` (`Cable`). A module is computed when its first jack
//! is asked for, a cable's or the frame's, so that a cable may read any jack
//! the machine's graph lets it, in any order: the clock, the weather, an
//! oscillator, the tracker, the loop and the noise, the chords, a quantizer,
//! an envelope, a voice. Every operation is the formula's own, in its order,
//! so that the values are the machine's to the last bit: a sum left to
//! right, `MOD` as `n - d * INT(n / d)`, and no `SIN` and no power, which the
//! cartridge never calls. A replay's rows are written into the knobs as the
//! page writes them (`Rack::write`), so the native replay law and the page's
//! twin, `cartridges/fragments/fragments.hand.js`, hold a person's
//! performance frame by frame.

use std::collections::HashMap;

use vla_lang::form::Form;

/// Park and Miller's modulus, 2^31 - 1.
pub const MODULUS: f64 = 2_147_483_647.0;
/// Park and Miller's multiplier.
pub const MULTIPLIER: f64 = 16_807.0;
/// The frames a second the cartridge is written to.
pub const RATE: f64 = 60.0;

/// The first row of each module's block on the Patch sheet, its title's.
pub const TEMPO: usize = 3;
pub const STEPS: usize = 14;
pub const RANDOM: usize = 27;
pub const CHAOS: usize = 63;
pub const LFOS: usize = 75;
pub const HARMONY: usize = 105;
pub const ENVELOPES: usize = 127;
pub const VOICES: usize = 153;
pub const ROLL: usize = 176;
pub const FILTERS: usize = 179;
pub const MIXER: usize = 193;
pub const ECHO: usize = 211;
pub const SPACE: usize = 219;
pub const SCENES: usize = 233;
pub const KEYBOARD: usize = 251;
pub const INSTRUMENTS: usize = 270;
/// One past the Patch sheet's last row.
pub const PATCH_ROWS: usize = 315;
/// The keyboard's four controllers where a knob's cell holds no number: the
/// wheel, and by custom the brightness, the resonance and the volume.
pub const CONTROLLERS: [f64; 4] = [1.0, 74.0, 71.0, 7.0];
/// The space's six delays' times at a size of 1, seconds: Schroeder's four and two more.
pub const SPACE_TIMES: [f64; 6] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0473, 0.0531];

/// The Roll's notes: its first row, the highest note's, B6, MIDI 95, and the
/// last, C2's, MIDI 36.
pub const ROLL_TOP: usize = 3;
pub const ROLL_ROWS: usize = 60;
/// The Roll's columns that hold a cell, B to AH: the 32 steps before the one in
/// play, and now, in the middle of the 64 it shows; the 31 after now, AI to BM,
/// hold nothing, the steps to come.
pub const ROLL_STEPS: usize = 33;

/// A module's own number, its dice's first seeded from the Clock's seed times it.
pub const STEPS_DICE: f64 = 2017.0;
pub const RANDOM_DICE: f64 = 7001.0;

/// A cable's formula, read: what a person types into a knob to patch it.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// A number as written.
    Num(f64),
    /// A jack by its name, Excel's defined name, read without case.
    Jack(String),
    /// A sign before a part.
    Neg(Box<Expr>),
    /// A sum, a difference, a product or a quotient, its two parts.
    Bin(char, Box<Expr>, Box<Expr>),
    /// `MIN`, `MAX` or `ABS` of its arguments.
    Call(String, Vec<Expr>),
}

/// A formula's text read as a cable, or what it holds the hand reads not:
/// a reference to a cell, a text, a comparison, a power or another function.
pub fn read_cable(text: &str) -> Result<Expr, String> {
    let body = text
        .strip_prefix('=')
        .ok_or_else(|| format!("{text} is no formula"))?;
    let tokens = tokenize(body)?;
    let mut at = 0;
    let e = sum(&tokens, &mut at)?;
    if at != tokens.len() {
        return Err(format!("{text}: the hand reads no {:?} here", tokens[at]));
    }
    Ok(e)
}

/// A formula's tokens: numbers, names, and the operators and parentheses.
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Name(String),
    Op(char),
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < c.len() {
        let ch = c[i];
        if ch == ' ' {
            i += 1;
        } else if ch.is_ascii_digit()
            || (ch == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            if i < c.len() && (c[i] == 'e' || c[i] == 'E') {
                let mut j = i + 1;
                if j < c.len() && (c[j] == '+' || c[j] == '-') {
                    j += 1;
                }
                if j < c.len() && c[j].is_ascii_digit() {
                    i = j;
                    while i < c.len() && c[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let t: String = c[start..i].iter().collect();
            out.push(Tok::Num(
                t.parse().map_err(|_| format!("{s}: {t} is no number"))?,
            ));
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_' || c[i] == '.') {
                i += 1;
            }
            let t: String = c[start..i].iter().collect();
            if is_cell_address(&t) {
                return Err(format!("{s}: the hand reads no reference to a cell, {t}"));
            }
            out.push(Tok::Name(t));
        } else if "+-*/(),".contains(ch) {
            out.push(Tok::Op(ch));
            i += 1;
        } else {
            return Err(format!("{s}: the hand reads no {ch:?}"));
        }
    }
    Ok(out)
}

/// Whether a word is a cell's address, A1 to XFD1048576, which a name is not.
fn is_cell_address(t: &str) -> bool {
    let letters = t.chars().take_while(char::is_ascii_alphabetic).count();
    let digits = &t[letters..];
    (1..=3).contains(&letters) && !digits.is_empty() && digits.chars().all(|d| d.is_ascii_digit())
}

fn sum(t: &[Tok], at: &mut usize) -> Result<Expr, String> {
    let mut e = product(t, at)?;
    while let Some(Tok::Op(op @ ('+' | '-'))) = t.get(*at) {
        *at += 1;
        e = Expr::Bin(*op, Box::new(e), Box::new(product(t, at)?));
    }
    Ok(e)
}

fn product(t: &[Tok], at: &mut usize) -> Result<Expr, String> {
    let mut e = sign(t, at)?;
    while let Some(Tok::Op(op @ ('*' | '/'))) = t.get(*at) {
        *at += 1;
        e = Expr::Bin(*op, Box::new(e), Box::new(sign(t, at)?));
    }
    Ok(e)
}

fn sign(t: &[Tok], at: &mut usize) -> Result<Expr, String> {
    match t.get(*at) {
        Some(Tok::Op('-')) => {
            *at += 1;
            Ok(Expr::Neg(Box::new(sign(t, at)?)))
        }
        Some(Tok::Op('+')) => {
            *at += 1;
            sign(t, at)
        }
        _ => atom(t, at),
    }
}

fn atom(t: &[Tok], at: &mut usize) -> Result<Expr, String> {
    let tok = t.get(*at).cloned().ok_or("a formula that ends too soon")?;
    *at += 1;
    match tok {
        Tok::Num(n) => Ok(Expr::Num(n)),
        Tok::Op('(') => {
            let e = sum(t, at)?;
            if t.get(*at) != Some(&Tok::Op(')')) {
                return Err("a parenthesis left open".to_string());
            }
            *at += 1;
            Ok(e)
        }
        Tok::Name(name) if t.get(*at) == Some(&Tok::Op('(')) => {
            let f = name.to_ascii_uppercase();
            if !["MIN", "MAX", "ABS"].contains(&f.as_str()) {
                return Err(format!("the hand reads no function {name}"));
            }
            *at += 1;
            let mut args = vec![sum(t, at)?];
            while t.get(*at) == Some(&Tok::Op(',')) {
                *at += 1;
                args.push(sum(t, at)?);
            }
            if t.get(*at) != Some(&Tok::Op(')')) {
                return Err(format!("{name}( left open"));
            }
            *at += 1;
            Ok(Expr::Call(f, args))
        }
        Tok::Name(name) => Ok(Expr::Jack(name.to_ascii_lowercase())),
        Tok::Op(op) => Err(format!("the hand reads no {op:?} here")),
    }
}

/// What a knob's cell holds.
#[derive(Clone, Debug)]
pub enum Value {
    /// A number as typed.
    Number(f64),
    /// A word as typed, a truth value's word among them; the empty text for a
    /// cell emptied.
    Text(String),
    /// A formula: its text, and what the hand read in it.
    Cable(String, Result<Expr, String>),
}

/// The knobs' cells as the patch writes them, `cartridges/fragments/fragments.vla`'s
/// rows into its eight tabs, each an address, a number, a word or a formula.
const PATCH: &[(&str, &str, &str)] = &[
    ("Tempo", "B4", "9"),
    ("Tempo", "B5", "16"),
    ("Steps", "B4", "=2*scene_density*(0.6+0.8*chaos_x)"),
    ("Steps", "B5", "=pulse"),
    ("Steps", "B6", "=step"),
    ("Random", "B4", "8"),
    ("Random", "B5", "=0.02+0.2*lfo_3"),
    ("Random", "B6", "2"),
    ("Random", "B7", "=pulse"),
    ("Random", "B8", "=gate_4"),
    ("Random", "B9", "=gate_2"),
    ("Chaos", "B4", "0.0015"),
    ("Chaos", "B5", "10"),
    ("Chaos", "B6", "28"),
    ("Chaos", "B7", "2.6667"),
    ("LFOs", "B5", "37"),
    ("LFOs", "B6", "'sine"),
    ("LFOs", "B7", "0"),
    ("LFOs", "B8", "1"),
    ("LFOs", "C5", "13"),
    ("LFOs", "C6", "'triangle"),
    ("LFOs", "C7", "0.3"),
    ("LFOs", "C8", "1"),
    ("LFOs", "D5", "61"),
    ("LFOs", "D6", "'sine"),
    ("LFOs", "D7", "0"),
    ("LFOs", "D8", "1"),
    ("LFOs", "E5", "7"),
    ("LFOs", "E6", "'ramp"),
    ("LFOs", "E7", "0"),
    ("LFOs", "E8", "1"),
    ("Harmony", "B4", "4"),
    ("Harmony", "B5", "4"),
    ("Harmony", "B6", "=key_offset"),
    ("Harmony", "B7", "=downbeat"),
    ("Harmony", "B16", "=loop"),
    ("Harmony", "C16", "=held_2"),
    ("Harmony", "D16", "=held_1"),
    ("Envelopes", "B5", "=gate_1"),
    ("Envelopes", "C5", "=gate_2"),
    ("Envelopes", "D5", "=gate_3"),
    ("Envelopes", "E5", "=gate_4"),
    ("Envelopes", "B6", "3"),
    ("Envelopes", "B7", "9"),
    ("Envelopes", "C6", "2.5"),
    ("Envelopes", "C7", "7"),
    ("Envelopes", "D6", "0"),
    ("Envelopes", "D7", "1.8"),
    ("Envelopes", "E6", "0"),
    ("Envelopes", "E7", "3.5"),
    ("Voices", "B5", "'sawtooth"),
    ("Voices", "B6", "=tone_1-12"),
    ("Voices", "B7", "=0.4*(0.3+0.35*lfo_1+0.35*env_1)"),
    ("Voices", "B8", "0.1"),
    ("Voices", "C5", "'sawtooth"),
    ("Voices", "C6", "=note_b"),
    ("Voices", "C7", "=0.3*env_2*(0.6+0.4*chaos_y)"),
    ("Voices", "C8", "0.08"),
    ("Voices", "D5", "'sine"),
    ("Voices", "D6", "=note_a+12"),
    ("Voices", "D7", "=0.42*env_3"),
    ("Voices", "D8", "0"),
    ("Voices", "E5", "'square"),
    ("Voices", "E6", "=note_c"),
    ("Voices", "E7", "=0.16*env_4*lfo_2"),
    ("Voices", "E8", "0"),
    ("Voices", "B10", "1"),
    ("Filters", "B5", "'lowpass"),
    (
        "Filters",
        "B6",
        "=pitch_1+6+24*scene_bright+26*lfo_1+24*knob_1",
    ),
    ("Filters", "B7", "3"),
    ("Filters", "C5", "'lowpass"),
    (
        "Filters",
        "C6",
        "=pitch_2+24*scene_bright+30*env_2+24*knob_1",
    ),
    ("Filters", "C7", "6"),
    ("Filters", "D5", "'lowpass"),
    ("Filters", "D6", "135"),
    ("Filters", "D7", "0"),
    ("Filters", "E5", "'lowpass"),
    (
        "Filters",
        "E6",
        "=pitch_4+24*scene_bright+44*env_4-8+24*knob_1",
    ),
    ("Filters", "E7", "8"),
    ("Mixer", "B5", "0"),
    ("Mixer", "B6", "1"),
    ("Mixer", "B7", "0"),
    ("Mixer", "B8", "0.45"),
    ("Mixer", "C5", "-0.35"),
    ("Mixer", "C6", "0.8"),
    ("Mixer", "C7", "0.2"),
    ("Mixer", "C8", "0.7"),
    ("Mixer", "D5", "0.4"),
    ("Mixer", "D6", "0.6"),
    ("Mixer", "D7", "0.55"),
    ("Mixer", "D8", "0.8"),
    ("Mixer", "E5", "=1.4*(lfo_2-0.65)"),
    ("Mixer", "E6", "0.75"),
    ("Mixer", "E7", "0.35"),
    ("Mixer", "E8", "0.5"),
    ("Echo", "B4", "0.45"),
    ("Echo", "B5", "=0.25+0.4*scene_echo"),
    ("Echo", "B6", "88"),
    ("Echo", "B7", "=1.2*scene_echo"),
    ("Echo", "B8", "0.7"),
    ("Space", "B4", "1.5"),
    ("Space", "B5", "=0.84+0.12*scene_space"),
    ("Space", "B6", "100"),
    ("Space", "B7", "=1.4*scene_space"),
    ("Space", "B8", "0.8"),
    ("Scenes", "B4", "=downbeat"),
    ("Scenes", "B5", "6"),
    ("Scenes", "B6", "20"),
    ("Keyboard", "B4", "0"),
    ("Keyboard", "B5", "60"),
    ("Keyboard", "B6", "2"),
    ("Keyboard", "B7", "1"),
    ("Keyboard", "B8", "74"),
    ("Keyboard", "B9", "71"),
    ("Keyboard", "B10", "7"),
    ("Instruments", "B5", "1"),
    ("Instruments", "B6", "=tone_1-12"),
    ("Instruments", "B7", "1"),
    ("Instruments", "B8", "0.5"),
    ("Instruments", "B9", "0.6"),
    ("Instruments", "B10", "1"),
    ("Instruments", "B11", "=0.3+0.35*lfo_1+0.35*env_1"),
    ("Instruments", "C5", "2"),
    ("Instruments", "C6", "=note_b"),
    ("Instruments", "C7", "=gate_2"),
    ("Instruments", "C8", "6"),
    ("Instruments", "C9", "=0.5+0.3*chaos_y"),
    ("Instruments", "C10", "1"),
    ("Instruments", "C11", "=env_2"),
    ("Instruments", "D5", "3"),
    ("Instruments", "D6", "=note_a+12"),
    ("Instruments", "D7", "=gate_3"),
    ("Instruments", "D8", "0.4"),
    ("Instruments", "D9", "=0.55+0.4*noise"),
    ("Instruments", "D10", "1"),
    ("Instruments", "D11", "'"),
    ("Instruments", "E5", "4"),
    ("Instruments", "E6", "=note_c"),
    ("Instruments", "E7", "=gate_4"),
    ("Instruments", "E8", "0.25"),
    ("Instruments", "E9", "=0.4+0.5*lfo_2"),
    ("Instruments", "E10", "1"),
    ("Instruments", "E11", "'"),
];

/// The form's sections, Scenes!A9:F14, a section a line: its name, its bars, and its
/// marks for the four macros, density, brightness, echo and space; A15:F16 empty.
const SECTIONS: [(&str, f64, [f64; 4]); 6] = [
    ("opening", 16.0, [0.2, 0.3, 0.6, 0.8]),
    ("rising", 24.0, [0.45, 0.45, 0.5, 0.6]),
    ("full", 32.0, [0.7, 0.65, 0.4, 0.5]),
    ("bloom", 24.0, [0.6, 0.8, 0.7, 0.7]),
    ("thinning", 24.0, [0.35, 0.4, 0.6, 0.85]),
    ("night", 16.0, [0.15, 0.2, 0.8, 0.95]),
];

/// The tracker's chances, Steps!B9:Q12, a line a gate.
const GRID: [[f64; 16]; 4] = [
    [
        50., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.,
    ],
    [
        70., 0., 0., 0., 0., 0., 0., 0., 25., 0., 0., 0., 0., 0., 0., 0.,
    ],
    [
        80., 0., 20., 0., 50., 0., 15., 10., 60., 0., 20., 0., 45., 10., 25., 0.,
    ],
    [
        0., 0., 15., 0., 0., 20., 0., 0., 0., 0., 15., 0., 0., 25., 0., 10.,
    ],
];

/// The chords' tones, Harmony!B10:I13, a chord a line.
const CHORDS: [[f64; 8]; 4] = [
    [57., 60., 64., 69., 72., 76., 81., 84.],
    [53., 60., 65., 69., 72., 77., 81., 84.],
    [48., 60., 64., 67., 72., 76., 79., 84.],
    [55., 59., 62., 67., 71., 74., 79., 83.],
];

/// A cell's address from its row and column, both from 1: B9.
fn address(row: usize, column: usize) -> String {
    let (mut col, mut letters) = (column, String::new());
    while col > 0 {
        let d = (col - 1) % 26;
        letters.insert(0, (b'A' + d as u8) as char);
        col = (col - 1) / 26;
    }
    format!("{letters}{row}")
}

/// A cell's row and column from its address, both from 1.
fn place(addr: &str) -> Option<(usize, usize)> {
    let a = addr.replace('$', "");
    let letters = a.chars().take_while(char::is_ascii_alphabetic).count();
    if letters == 0 {
        return None;
    }
    let column = a[..letters].chars().fold(0usize, |c, ch| {
        c * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1)
    });
    Some((a[letters..].parse().ok()?, column))
}

/// A sheet's cell, its sheet compared without case: "voices!b5" is "Voices!B5".
fn key(sheet: &str, addr: &str) -> String {
    format!(
        "{}!{}",
        sheet.to_ascii_lowercase(),
        addr.replace('$', "").to_ascii_uppercase()
    )
}

/// `MOD(n, d)` as the language computes it: `n - d * INT(n / d)`.
pub fn modulo(n: f64, d: f64) -> f64 {
    n - d * (n / d).floor()
}

/// `MAX(low, MIN(high, x))`, in that order.
fn held(low: f64, high: f64, x: f64) -> f64 {
    low.max(high.min(x))
}

/// A truth as the cells hold it, 1 or 0.
fn bit(b: bool) -> f64 {
    f64::from(u8::from(b))
}

/// The four waves the Audio device takes.
const WAVES: [&str; 4] = ["sine", "triangle", "sawtooth", "square"];

/// The units the hand computes a frame in, each when its first jack is
/// asked for: a module, or a channel of one whose channels read their own
/// knobs alone.
const TEMPO_UNIT: usize = 0;
const CHAOS_UNIT: usize = 1;
const LFO_UNIT: usize = 2; // four, 2 to 5
const STEPS_UNIT: usize = 6;
const RANDOM_UNIT: usize = 7;
const HARMONY_UNIT: usize = 8;
const QUANTIZER_UNIT: usize = 9; // three, 9 to 11
const ENVELOPE_UNIT: usize = 12; // four, 12 to 15
const MASTER_UNIT: usize = 16;
const VOICE_UNIT: usize = 17; // four, 17 to 20
const ROLL_UNIT: usize = 21;
const FILTER_UNIT: usize = 22; // four, 22 to 25
const MIXER_UNIT: usize = 26; // four, 26 to 29
const ECHO_UNIT: usize = 30;
const SPACE_UNIT: usize = 31;
const SCENES_UNIT: usize = 32;
const KEYBOARD_UNIT: usize = 33;
const INSTRUMENT_UNIT: usize = 34; // four, 34 to 37
const UNITS: usize = INSTRUMENT_UNIT + 4;

/// The filters' modes, the graph's words a filter's knob takes, its fallback first.
const MODES: [&str; 4] = ["lowpass", "highpass", "bandpass", "notch"];

/// A unit's name, for a circle's words.
fn unit_name(u: usize) -> String {
    match u {
        TEMPO_UNIT => "the clock".into(),
        CHAOS_UNIT => "the weather".into(),
        2..=5 => format!("oscillator {}", u - LFO_UNIT + 1),
        STEPS_UNIT => "the tracker".into(),
        RANDOM_UNIT => "the loop and the noise".into(),
        HARMONY_UNIT => "the chords".into(),
        9..=11 => format!("quantizer {}", u - QUANTIZER_UNIT + 1),
        12..=15 => format!("envelope {}", u - ENVELOPE_UNIT + 1),
        MASTER_UNIT => "the master".into(),
        17..=20 => format!("voice {}", u - VOICE_UNIT + 1),
        ROLL_UNIT => "the Roll".into(),
        22..=25 => format!("filter {}", u - FILTER_UNIT + 1),
        26..=29 => format!("the mixer's channel {}", u - MIXER_UNIT + 1),
        ECHO_UNIT => "the echo".into(),
        SPACE_UNIT => "the space".into(),
        SCENES_UNIT => "the form".into(),
        KEYBOARD_UNIT => "the keyboard".into(),
        _ => format!("instrument {}", u - INSTRUMENT_UNIT + 1),
    }
}

/// A jack's unit and its row of the Patch sheet, by its name, or none.
fn jack_place(name: &str) -> Option<(usize, usize)> {
    let channel = |prefix: &str, n: usize| -> Option<usize> {
        let k: usize = name.strip_prefix(prefix)?.parse().ok()?;
        (1..=n).contains(&k).then_some(k - 1)
    };
    Some(match name {
        "pulse" => (TEMPO_UNIT, TEMPO + 4),
        "step" => (TEMPO_UNIT, TEMPO + 5),
        "steps" => (TEMPO_UNIT, TEMPO + 6),
        "downbeat" => (TEMPO_UNIT, TEMPO + 7),
        "bars" => (TEMPO_UNIT, TEMPO + 8),
        "chaos_x" => (CHAOS_UNIT, CHAOS + 8),
        "chaos_y" => (CHAOS_UNIT, CHAOS + 9),
        "chaos_z" => (CHAOS_UNIT, CHAOS + 10),
        "loop" => (RANDOM_UNIT, RANDOM + 31),
        "loop_moved" => (RANDOM_UNIT, RANDOM + 13),
        "held_1" => (RANDOM_UNIT, RANDOM + 32),
        "held_2" => (RANDOM_UNIT, RANDOM + 33),
        "noise" => (RANDOM_UNIT, RANDOM + 34),
        "chord" => (HARMONY_UNIT, HARMONY + 6),
        "note_a" => (QUANTIZER_UNIT, HARMONY + 18),
        "note_b" => (QUANTIZER_UNIT + 1, HARMONY + 19),
        "note_c" => (QUANTIZER_UNIT + 2, HARMONY + 20),
        "playhead" => (ROLL_UNIT, ROLL + 1),
        "scene" => (SCENES_UNIT, SCENES + 6),
        "scene_density" => (SCENES_UNIT, SCENES + 13),
        "scene_bright" => (SCENES_UNIT, SCENES + 14),
        "scene_echo" => (SCENES_UNIT, SCENES + 15),
        "scene_space" => (SCENES_UNIT, SCENES + 16),
        "key_note" => (KEYBOARD_UNIT, KEYBOARD + 4),
        "key_offset" => (KEYBOARD_UNIT, KEYBOARD + 5),
        "key_velocity" => (KEYBOARD_UNIT, KEYBOARD + 6),
        "key_gate" => (KEYBOARD_UNIT, KEYBOARD + 7),
        "key_trigger" => (KEYBOARD_UNIT, KEYBOARD + 8),
        "key_bend" => (KEYBOARD_UNIT, KEYBOARD + 9),
        _ => {
            if let Some(n) = channel("knob_", 4) {
                (KEYBOARD_UNIT, KEYBOARD + 14 + n)
            } else if let Some(c) = channel("lfo_", 4) {
                (LFO_UNIT + c, LFOS + 1 + 7 * c + 6)
            } else if let Some(g) = channel("gate_", 4) {
                (STEPS_UNIT, STEPS + 8 + g)
            } else if let Some(t) = channel("tone_", 8) {
                (HARMONY_UNIT, HARMONY + 7 + t)
            } else if let Some(c) = channel("env_", 4) {
                (ENVELOPE_UNIT + c, ENVELOPES + 1 + 6 * c + 5)
            } else {
                let v = channel("pitch_", 4)?;
                (VOICE_UNIT + v, VOICES + 2 + 5 * v + 3)
            }
        }
    })
}

/// Where a unit stands in a frame.
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Todo,
    Busy,
    Done,
}

/// The rack, frame by frame: the Patch sheet's column B now and the frame
/// before, the voices' waves, the Roll, and the knobs' cells.
#[derive(Clone)]
pub struct Rack {
    /// The knobs' cells by `sheet!A1`, the sheet without case.
    pub cells: HashMap<String, Value>,
    /// The Clock's seed.
    pub seed: f64,
    /// The frame computed last, 0 before the first.
    pub frame: u32,
    /// Patch!B1 to B231 by row, numbers; a row of a text or of nothing NaN.
    pub now: Vec<f64>,
    /// The same, as the frame before left it.
    pub was: Vec<f64>,
    /// The voices' waves as their rows hold them, Patch!B155, B160, B165 and B170.
    pub waves: [String; 4],
    /// The filters' modes as their rows hold them, Patch!B180, B183, B186 and B189.
    pub modes: [String; 4],
    /// Roll!B3:AH62, a row a note from the highest, a column a step, now the last.
    pub roll: Vec<[u32; ROLL_STEPS]>,
    /// Scope!A3:A62: the voice and its level's step at each note now.
    pub scope: [u32; ROLL_ROWS],
    /// Each unit's place in the frame.
    status: [Status; UNITS],
}

impl Rack {
    /// The rack loaded under a seed, its knobs as the patch writes them.
    pub fn load(seed: u64) -> Rack {
        let mut cells = HashMap::new();
        for &(sheet, addr, typed) in PATCH {
            let v = if let Some(word) = typed.strip_prefix('\'') {
                Value::Text(word.to_string())
            } else if typed.starts_with('=') {
                Value::Cable(typed.to_string(), read_cable(typed))
            } else {
                Value::Number(typed.parse().expect("a number of the patch"))
            };
            cells.insert(key(sheet, addr), v);
        }
        for (g, line) in GRID.iter().enumerate() {
            for (c, &chance) in line.iter().enumerate() {
                cells.insert(key("Steps", &address(9 + g, 2 + c)), Value::Number(chance));
            }
        }
        for (k, chord) in CHORDS.iter().enumerate() {
            for (t, &tone) in chord.iter().enumerate() {
                cells.insert(key("Harmony", &address(10 + k, 2 + t)), Value::Number(tone));
            }
        }
        for (s, (name, bars, marks)) in SECTIONS.iter().enumerate() {
            cells.insert(
                key("Scenes", &address(9 + s, 1)),
                Value::Text((*name).to_string()),
            );
            cells.insert(key("Scenes", &address(9 + s, 2)), Value::Number(*bars));
            for (k, &mark) in marks.iter().enumerate() {
                cells.insert(key("Scenes", &address(9 + s, 3 + k)), Value::Number(mark));
            }
        }
        Rack {
            cells,
            seed: seed as f64,
            frame: 0,
            now: vec![f64::NAN; PATCH_ROWS],
            was: vec![0.0; PATCH_ROWS],
            waves: std::array::from_fn(|_| "sine".to_string()),
            modes: std::array::from_fn(|_| MODES[0].to_string()),
            roll: vec![[0; ROLL_STEPS]; ROLL_ROWS],
            scope: [0; ROLL_ROWS],
            status: [Status::Todo; UNITS],
        }
    }

    /// What a person wrote before a frame, as a replay holds it and the page
    /// writes it: each `cell`, `formula` or `empty` row's cells, a range's
    /// every cell, kept as its knob; the Clock's seed. Any other row, the
    /// Input sheet's, leaves the rack as it stands.
    pub fn write(&mut self, rows: &[Form]) {
        for row in rows {
            let Form::List(l) = row else { continue };
            let (Some(Form::Sym(kind)), Some(Form::Str(sheet)), Some(Form::Str(range))) =
                (l.items.first(), l.items.get(1), l.items.get(2))
            else {
                continue;
            };
            let value = match (kind.as_str(), l.items.get(3)) {
                ("cell", Some(Form::Sym(s))) => match s.parse::<f64>() {
                    Ok(n) => Value::Number(n),
                    Err(_) => Value::Text(s.clone()),
                },
                ("cell", Some(Form::Str(t))) => Value::Text(t.clone()),
                ("cell", Some(_)) => Value::Text(String::new()),
                ("formula", Some(Form::Str(t))) => Value::Cable(t.clone(), read_cable(t)),
                ("empty", None) => Value::Text(String::new()),
                _ => continue,
            };
            if sheet.eq_ignore_ascii_case("Clock") && range.eq_ignore_ascii_case("B3") {
                if let Value::Number(n) = value {
                    self.seed = n;
                }
                continue;
            }
            let (first, last) = range.split_once(':').unwrap_or((range, range));
            let (Some((r0, c0)), Some((r1, c1))) = (place(first), place(last)) else {
                continue;
            };
            for r in r0.min(r1)..=r0.max(r1) {
                for c in c0.min(c1)..=c0.max(c1) {
                    self.cells.insert(key(sheet, &address(r, c)), value.clone());
                }
            }
        }
    }

    /// Whether this frame is the first.
    fn start(&self) -> bool {
        self.frame == 1
    }

    /// A row's value now.
    fn v(&self, row: usize) -> f64 {
        self.now[row]
    }

    /// A row's value the frame before.
    fn last(&self, row: usize) -> f64 {
        self.was[row]
    }

    /// A jack's value this frame, its unit computed first; none for a name no
    /// jack has, the `#NAME?` a formula reads.
    pub fn jack(&mut self, name: &str) -> Result<Option<f64>, String> {
        let Some((unit, row)) = jack_place(&name.to_ascii_lowercase()) else {
            return Ok(None);
        };
        self.ensure(unit)?;
        Ok(Some(self.now[row]))
    }

    /// A jack's value as the frame left it, once it is computed.
    pub fn get(&self, name: &str) -> f64 {
        let (_, row) = jack_place(name).unwrap_or_else(|| panic!("no jack {name}"));
        self.now[row]
    }

    /// A cable's value: none where the formula's value is an error, a
    /// quotient by 0, a name no jack has, or a number past what a cell holds.
    fn eval(&mut self, e: &Expr) -> Result<Option<f64>, String> {
        let v = match e {
            Expr::Num(n) => Some(*n),
            Expr::Jack(name) => self.jack(name)?,
            Expr::Neg(x) => self.eval(x)?.map(|v| -v),
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.eval(a)?, self.eval(b)?);
                match (x, y) {
                    (Some(x), Some(y)) => match op {
                        '+' => Some(x + y),
                        '-' => Some(x - y),
                        '*' => Some(x * y),
                        _ => (y != 0.0).then_some(x / y),
                    },
                    _ => None,
                }
            }
            Expr::Call(f, args) => {
                let mut vals = Vec::new();
                for a in args {
                    vals.push(self.eval(a)?);
                }
                if vals.iter().any(Option::is_none) {
                    None
                } else {
                    let vals: Vec<f64> = vals.into_iter().flatten().collect();
                    match f.as_str() {
                        "MIN" => vals.into_iter().reduce(f64::min),
                        "MAX" => vals.into_iter().reduce(f64::max),
                        _ => (vals.len() == 1).then(|| vals[0].abs()),
                    }
                }
            }
        };
        Ok(v.filter(|v| v.is_finite()))
    }

    /// `ISNUMBER`'s reading of a knob's cell: its number, a cable's value, or
    /// none for a word, an emptied cell or a cable whose value is an error.
    fn number(&mut self, sheet: &str, addr: &str) -> Result<Option<f64>, String> {
        match self.cells.get(&key(sheet, addr)).cloned() {
            Some(Value::Number(n)) => Ok(Some(n)),
            Some(Value::Cable(text, read)) => {
                let e = read.map_err(|why| format!("{sheet}!{addr} holds {text}: {why}"))?;
                self.eval(&e)
            }
            _ => Ok(None),
        }
    }

    /// The word a knob's cell holds, or none for a number or a cable.
    fn word(&self, sheet: &str, addr: &str) -> Option<String> {
        match self.cells.get(&key(sheet, addr)) {
            Some(Value::Text(t)) => Some(t.clone()),
            _ => None,
        }
    }

    /// Whether a knob's cell holds a word, as a formula's `=` compares two
    /// texts: without case.
    fn is(&self, sheet: &str, addr: &str, w: &str) -> bool {
        self.word(sheet, addr)
            .is_some_and(|x| x.eq_ignore_ascii_case(w))
    }

    /// A knob held inside its bounds, or its fallback.
    fn knob(
        &mut self,
        sheet: &str,
        addr: &str,
        low: f64,
        high: f64,
        fallback: f64,
    ) -> Result<f64, String> {
        Ok(self
            .number(sheet, addr)?
            .map_or(fallback, |n| held(low, high, n)))
    }

    /// A knob that counts, a whole number held inside its bounds, or its fallback.
    fn whole(
        &mut self,
        sheet: &str,
        addr: &str,
        low: f64,
        high: f64,
        fallback: f64,
    ) -> Result<f64, String> {
        Ok(self
            .number(sheet, addr)?
            .map_or(fallback, |n| held(low, high, n.floor())))
    }

    /// A trigger: the number its knob holds, or 0.
    fn trigger(&mut self, sheet: &str, addr: &str) -> Result<f64, String> {
        Ok(self.number(sheet, addr)?.unwrap_or(0.0))
    }

    /// A module's dice from a row: `count` cells, the first seeded at the
    /// start, each the one above times the multiplier.
    fn dice(&mut self, row: usize, count: usize, module: f64) {
        self.now[row] = if self.start() {
            modulo(self.seed * module, MODULUS)
        } else {
            modulo(self.last(row + count - 1) * MULTIPLIER, MODULUS)
        };
        for d in 1..count {
            self.now[row + d] = modulo(self.v(row + d - 1) * MULTIPLIER, MODULUS);
        }
    }

    /// A die of a row as a fraction.
    fn die(&self, row: usize) -> f64 {
        self.v(row) / MODULUS
    }

    /// A unit computed this frame, once: the units it asks for first; a
    /// circle of cables refused by name, as the language refuses one.
    fn ensure(&mut self, u: usize) -> Result<(), String> {
        match self.status[u] {
            Status::Done => return Ok(()),
            Status::Busy => {
                return Err(format!(
                    "a cable reads {} while it is being computed: a circle, or two of its own jacks the hand computes as one",
                    unit_name(u)
                ))
            }
            Status::Todo => {}
        }
        self.status[u] = Status::Busy;
        match u {
            TEMPO_UNIT => self.tempo()?,
            CHAOS_UNIT => self.chaos()?,
            2..=5 => self.lfo(u - LFO_UNIT)?,
            STEPS_UNIT => self.steps()?,
            RANDOM_UNIT => self.random()?,
            HARMONY_UNIT => self.harmony()?,
            9..=11 => self.quantizer(u - QUANTIZER_UNIT)?,
            12..=15 => self.envelope(u - ENVELOPE_UNIT)?,
            MASTER_UNIT => self.master()?,
            17..=20 => self.voice(u - VOICE_UNIT)?,
            ROLL_UNIT => self.roll()?,
            22..=25 => self.filter(u - FILTER_UNIT)?,
            26..=29 => self.channel(u - MIXER_UNIT)?,
            ECHO_UNIT => self.echo()?,
            SPACE_UNIT => self.space()?,
            SCENES_UNIT => self.scenes()?,
            KEYBOARD_UNIT => self.keyboard()?,
            _ => self.instrument(u - INSTRUMENT_UNIT)?,
        }
        self.status[u] = Status::Done;
        Ok(())
    }

    /// One frame: every unit, and so every row of the patch, the voices and
    /// the Roll. A cable the hand reads not, or a circle, panics by its words.
    pub fn step(&mut self) {
        self.frame += 1;
        std::mem::swap(&mut self.now, &mut self.was);
        self.now.iter_mut().for_each(|x| *x = f64::NAN);
        self.status = [Status::Todo; UNITS];
        for u in 0..UNITS {
            if let Err(why) = self.ensure(u) {
                panic!("frame {}: {why}", self.frame);
            }
        }
    }

    fn tempo(&mut self) -> Result<(), String> {
        let b = TEMPO;
        self.now[b + 1] = self.whole("Tempo", "B4", 2.0, 240.0, 9.0)?;
        self.now[b + 2] = self.whole("Tempo", "B5", 1.0, 16.0, 16.0)?;
        self.now[b + 3] = if self.start() || self.last(b + 3) + 1.0 >= self.v(b + 1) {
            0.0
        } else {
            self.last(b + 3) + 1.0
        };
        self.now[b + 4] = bit(self.v(b + 3) == 0.0);
        self.now[b + 5] = if self.start() {
            1.0
        } else if self.v(b + 4) == 1.0 {
            if self.last(b + 5) >= self.v(b + 2) {
                1.0
            } else {
                self.last(b + 5) + 1.0
            }
        } else {
            self.last(b + 5)
        };
        self.now[b + 6] = if self.start() {
            1.0
        } else {
            self.last(b + 6) + self.v(b + 4)
        };
        self.now[b + 7] = bit(self.v(b + 4) == 1.0 && self.v(b + 5) == 1.0);
        self.now[b + 8] = if self.start() {
            1.0
        } else {
            self.last(b + 8) + self.v(b + 7)
        };
        self.now[b + 9] = 3600.0 / self.v(b + 1);
        Ok(())
    }

    fn chaos(&mut self) -> Result<(), String> {
        let b = CHAOS;
        self.now[b + 1] = self.knob("Chaos", "B4", 0.0, 0.02, 0.0015)?;
        self.now[b + 2] = self.knob("Chaos", "B5", 0.0, 50.0, 10.0)?;
        self.now[b + 3] = self.knob("Chaos", "B6", 0.0, 100.0, 28.0)?;
        self.now[b + 4] = self.knob("Chaos", "B7", 0.0, 10.0, 2.6667)?;
        let (speed, sigma, rho, beta) =
            (self.v(b + 1), self.v(b + 2), self.v(b + 3), self.v(b + 4));
        let (x, y, z) = (self.last(b + 5), self.last(b + 6), self.last(b + 7));
        if self.start() {
            self.now[b + 5] = 1.0 + modulo(self.seed, 1000.0) / 1000.0;
            self.now[b + 6] = 1.0;
            self.now[b + 7] = 20.0;
        } else {
            self.now[b + 5] = held(-100.0, 100.0, x + speed * sigma * (y - x));
            self.now[b + 6] = held(-100.0, 100.0, y + speed * (x * (rho - z) - y));
            self.now[b + 7] = held(-100.0, 100.0, z + speed * (x * y - beta * z));
        }
        self.now[b + 8] = held(0.0, 1.0, (self.v(b + 5) + 20.0) / 40.0);
        self.now[b + 9] = held(0.0, 1.0, (self.v(b + 6) + 27.0) / 54.0);
        self.now[b + 10] = held(0.0, 1.0, (self.v(b + 7) - 2.0) / 46.0);
        Ok(())
    }

    fn lfo(&mut self, c: usize) -> Result<(), String> {
        let col = address(1, c + 2).trim_end_matches('1').to_string();
        let at = |r: u32| format!("{col}{r}");
        let b = LFOS + 1 + 7 * c;
        self.now[b] = self.knob("LFOs", &at(5), 0.1, 600.0, 10.0)?;
        self.now[b + 1] = if self.is("LFOs", &at(6), "triangle") {
            2.0
        } else if self.is("LFOs", &at(6), "ramp") {
            3.0
        } else if self.is("LFOs", &at(6), "square") {
            4.0
        } else {
            1.0
        };
        self.now[b + 2] = self.knob("LFOs", &at(7), 0.0, 1.0, 0.0)?;
        self.now[b + 3] = self.knob("LFOs", &at(8), 0.0, 1.0, 1.0)?;
        self.now[b + 4] = if self.start() {
            c as f64 / 4.0
        } else {
            modulo(self.last(b + 4) + 1.0 / (RATE * self.v(b)), 1.0)
        };
        let p = self.v(b + 4);
        self.now[b + 5] = 16.0 * p * (1.0 - p) / (5.0 - 4.0 * p * (1.0 - p));
        let bump = self.v(b + 5);
        let shaped = match self.v(b + 1) as u32 {
            2 => 1.0 - (2.0 * p - 1.0).abs(),
            3 => p,
            4 => {
                if p < 0.5 {
                    0.0
                } else {
                    1.0
                }
            }
            _ => bump * bump,
        };
        let (low, high) = (self.v(b + 2), self.v(b + 3));
        self.now[b + 6] = low + (high - low) * shaped;
        Ok(())
    }

    fn steps(&mut self) -> Result<(), String> {
        let b = STEPS;
        self.now[b + 1] = self.knob("Steps", "B4", 0.0, 4.0, 1.0)?;
        self.now[b + 2] = self.trigger("Steps", "B5")?;
        self.now[b + 3] = self.whole("Steps", "B6", 1.0, 16.0, 1.0)?;
        self.dice(b + 4, 4, STEPS_DICE);
        let column = self.v(b + 3) as usize;
        for g in 0..4 {
            let chance = self
                .number("Steps", &address(9 + g, 1 + column))?
                .map_or(0.0, |n| held(0.0, 100.0, n));
            self.now[b + 8 + g] =
                bit(self.v(b + 2) == 1.0 && self.die(b + 4 + g) * 100.0 < chance * self.v(b + 1));
        }
        Ok(())
    }

    fn random(&mut self) -> Result<(), String> {
        let b = RANDOM;
        self.now[b + 1] = self.whole("Random", "B4", 1.0, 16.0, 8.0)?;
        self.now[b + 2] = self.knob("Random", "B5", 0.0, 1.0, 0.1)?;
        self.now[b + 3] = self.whole("Random", "B6", 1.0, 16.0, 2.0)?;
        self.now[b + 4] = self.trigger("Random", "B7")?;
        self.now[b + 5] = self.trigger("Random", "B8")?;
        self.now[b + 6] = self.trigger("Random", "B9")?;
        self.dice(b + 7, 5, RANDOM_DICE);
        self.now[b + 12] = if self.start() {
            0.0
        } else if self.v(b + 4) == 1.0 {
            if self.last(b + 12) + 1.0 >= self.v(b + 3) {
                0.0
            } else {
                self.last(b + 12) + 1.0
            }
        } else {
            self.last(b + 12)
        };
        self.now[b + 13] = bit(self.v(b + 4) == 1.0 && self.v(b + 12) == 0.0);
        self.now[b + 14] = if self.start() {
            1.0
        } else if self.v(b + 13) == 1.0 {
            modulo(self.last(b + 14), self.v(b + 1)) + 1.0
        } else {
            self.last(b + 14)
        };
        for i in 1..=16usize {
            let row = b + 14 + i;
            self.now[row] = if self.start() {
                modulo(self.seed * (7919.0 * i as f64 + 1.0), MODULUS) / MODULUS
            } else if self.v(b + 13) == 1.0
                && self.v(b + 14) == i as f64
                && self.die(b + 7) < self.v(b + 2)
            {
                self.die(b + 8)
            } else {
                self.last(row)
            };
        }
        self.now[b + 31] = self.v(b + 14 + self.v(b + 14) as usize);
        self.now[b + 32] = if self.start() {
            0.5
        } else if self.v(b + 5) == 1.0 {
            self.die(b + 9)
        } else {
            self.last(b + 32)
        };
        self.now[b + 33] = if self.start() {
            0.5
        } else if self.v(b + 6) == 1.0 {
            self.die(b + 10)
        } else {
            self.last(b + 33)
        };
        self.now[b + 34] = self.die(b + 11);
        Ok(())
    }

    fn harmony(&mut self) -> Result<(), String> {
        let b = HARMONY;
        self.now[b + 1] = self.whole("Harmony", "B4", 1.0, 64.0, 4.0)?;
        self.now[b + 2] = self.whole("Harmony", "B5", 1.0, 4.0, 4.0)?;
        self.now[b + 3] = self.whole("Harmony", "B6", -24.0, 24.0, 0.0)?;
        self.now[b + 4] = self.trigger("Harmony", "B7")?;
        self.now[b + 5] = if self.start() {
            1.0
        } else if self.v(b + 4) == 1.0 {
            if self.last(b + 5) >= self.v(b + 1) {
                1.0
            } else {
                self.last(b + 5) + 1.0
            }
        } else {
            self.last(b + 5)
        };
        self.now[b + 6] = if self.start() {
            1.0
        } else if self.v(b + 4) == 1.0 && self.v(b + 5) == 1.0 {
            if self.last(b + 6) >= self.v(b + 2) {
                1.0
            } else {
                self.last(b + 6) + 1.0
            }
        } else {
            self.last(b + 6)
        };
        let playing = self.v(b + 6) as usize;
        for t in 0..8 {
            let tone = self
                .number("Harmony", &address(9 + playing, 2 + t))?
                .unwrap_or(60.0);
            self.now[b + 7 + t] = held(0.0, 127.0, tone + self.v(b + 3));
        }
        Ok(())
    }

    fn quantizer(&mut self, q: usize) -> Result<(), String> {
        self.ensure(HARMONY_UNIT)?;
        let b = HARMONY;
        self.now[b + 15 + q] = self.knob("Harmony", &address(16, 2 + q), 0.0, 1.0, 0.0)?;
        let place = 1.0 + 7.0_f64.min((self.v(b + 15 + q) * 8.0).floor());
        self.now[b + 18 + q] = self.v(b + 6 + place as usize);
        Ok(())
    }

    fn envelope(&mut self, c: usize) -> Result<(), String> {
        let col = address(1, c + 2).trim_end_matches('1').to_string();
        let at = |r: u32| format!("{col}{r}");
        let b = ENVELOPES + 1 + 6 * c;
        self.now[b] = self.trigger("Envelopes", &at(5))?;
        self.now[b + 1] = self.number("Envelopes", &at(6))?.map_or(1.0, |n| {
            1.0_f64.max((held(0.0, 30.0, n) * RATE + 0.5).floor())
        });
        self.now[b + 2] = self.number("Envelopes", &at(7))?.map_or(60.0, |n| {
            1.0_f64.max((held(0.0, 60.0, n) * RATE + 0.5).floor())
        });
        self.now[b + 3] = if self.v(b) >= 0.5 {
            0.0
        } else if self.start() {
            1_000_000_000.0
        } else {
            1_000_000_000.0_f64.min(self.last(b + 3) + 1.0)
        };
        let (attack, decay, age) = (self.v(b + 1), self.v(b + 2), self.v(b + 3));
        self.now[b + 4] = if age < attack {
            1.0
        } else {
            0.0_f64.max(1.0 - (age - attack) / decay)
        };
        let before = if self.start() { 0.0 } else { self.last(b + 5) };
        self.now[b + 5] = if age < attack {
            before + (1.0 - before) / (attack - age)
        } else {
            self.v(b + 4) * self.v(b + 4)
        };
        Ok(())
    }

    fn master(&mut self) -> Result<(), String> {
        self.now[VOICES + 1] = self.knob("Voices", "B10", 0.0, 1.0, 0.8)?;
        Ok(())
    }

    fn voice(&mut self, c: usize) -> Result<(), String> {
        self.ensure(MASTER_UNIT)?;
        let col = address(1, c + 2).trim_end_matches('1').to_string();
        let at = |r: u32| format!("{col}{r}");
        let r = VOICES + 2 + 5 * c;
        self.waves[c] = match self.word("Voices", &at(5)) {
            Some(w) if WAVES.iter().any(|x| x.eq_ignore_ascii_case(&w)) => w,
            _ => "sine".to_string(),
        };
        self.now[r + 1] = self.knob("Voices", &at(6), 0.0, 127.0, 60.0)?;
        self.now[r + 2] = self.knob("Voices", &at(8), 0.0, 12.0, 0.0)?;
        let (pitch, glide) = (self.v(r + 1), self.v(r + 2));
        self.now[r + 3] = if self.start() || glide <= 0.0 {
            pitch
        } else {
            let last = self.last(r + 3);
            last + (0.0 - glide).max(glide.min(pitch - last))
        };
        self.now[r + 4] = self
            .number("Voices", &at(7))?
            .map_or(0.0, |n| held(0.0, 1.0, n))
            * self.v(VOICES + 1);
        Ok(())
    }

    fn roll(&mut self) -> Result<(), String> {
        for v in 0..4 {
            self.ensure(VOICE_UNIT + v)?;
        }
        let steps = self.jack("steps")?.unwrap_or(0.0);
        self.now[ROLL + 1] = modulo(steps - 1.0, 64.0) + 1.0;
        let voices = self.voice_rows();
        for (r, slot) in self.scope.iter_mut().enumerate() {
            let note = 95.0 - r as f64;
            let mut code = 0u32;
            for (v, (_, sounds, level)) in voices.iter().enumerate() {
                if *level >= 0.01 && (sounds + 0.5).floor() == note {
                    let step = 4.0_f64.min(1.0 + (level * 8.0).floor()) as u32;
                    code = code.max(10 * (v as u32 + 1) + step);
                }
            }
            *slot = code;
        }
        // The roll flows from right to left past now, its middle column (the owner's
        // word, 2026-12-27): at the frame the step in play changes every column before
        // now takes its right neighbor's last value, and now takes the Scope's at every
        // frame. The steps to come hold no cell.
        let moved = self.now[ROLL + 1] != self.last(ROLL + 1);
        let (scope, first) = (self.scope, self.frame <= 1);
        for (line, &now) in self.roll.iter_mut().zip(scope.iter()) {
            if first {
                line.fill(0);
            } else if moved {
                line.copy_within(1.., 0);
            }
            line[ROLL_STEPS - 1] = now;
        }
        Ok(())
    }

    /// A filter: its mode, the first of the four words its knob holds without
    /// case, or a lowpass; its cutoff, a note; and its resonance.
    fn filter(&mut self, c: usize) -> Result<(), String> {
        let col = address(1, c + 2).trim_end_matches('1').to_string();
        let at = |r: u32| format!("{col}{r}");
        let k = FILTERS + 1 + 3 * c;
        let mode = MODES[1..]
            .iter()
            .find(|m| self.is("Filters", &at(5), m))
            .unwrap_or(&MODES[0]);
        self.modes[c] = (*mode).to_string();
        self.now[k + 1] = self.knob("Filters", &at(6), 0.0, 135.0, 135.0)?;
        self.now[k + 2] = self.knob("Filters", &at(7), 0.0, 20.0, 0.0)?;
        Ok(())
    }

    /// A channel of the mixer: its pan, its dry level and its two sends.
    fn channel(&mut self, c: usize) -> Result<(), String> {
        let col = address(1, c + 2).trim_end_matches('1').to_string();
        let at = |r: u32| format!("{col}{r}");
        let k = MIXER + 1 + 4 * c;
        self.now[k] = self.knob("Mixer", &at(5), -1.0, 1.0, 0.0)?;
        self.now[k + 1] = self.knob("Mixer", &at(6), 0.0, 1.0, 1.0)?;
        self.now[k + 2] = self.knob("Mixer", &at(7), 0.0, 1.0, 0.0)?;
        self.now[k + 3] = self.knob("Mixer", &at(8), 0.0, 1.0, 0.0)?;
        Ok(())
    }

    /// The echo: its five knobs, and the left side's pan, the width less than 0.
    fn echo(&mut self) -> Result<(), String> {
        let b = ECHO;
        self.now[b + 1] = self.knob("Echo", "B4", 0.02, 2.0, 0.45)?;
        self.now[b + 2] = self.knob("Echo", "B5", 0.0, 0.9, 0.45)?;
        self.now[b + 3] = self.knob("Echo", "B6", 0.0, 135.0, 88.0)?;
        self.now[b + 4] = self.knob("Echo", "B7", 0.0, 1.0, 0.5)?;
        self.now[b + 5] = self.knob("Echo", "B8", 0.0, 1.0, 0.7)?;
        self.now[b + 6] = 0.0 - self.v(b + 5);
        Ok(())
    }

    /// The space: its five knobs, the left side's pan, and its six delays'
    /// times, each its time at a size of 1 times the size.
    fn space(&mut self) -> Result<(), String> {
        let b = SPACE;
        self.now[b + 1] = self.knob("Space", "B4", 0.25, 2.0, 1.5)?;
        self.now[b + 2] = self.knob("Space", "B5", 0.0, 0.97, 0.9)?;
        self.now[b + 3] = self.knob("Space", "B6", 0.0, 135.0, 100.0)?;
        self.now[b + 4] = self.knob("Space", "B7", 0.0, 1.0, 0.5)?;
        self.now[b + 5] = self.knob("Space", "B8", 0.0, 1.0, 0.8)?;
        self.now[b + 6] = 0.0 - self.v(b + 5);
        for (n, seconds) in SPACE_TIMES.iter().enumerate() {
            self.now[b + 7 + n] = seconds * self.v(b + 1);
        }
        Ok(())
    }

    /// A section's length as the form reads it: the whole bars its table's cell
    /// holds, from 1 to 256, or 8.
    fn section_bars(&mut self, section: f64) -> Result<f64, String> {
        Ok(self
            .number("Scenes", &address(8 + section as usize, 2))?
            .map_or(8.0, |n| held(1.0, 256.0, n.floor())))
    }

    /// A section's mark for macro k, from 1: the number its cell holds, from 0 to
    /// 1, or the middle.
    fn mark(&mut self, section: f64, k: usize) -> Result<f64, String> {
        Ok(self
            .number("Scenes", &address(8 + section as usize, 2 + k))?
            .map_or(0.5, |n| held(0.0, 1.0, n)))
    }

    /// The form: the bars into the section in play and its turn at the downbeat
    /// after its bars, the section, and the glide's part done, a sum of its frames'
    /// steps so that a glide retyped while it runs never jumps, eased by smoothstep;
    /// and each macro from where it stood at the turn to the section's mark.
    fn scenes(&mut self) -> Result<(), String> {
        let b = SCENES;
        self.now[b + 1] = self.trigger("Scenes", "B4")?;
        self.now[b + 2] = self.whole("Scenes", "B5", 1.0, 8.0, 1.0)?;
        self.now[b + 3] = self
            .number("Scenes", "B6")?
            .map_or(1200.0, |n| (held(0.0, 600.0, n) * RATE + 0.5).floor());
        self.now[b + 4] = if self.start() {
            1.0
        } else if self.v(b + 1) == 1.0 {
            if self.last(b + 4) >= self.section_bars(self.last(b + 6))? {
                1.0
            } else {
                self.last(b + 4) + 1.0
            }
        } else {
            self.last(b + 4)
        };
        self.now[b + 5] = if self.start() {
            0.0
        } else {
            bit(self.v(b + 1) == 1.0 && self.v(b + 4) == 1.0)
        };
        self.now[b + 6] = if self.start() {
            1.0
        } else if self.v(b + 5) == 1.0 {
            if self.last(b + 6) >= self.v(b + 2) {
                1.0
            } else {
                self.last(b + 6) + 1.0
            }
        } else {
            self.last(b + 6)
        };
        self.now[b + 7] = if self.start() || self.v(b + 3) <= 0.0 {
            1.0
        } else if self.v(b + 5) == 1.0 {
            0.0
        } else {
            1.0_f64.min(self.last(b + 7) + 1.0 / self.v(b + 3))
        };
        let p = self.v(b + 7);
        self.now[b + 8] = p * p * (3.0 - 2.0 * p);
        for k in 1..=4 {
            self.now[b + 8 + k] = if self.start() {
                self.mark(1.0, k)?
            } else if self.v(b + 5) == 1.0 {
                self.last(b + 12 + k)
            } else {
                self.last(b + 8 + k)
            };
            let (from, mark) = (self.v(b + 8 + k), self.mark(self.v(b + 6), k)?);
            self.now[b + 12 + k] = from + (mark - from) * self.v(b + 8);
        }
        Ok(())
    }

    /// The keyboard: its channel, its middle key and its bend's range; the key
    /// last pressed, the MidiIn sheet's second row as the port wrote it, or
    /// the middle key until it has; how far that stands from the middle key;
    /// how hard it is held, a gate while it is and a trigger at the frame a key
    /// is struck, the gate's rise or the key's change while it is held; the
    /// bend in semitones; and four knobs, each its controller's number and its
    /// value from 0 to 1.
    fn keyboard(&mut self) -> Result<(), String> {
        let b = KEYBOARD;
        self.now[b + 1] = self.whole("Keyboard", "B4", 0.0, 16.0, 0.0)?;
        self.now[b + 2] = self.whole("Keyboard", "B5", 0.0, 127.0, 60.0)?;
        self.now[b + 3] = self.knob("Keyboard", "B6", 0.0, 24.0, 2.0)?;
        let middle = self.v(b + 2);
        self.now[b + 4] = self.whole("MidiIn", "D2", 0.0, 127.0, middle)?;
        self.now[b + 5] = self.v(b + 4) - self.v(b + 2);
        self.now[b + 6] = self.knob("MidiIn", "D3", 0.0, 127.0, 0.0)? / 127.0;
        self.now[b + 7] = bit(self.v(b + 6) > 0.0);
        self.now[b + 8] = if self.start() {
            0.0
        } else {
            bit(self.v(b + 7) == 1.0
                && (self.last(b + 7) == 0.0 || self.v(b + 4) != self.last(b + 4)))
        };
        self.now[b + 9] = self.knob("MidiIn", "D4", -8192.0, 8191.0, 0.0)? / 8192.0 * self.v(b + 3);
        for (n, usual) in CONTROLLERS.iter().enumerate() {
            self.now[b + 10 + n] =
                self.whole("Keyboard", &address(7 + n, 2), 0.0, 127.0, *usual)?;
            self.now[b + 14 + n] =
                self.knob("MidiIn", &address(5 + n, 4), 0.0, 127.0, 0.0)? / 127.0;
        }
        Ok(())
    }

    /// An instrument of the MIDI port: its channel, its pitch, its gate, its
    /// hold in frames, its velocity and its controller; whether its gate opens
    /// at this frame, the frames left to hold, its key, the pitch while the
    /// gate is open and kept after, and its note, how hard, 0 for none, a note
    /// that still sounds when the gate opens let go for the frame; and its
    /// controller's value, -1 where its level holds no number.
    fn instrument(&mut self, c: usize) -> Result<(), String> {
        let col = address(1, c + 2).trim_end_matches('1').to_string();
        let at = |r: u32| format!("{col}{r}");
        let k = INSTRUMENTS + 1 + 11 * c;
        self.now[k] = self.whole("Instruments", &at(5), 1.0, 16.0, (c + 1) as f64)?;
        self.now[k + 1] = self.knob("Instruments", &at(6), 0.0, 127.0, 60.0)?;
        self.now[k + 2] = self.trigger("Instruments", &at(7))?;
        self.now[k + 3] = self.number("Instruments", &at(8))?.map_or(30.0, |n| {
            2.0_f64.max((held(0.0, 60.0, n) * RATE + 0.5).floor())
        });
        self.now[k + 4] = self.knob("Instruments", &at(9), 0.0, 1.0, 0.8)?;
        self.now[k + 5] = self.whole("Instruments", &at(10), 0.0, 127.0, 1.0)?;
        let open = self.v(k + 2) >= 0.5;
        self.now[k + 6] = bit(open && (self.start() || self.last(k + 2) < 0.5));
        self.now[k + 7] = if self.v(k + 6) == 1.0 {
            self.v(k + 3)
        } else if self.start() {
            0.0
        } else {
            0.0_f64.max(self.last(k + 7) - 1.0)
        };
        self.now[k + 8] = if self.start() || open {
            (self.v(k + 1) + 0.5).floor()
        } else {
            self.last(k + 8)
        };
        self.now[k + 9] = if self.v(k + 6) == 1.0 && !self.start() && self.last(k + 9) > 0.0 {
            0.0
        } else if open || self.v(k + 7) > 0.0 {
            1.0_f64.max((self.v(k + 4) * 127.0 + 0.5).floor())
        } else {
            0.0
        };
        self.now[k + 10] = self
            .number("Instruments", &at(11))?
            .map_or(-1.0, |n| (held(0.0, 1.0, n) * 127.0 + 0.5).floor());
        Ok(())
    }

    /// The MidiIn sheet's seven lanes as the keyboard writes them, rows 2 to
    /// 8: each its kind, its channel, none for every channel, and its number,
    /// none where its kind has none.
    pub fn midi_in_rows(&self) -> [(&'static str, Option<f64>, Option<f64>); 7] {
        let channel = Some(self.now[KEYBOARD + 1]).filter(|&c| c != 0.0);
        std::array::from_fn(|r| match r {
            0 => ("key", channel, None),
            1 => ("note", channel, None),
            2 => ("bend", channel, None),
            _ => ("control", channel, Some(self.now[KEYBOARD + 10 + r - 3])),
        })
    }

    /// The MidiOut sheet's eight lanes as the instruments write them, rows 2
    /// to 9, an instrument's note and then its controller: each its kind, its
    /// channel, its number and its value, none where nothing is sent.
    pub fn midi_out_rows(&self) -> [(&'static str, f64, f64, Option<f64>); 8] {
        std::array::from_fn(|r| {
            let k = INSTRUMENTS + 1 + 11 * (r / 2);
            if r % 2 == 0 {
                ("note", self.now[k], self.now[k + 8], Some(self.now[k + 9]))
            } else {
                let level = self.now[k + 10];
                (
                    "control",
                    self.now[k],
                    self.now[k + 5],
                    (level >= 0.0).then_some(level),
                )
            }
        })
    }

    /// The Audio sheet's four rows: each voice's wave, its note and its level.
    pub fn voice_rows(&self) -> [(String, f64, f64); 4] {
        std::array::from_fn(|c| {
            let r = VOICES + 2 + 5 * c;
            (self.waves[c].clone(), self.now[r + 3], self.now[r + 4])
        })
    }

    /// The Patch sheet's rows this hand computes, each with its value: every
    /// row but the voices' waves and the filters' modes, whose texts `waves`
    /// and `modes` hold.
    pub fn patch_rows(&self) -> Vec<(usize, f64)> {
        (1..PATCH_ROWS)
            .filter(|&r| !self.now[r].is_nan())
            .map(|r| (r, self.now[r]))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clock pulses at every ninth frame, counts its steps sixteen to a
    /// bar, and beats down at each bar's first step.
    #[test]
    fn the_clock_pulses_every_ninth_frame_sixteen_to_a_bar() {
        let mut r = Rack::load(12345);
        let mut pulses = Vec::new();
        for _ in 0..(9 * 16 * 2 + 1) {
            r.step();
            if r.get("pulse") == 1.0 {
                pulses.push((r.frame, r.get("step"), r.get("downbeat"), r.get("bars")));
            }
        }
        assert_eq!(pulses[0], (1, 1.0, 1.0, 1.0));
        assert_eq!(pulses[1], (10, 2.0, 0.0, 1.0));
        assert_eq!(pulses[16], (145, 1.0, 1.0, 2.0));
        assert_eq!(pulses.len(), 33);
    }

    /// The chords turn at every fourth bar, A minor first, over the four.
    #[test]
    fn the_chords_turn_every_four_bars() {
        let mut r = Rack::load(7);
        let bar = 9 * 16;
        let mut seen = Vec::new();
        for _ in 0..(bar * 17) {
            r.step();
            if r.get("downbeat") == 1.0 {
                seen.push(r.get("chord"));
            }
        }
        assert_eq!(
            seen,
            [1., 1., 1., 1., 2., 2., 2., 2., 3., 3., 3., 3., 4., 4., 4., 4., 1.]
        );
    }

    /// Every die stays inside Park and Miller's cycle, never 0, and every
    /// oscillator and every voltage inside 0 to 1.
    #[test]
    fn every_voltage_stays_in_its_range_over_ten_minutes() {
        let mut r = Rack::load(2_147_483_646);
        let voltages = [
            "lfo_1",
            "lfo_2",
            "lfo_3",
            "lfo_4",
            "env_1",
            "env_2",
            "env_3",
            "env_4",
            "chaos_x",
            "chaos_y",
            "chaos_z",
            "loop",
            "held_1",
            "held_2",
            "noise",
            "scene_density",
            "scene_bright",
            "scene_echo",
            "scene_space",
        ];
        for _ in 0..(60 * 600) {
            r.step();
            for name in voltages {
                let v = r.get(name);
                assert!((0.0..=1.0).contains(&v), "frame {}: {name} {v}", r.frame);
            }
            for (_, note, level) in &r.voice_rows() {
                assert!((0.0..=127.0).contains(note) && (0.0..=1.0).contains(level));
            }
            assert!(r.get("noise") > 0.0);
        }
    }

    /// The bells and the plucks sound, and every voice's note lands on a
    /// tone of the chord in play once it has glided there.
    #[test]
    fn the_four_voices_sound_and_land_on_the_chord() {
        let mut r = Rack::load(99);
        let mut struck = [0u32; 4];
        for _ in 0..(60 * 120) {
            r.step();
            for (v, (_, _, level)) in r.voice_rows().iter().enumerate() {
                if *level > 0.05 {
                    struck[v] += 1;
                }
            }
            let tones: Vec<f64> = (1..=8).map(|t| r.get(&format!("tone_{t}"))).collect();
            let (_, bell, _) = r.voice_rows()[2];
            assert!(tones.contains(&(bell - 12.0)), "the bell on a tone");
        }
        assert!(
            struck.iter().all(|&n| n > 100),
            "every voice sounds: {struck:?}"
        );
    }

    /// A cable is read as the formula syntax reads it: a sum and a product
    /// left to right, a sign, parentheses, `MIN`, `MAX` and `ABS`, a jack's
    /// name without case; and a reference to a cell, a comparison or a
    /// power is refused by name.
    #[test]
    fn a_cable_is_read_as_its_formula() {
        let j = |n: &str| Box::new(Expr::Jack(n.to_string()));
        let n = |x: f64| Box::new(Expr::Num(x));
        assert_eq!(
            read_cable("=0.4*(0.3+0.35*LFO_1+0.35*env_1)"),
            Ok(Expr::Bin(
                '*',
                n(0.4),
                Box::new(Expr::Bin(
                    '+',
                    Box::new(Expr::Bin(
                        '+',
                        n(0.3),
                        Box::new(Expr::Bin('*', n(0.35), j("lfo_1")))
                    )),
                    Box::new(Expr::Bin('*', n(0.35), j("env_1")))
                ))
            ))
        );
        assert_eq!(
            read_cable("=-tone_1-12"),
            Ok(Expr::Bin('-', Box::new(Expr::Neg(j("tone_1"))), n(12.0)))
        );
        assert_eq!(
            read_cable("=max(0.2, env_3)"),
            Ok(Expr::Call(
                "MAX".into(),
                vec![Expr::Num(0.2), Expr::Jack("env_3".into())]
            ))
        );
        for bad in [
            "=Voices!B7",
            "=B7*2",
            "=env_1^2",
            "=env_1>0.5",
            "=SIN(lfo_1)",
            "=(env_1",
        ] {
            assert!(read_cable(bad).is_err(), "{bad}");
        }
    }

    /// The form turns at the downbeat after its section's bars, the opening's
    /// sixteen at the default tempo, a bar 144 frames; each macro glides there over
    /// the glide's 1,200 frames from where it stood, eased; the sections in use
    /// cycle, a length typed as a word is 8 bars, and a glide of 0 is a jump.
    #[test]
    fn the_form_turns_at_its_bars_and_glides() {
        let row = |text: &str| -> Vec<Form> { vla_lang::reader::read_forms(text).expect("a row") };
        let mut r = Rack::load(3);
        let turn = 16 * 144 + 1;
        for _ in 0..turn - 1 {
            r.step();
        }
        assert_eq!((r.get("scene"), r.get("scene_density")), (1.0, 0.2));
        r.step();
        assert_eq!(
            (r.frame, r.get("scene"), r.now[SCENES + 7]),
            (turn, 2.0, 0.0)
        );
        assert_eq!(
            r.get("scene_density"),
            0.2,
            "the glide begins where it stood"
        );
        let eased = |p: f64| p * p * (3.0 - 2.0 * p);
        let mut p = 0.0_f64;
        for _ in 0..600 {
            r.step();
            p = 1.0_f64.min(p + 1.0 / 1200.0);
        }
        assert_eq!(
            (r.now[SCENES + 7], r.get("scene_density")),
            (p, 0.2 + (0.45 - 0.2) * eased(p)),
            "half way, the part done a sum of the frames' steps"
        );
        // The glide retyped while it runs, five seconds where it was twenty: what
        // is left goes at the new pace from where it stood, and nothing jumps.
        let before = r.get("scene_density");
        r.write(&row("(cell \"Scenes\" \"B6\" 5)"));
        r.step();
        p = 1.0_f64.min(p + 1.0 / 300.0);
        assert_eq!(r.now[SCENES + 7], p, "the new pace from where it stood");
        assert!(
            r.get("scene_density") - before < 0.002,
            "a glide retyped never jumps: {before} to {}",
            r.get("scene_density")
        );
        let mut left = 1;
        while p < 1.0 {
            r.step();
            p = 1.0_f64.min(p + 1.0 / 300.0);
            left += 1;
        }
        assert_eq!(
            (left, r.now[SCENES + 7], r.get("scene_density")),
            (151, 1.0, 0.45),
            "the glide done, what was left at the new pace: half of 300 frames and one more, the sum of its steps a rounding under 1 at the 150th"
        );
        // Two sections in use, the second's bars a word, 8, typed in its tenth
        // bar, and no glide: the form turns back to the opening at the next
        // downbeat, at a jump.
        while r.frame < turn + 9 * 144 {
            r.step();
        }
        r.write(&row("(cell \"Scenes\" \"B5\" 2)\n(cell \"Scenes\" \"B10\" \"long\")\n(cell \"Scenes\" \"B6\" 0)"));
        let next = turn + ((r.frame - turn) / 144 + 1) * 144;
        while r.frame < next - 1 {
            r.step();
        }
        assert_eq!(r.get("scene"), 2.0, "the second section, to its last frame");
        r.step();
        assert_eq!(
            (r.frame, r.get("scene"), r.get("scene_density")),
            (next, 1.0, 0.2),
            "the opening again at the next downbeat, at a jump"
        );
    }

    /// A cable may read a jack of a module the frame has not reached in the
    /// signal's order, the weather's speed from an oscillator; a circle is
    /// refused by name.
    #[test]
    fn a_cable_reads_any_jack_and_a_circle_is_refused() {
        let row = |text: &str| -> Vec<Form> { vla_lang::reader::read_forms(text).expect("a row") };
        let mut r = Rack::load(5);
        r.write(&row("(formula \"Chaos\" \"B4\" \"=0.001+0.004*lfo_1\")"));
        for _ in 0..600 {
            r.step();
        }
        assert_eq!(r.now[CHAOS + 1], 0.001 + 0.004 * r.get("lfo_1"));
        let mut c = Rack::load(5);
        c.write(&row("(formula \"Steps\" \"B4\" \"=gate_1\")"));
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| c.step()));
        assert!(caught.is_err(), "a circle through the tracker");
    }
}
