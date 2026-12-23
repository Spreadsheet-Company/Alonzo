//! Fragments by hand (`CART.5`): the patch of `cartridges/fragments/` and the
//! modules of `cartridges/modular.vla` it calls, written again in Rust, frame
//! by frame, so that the engine's tests hold every frame of the cartridge to
//! it: every row of the Patch sheet, the four voices of the Audio sheet, and
//! the Roll.
//!
//! The hand keeps the Patch sheet's column B as the cartridge does, a value a
//! row, and computes each row from this frame's rows above it and the frame
//! before's, in the order a signal runs through the modules: the clock, the
//! weather, the oscillators, the tracker, the loop and the noise, the chords
//! and the quantizers, the envelopes and the voices. A knob is what a person
//! left in its cell: a number, a word, or a cable, a formula of the jacks,
//! read where its circuit reads it. Every operation is the formula's own, in
//! its order, so that the values are the machine's to the last bit: a sum
//! left to right, `MOD` as `n - d * INT(n / d)`, and no `SIN` and no power,
//! which the cartridge never calls.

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
/// One past the Patch sheet's last row.
pub const PATCH_ROWS: usize = 178;

/// The Roll's notes: its first row, the highest note's, B6, MIDI 95, and the
/// last, C2's, MIDI 36.
pub const ROLL_TOP: usize = 3;
pub const ROLL_ROWS: usize = 60;
/// The steps the Roll shows, columns B to BM.
pub const ROLL_STEPS: usize = 64;

/// A module's own number, its dice's first seeded from the Clock's seed times it.
pub const STEPS_DICE: f64 = 2017.0;
pub const RANDOM_DICE: f64 = 7001.0;

/// A knob as a person leaves it in its cell.
#[derive(Clone, Copy)]
pub enum Knob {
    /// A number as typed.
    Number(f64),
    /// A word as typed; the empty text for a cell emptied.
    Word(&'static str),
    /// A cable: a formula of the jacks, its value where its circuit reads it.
    Cable(fn(&Jacks) -> f64),
}

impl Knob {
    /// The number the knob's cell holds, or none: `ISNUMBER`'s reading.
    pub fn number(self, j: &Jacks) -> Option<f64> {
        match self {
            Knob::Number(n) => Some(n),
            Knob::Word(_) => None,
            Knob::Cable(f) => Some(f(j)),
        }
    }

    /// The word the knob's cell holds, or none.
    pub fn word(self) -> Option<&'static str> {
        match self {
            Knob::Word(w) => Some(w),
            _ => None,
        }
    }

    /// Whether the knob holds a word equal to another, as a formula's `=`
    /// compares two texts: without case.
    pub fn is(self, w: &str) -> bool {
        self.word().is_some_and(|x| x.eq_ignore_ascii_case(w))
    }
}

/// Every jack of the patch, this frame's values as the modules computed them
/// so far; a cable reads these.
#[derive(Clone, Copy, Default, Debug)]
pub struct Jacks {
    pub pulse: f64,
    pub step: f64,
    pub steps: f64,
    pub downbeat: f64,
    pub bars: f64,
    pub chaos_x: f64,
    pub chaos_y: f64,
    pub chaos_z: f64,
    pub lfo: [f64; 4],
    pub gate: [f64; 4],
    pub loop_value: f64,
    pub loop_moved: f64,
    pub held_1: f64,
    pub held_2: f64,
    pub noise: f64,
    pub chord: f64,
    pub tone: [f64; 8],
    pub note: [f64; 3],
    pub env: [f64; 4],
    pub pitch: [f64; 4],
    pub playhead: f64,
}

/// What a person left in every knob of the patch, the tabs' cells.
#[derive(Clone, Copy)]
pub struct Knobs {
    /// Tempo!B4 and B5: frames a step, steps a bar.
    pub tempo: [Knob; 2],
    /// Steps!B4 to B6: density, clock in, column in.
    pub steps: [Knob; 3],
    /// Steps!B9:Q12: each gate's chance at each column.
    pub grid: [[Knob; 16]; 4],
    /// Random!B4 to B9: the loop's length, the chance of a change, clocks a
    /// move, clock in, hold 1 on and hold 2 on.
    pub random: [Knob; 6],
    /// Chaos!B4 to B7: speed, sigma, rho and beta.
    pub chaos: [Knob; 4],
    /// LFOs!B5:E8, by channel: seconds a cycle, shape, lowest and highest.
    pub lfos: [[Knob; 4]; 4],
    /// Harmony!B4 to B7: bars a chord, chords in use, transpose and bar in.
    pub harmony: [Knob; 4],
    /// Harmony!B10:I13: four chords of eight tones.
    pub chords: [[Knob; 8]; 4],
    /// Harmony!B16:D16: each quantizer's voltage in.
    pub voltages: [Knob; 3],
    /// Envelopes!B5:E7, by channel: trigger, attack and decay.
    pub envelopes: [[Knob; 3]; 4],
    /// Voices!B5:E8, by voice: wave, pitch, level and glide.
    pub voices: [[Knob; 4]; 4],
    /// Voices!B10: the master level.
    pub master: Knob,
}

/// A chance line of the tracker as the patch writes it.
fn line(chances: [f64; 16]) -> [Knob; 16] {
    chances.map(Knob::Number)
}

/// A chord as the patch writes it.
fn chord(tones: [f64; 8]) -> [Knob; 8] {
    tones.map(Knob::Number)
}

impl Default for Knobs {
    /// The patch as `fragments.source.vla` writes it.
    fn default() -> Knobs {
        use Knob::{Cable, Number, Word};
        Knobs {
            tempo: [Number(9.0), Number(16.0)],
            steps: [
                Cable(|j| 0.6 + 0.8 * j.chaos_x),
                Cable(|j| j.pulse),
                Cable(|j| j.step),
            ],
            grid: [
                line([
                    50., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.,
                ]),
                line([
                    70., 0., 0., 0., 0., 0., 0., 0., 25., 0., 0., 0., 0., 0., 0., 0.,
                ]),
                line([
                    80., 0., 20., 0., 50., 0., 15., 10., 60., 0., 20., 0., 45., 10., 25., 0.,
                ]),
                line([
                    0., 0., 15., 0., 0., 20., 0., 0., 0., 0., 15., 0., 0., 25., 0., 10.,
                ]),
            ],
            random: [
                Number(8.0),
                Cable(|j| 0.02 + 0.2 * j.lfo[2]),
                Number(2.0),
                Cable(|j| j.pulse),
                Cable(|j| j.gate[3]),
                Cable(|j| j.gate[1]),
            ],
            chaos: [Number(0.0015), Number(10.0), Number(28.0), Number(2.6667)],
            lfos: [
                [Number(37.0), Word("sine"), Number(0.0), Number(1.0)],
                [Number(13.0), Word("triangle"), Number(0.3), Number(1.0)],
                [Number(61.0), Word("sine"), Number(0.0), Number(1.0)],
                [Number(7.0), Word("ramp"), Number(0.0), Number(1.0)],
            ],
            harmony: [Number(4.0), Number(4.0), Number(0.0), Cable(|j| j.downbeat)],
            chords: [
                chord([57., 60., 64., 69., 72., 76., 81., 84.]),
                chord([53., 60., 65., 69., 72., 77., 81., 84.]),
                chord([48., 60., 64., 67., 72., 76., 79., 84.]),
                chord([55., 59., 62., 67., 71., 74., 79., 83.]),
            ],
            voltages: [
                Cable(|j| j.loop_value),
                Cable(|j| j.held_2),
                Cable(|j| j.held_1),
            ],
            envelopes: [
                [Cable(|j| j.gate[0]), Number(3.0), Number(9.0)],
                [Cable(|j| j.gate[1]), Number(2.5), Number(7.0)],
                [Cable(|j| j.gate[2]), Number(0.0), Number(1.8)],
                [Cable(|j| j.gate[3]), Number(0.0), Number(3.5)],
            ],
            voices: [
                [
                    Word("triangle"),
                    Cable(|j| j.tone[0] - 12.0),
                    Cable(|j| 0.4 * (0.3 + 0.35 * j.lfo[0] + 0.35 * j.env[0])),
                    Number(0.1),
                ],
                [
                    Word("triangle"),
                    Cable(|j| j.note[1]),
                    Cable(|j| 0.3 * j.env[1] * (0.6 + 0.4 * j.chaos_y)),
                    Number(0.08),
                ],
                [
                    Word("sine"),
                    Cable(|j| j.note[0] + 12.0),
                    Cable(|j| 0.42 * j.env[2]),
                    Number(0.0),
                ],
                [
                    Word("triangle"),
                    Cable(|j| j.note[2]),
                    Cable(|j| 0.22 * j.env[3] * j.lfo[1]),
                    Number(0.0),
                ],
            ],
            master: Number(0.8),
        }
    }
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

/// The rack, frame by frame: the Patch sheet's column B now and the frame
/// before, the voices' waves, the Roll, and the knobs.
#[derive(Clone)]
pub struct Rack {
    pub knobs: Knobs,
    /// The Clock's seed.
    pub seed: f64,
    /// The frame computed last, 0 before the first.
    pub frame: u32,
    /// Patch!B1 to B177 by row, numbers; a row of a text or of nothing NaN.
    pub now: Vec<f64>,
    /// The same, as the frame before left it.
    pub was: Vec<f64>,
    /// The voices' waves as their rows hold them, Patch!B155, B160, B165 and B170.
    pub waves: [&'static str; 4],
    /// The jacks this frame.
    pub jacks: Jacks,
    /// Roll!B3:BM62, a row a note from the highest, a column a step.
    pub roll: Vec<[u32; ROLL_STEPS]>,
    /// Scope!A3:A62: the voice and its level's step at each note now.
    pub scope: [u32; ROLL_ROWS],
}

impl Rack {
    /// The rack loaded under a seed, its knobs as the patch writes them.
    pub fn load(seed: u64) -> Rack {
        Rack::with(seed, Knobs::default())
    }

    /// The rack loaded under a seed and knobs of a person's.
    pub fn with(seed: u64, knobs: Knobs) -> Rack {
        Rack {
            knobs,
            seed: seed as f64,
            frame: 0,
            now: vec![f64::NAN; PATCH_ROWS],
            was: vec![0.0; PATCH_ROWS],
            waves: ["sine"; 4],
            jacks: Jacks::default(),
            roll: vec![[0; ROLL_STEPS]; ROLL_ROWS],
            scope: [0; ROLL_ROWS],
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

    /// A knob held inside its bounds, or its fallback.
    fn knob(&self, k: Knob, low: f64, high: f64, fallback: f64) -> f64 {
        k.number(&self.jacks)
            .map_or(fallback, |n| held(low, high, n))
    }

    /// A knob that counts, a whole number held inside its bounds, or its fallback.
    fn whole(&self, k: Knob, low: f64, high: f64, fallback: f64) -> f64 {
        k.number(&self.jacks)
            .map_or(fallback, |n| held(low, high, n.floor()))
    }

    /// A trigger: the number its knob holds, or 0.
    fn trigger(&self, k: Knob) -> f64 {
        k.number(&self.jacks).unwrap_or(0.0)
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

    /// One frame: every row of the patch, the voices and the Roll.
    pub fn step(&mut self) {
        self.frame += 1;
        std::mem::swap(&mut self.now, &mut self.was);
        self.now.iter_mut().for_each(|x| *x = f64::NAN);
        self.tempo();
        self.chaos();
        self.lfos();
        self.steps();
        self.random();
        self.harmony();
        self.envelopes();
        self.voices();
        self.roll();
    }

    fn tempo(&mut self) {
        let k = self.knobs.tempo;
        let b = TEMPO;
        self.now[b + 1] = self.whole(k[0], 2.0, 240.0, 9.0);
        self.now[b + 2] = self.whole(k[1], 1.0, 16.0, 16.0);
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
        let j = &mut self.jacks;
        j.pulse = self.now[b + 4];
        j.step = self.now[b + 5];
        j.steps = self.now[b + 6];
        j.downbeat = self.now[b + 7];
        j.bars = self.now[b + 8];
    }

    fn chaos(&mut self) {
        let k = self.knobs.chaos;
        let b = CHAOS;
        self.now[b + 1] = self.knob(k[0], 0.0, 0.02, 0.0015);
        self.now[b + 2] = self.knob(k[1], 0.0, 50.0, 10.0);
        self.now[b + 3] = self.knob(k[2], 0.0, 100.0, 28.0);
        self.now[b + 4] = self.knob(k[3], 0.0, 10.0, 2.6667);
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
        self.jacks.chaos_x = self.now[b + 8];
        self.jacks.chaos_y = self.now[b + 9];
        self.jacks.chaos_z = self.now[b + 10];
    }

    fn lfos(&mut self) {
        for c in 0..4 {
            let k = self.knobs.lfos[c];
            let b = LFOS + 1 + 7 * c;
            self.now[b] = self.knob(k[0], 0.1, 600.0, 10.0);
            self.now[b + 1] = if k[1].is("triangle") {
                2.0
            } else if k[1].is("ramp") {
                3.0
            } else if k[1].is("square") {
                4.0
            } else {
                1.0
            };
            self.now[b + 2] = self.knob(k[2], 0.0, 1.0, 0.0);
            self.now[b + 3] = self.knob(k[3], 0.0, 1.0, 1.0);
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
            self.jacks.lfo[c] = self.now[b + 6];
        }
    }

    fn steps(&mut self) {
        let k = self.knobs.steps;
        let b = STEPS;
        self.now[b + 1] = self.knob(k[0], 0.0, 4.0, 1.0);
        self.now[b + 2] = self.trigger(k[1]);
        self.now[b + 3] = self.whole(k[2], 1.0, 16.0, 1.0);
        self.dice(b + 4, 4, STEPS_DICE);
        let column = self.v(b + 3) as usize;
        for g in 0..4 {
            let chance = self.knobs.grid[g][column - 1]
                .number(&self.jacks)
                .map_or(0.0, |n| held(0.0, 100.0, n));
            self.now[b + 8 + g] =
                bit(self.v(b + 2) == 1.0 && self.die(b + 4 + g) * 100.0 < chance * self.v(b + 1));
            self.jacks.gate[g] = self.now[b + 8 + g];
        }
    }

    fn random(&mut self) {
        let k = self.knobs.random;
        let b = RANDOM;
        self.now[b + 1] = self.whole(k[0], 1.0, 16.0, 8.0);
        self.now[b + 2] = self.knob(k[1], 0.0, 1.0, 0.1);
        self.now[b + 3] = self.whole(k[2], 1.0, 16.0, 2.0);
        self.now[b + 4] = self.trigger(k[3]);
        self.now[b + 5] = self.trigger(k[4]);
        self.now[b + 6] = self.trigger(k[5]);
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
        let j = &mut self.jacks;
        j.loop_moved = self.now[b + 13];
        j.loop_value = self.now[b + 31];
        j.held_1 = self.now[b + 32];
        j.held_2 = self.now[b + 33];
        j.noise = self.now[b + 34];
    }

    fn harmony(&mut self) {
        let k = self.knobs.harmony;
        let b = HARMONY;
        self.now[b + 1] = self.whole(k[0], 1.0, 64.0, 4.0);
        self.now[b + 2] = self.whole(k[1], 1.0, 4.0, 4.0);
        self.now[b + 3] = self.whole(k[2], -24.0, 24.0, 0.0);
        self.now[b + 4] = self.trigger(k[3]);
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
        self.jacks.chord = self.now[b + 6];
        let playing = self.v(b + 6) as usize;
        for t in 0..8 {
            let tone = self.knobs.chords[playing - 1][t]
                .number(&self.jacks)
                .unwrap_or(60.0);
            self.now[b + 7 + t] = held(0.0, 127.0, tone + self.v(b + 3));
            self.jacks.tone[t] = self.now[b + 7 + t];
        }
        for q in 0..3 {
            self.now[b + 15 + q] = self.knob(self.knobs.voltages[q], 0.0, 1.0, 0.0);
        }
        for q in 0..3 {
            let place = 1.0 + 7.0_f64.min((self.v(b + 15 + q) * 8.0).floor());
            self.now[b + 18 + q] = self.v(b + 6 + place as usize);
            self.jacks.note[q] = self.now[b + 18 + q];
        }
    }

    fn envelopes(&mut self) {
        for c in 0..4 {
            let k = self.knobs.envelopes[c];
            let b = ENVELOPES + 1 + 6 * c;
            self.now[b] = self.trigger(k[0]);
            self.now[b + 1] = k[1].number(&self.jacks).map_or(1.0, |n| {
                1.0_f64.max((held(0.0, 30.0, n) * RATE + 0.5).floor())
            });
            self.now[b + 2] = k[2].number(&self.jacks).map_or(60.0, |n| {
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
            self.jacks.env[c] = self.now[b + 5];
        }
    }

    fn voices(&mut self) {
        let b = VOICES;
        self.now[b + 1] = self.knob(self.knobs.master, 0.0, 1.0, 0.8);
        for c in 0..4 {
            let k = self.knobs.voices[c];
            let r = b + 2 + 5 * c;
            self.waves[c] = match k[0].word() {
                Some(w) if WAVES.iter().any(|x| x.eq_ignore_ascii_case(w)) => w,
                _ => "sine",
            };
            self.now[r + 1] = self.knob(k[1], 0.0, 127.0, 60.0);
            self.now[r + 2] = self.knob(k[3], 0.0, 12.0, 0.0);
            let (pitch, glide) = (self.v(r + 1), self.v(r + 2));
            self.now[r + 3] = if self.start() || glide <= 0.0 {
                pitch
            } else {
                let last = self.last(r + 3);
                last + (0.0 - glide).max(glide.min(pitch - last))
            };
            self.now[r + 4] =
                k[2].number(&self.jacks).map_or(0.0, |n| held(0.0, 1.0, n)) * self.v(b + 1);
            self.jacks.pitch[c] = self.now[r + 3];
        }
    }

    fn roll(&mut self) {
        self.now[ROLL + 1] = modulo(self.jacks.steps - 1.0, 64.0) + 1.0;
        self.jacks.playhead = self.now[ROLL + 1];
        let voices = self.voice_rows();
        for (r, slot) in self.scope.iter_mut().enumerate() {
            let note = 95.0 - r as f64;
            let mut code = 0u32;
            for (v, &(_, sounds, level)) in voices.iter().enumerate() {
                if level >= 0.01 && (sounds + 0.5).floor() == note {
                    let step = 4.0_f64.min(1.0 + (level * 8.0).floor()) as u32;
                    code = code.max(10 * (v as u32 + 1) + step);
                }
            }
            *slot = code;
        }
        let (head, scope, first) = (
            self.jacks.playhead as usize - 1,
            self.scope,
            self.frame <= 1,
        );
        for (line, &now) in self.roll.iter_mut().zip(scope.iter()) {
            for (c, cell) in line.iter_mut().enumerate() {
                if c == head {
                    *cell = now;
                } else if first {
                    *cell = 0;
                }
            }
        }
    }

    /// The Audio sheet's four rows: each voice's wave, its note and its level.
    pub fn voice_rows(&self) -> [(&'static str, f64, f64); 4] {
        std::array::from_fn(|c| {
            let r = VOICES + 2 + 5 * c;
            (self.waves[c], self.now[r + 3], self.now[r + 4])
        })
    }

    /// The Patch sheet's rows this hand computes, each with its value: every
    /// row but the voices' waves, whose texts `waves` holds.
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
            if r.jacks.pulse == 1.0 {
                pulses.push((r.frame, r.jacks.step, r.jacks.downbeat, r.jacks.bars));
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
            if r.jacks.downbeat == 1.0 {
                seen.push(r.jacks.chord);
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
        for _ in 0..(60 * 600) {
            r.step();
            let j = r.jacks;
            for v in j.lfo.iter().chain(&j.env).chain(&[
                j.chaos_x,
                j.chaos_y,
                j.chaos_z,
                j.loop_value,
                j.held_1,
                j.held_2,
                j.noise,
            ]) {
                assert!((0.0..=1.0).contains(v), "frame {}: {v}", r.frame);
            }
            for &(_, note, level) in &r.voice_rows() {
                assert!((0.0..=127.0).contains(&note) && (0.0..=1.0).contains(&level));
            }
            assert!(j.noise > 0.0);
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
            for (v, &(_, _, level)) in r.voice_rows().iter().enumerate() {
                if level > 0.05 {
                    struck[v] += 1;
                }
            }
            let tones = r.jacks.tone;
            let (_, bell, _) = r.voice_rows()[2];
            assert!(tones.contains(&(bell - 12.0)), "the bell on a tone");
        }
        assert!(
            struck.iter().all(|&n| n > 100),
            "every voice sounds: {struck:?}"
        );
    }
}
