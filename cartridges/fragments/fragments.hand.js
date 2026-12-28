// SPDX-License-Identifier: 0BSD
// SPDX-FileCopyrightText: 2026 Spreadsheet Company
//
// cartridges/fragments/fragments.hand.js - Fragments by hand (CART.5's second slice), the page's own, a third beside
// the engine's module and the Rust one, engine/src/fragments.rs, of which it is the twin, line for line. A hand
// (ENGINE.16): the builder writes this file into the page as the block hand-fragments, a script the page runs where
// it stands, and it registers one constructor under its cartridge's name in window.AlonzoHands. The loop oracle's
// replay case answers it each frame of Fragments' committed replay and holds the frame to what it answers: every row
// of the Patch sheet it computes, the voices' waves, the Audio sheet's four voices, and the Roll whole at every 64th
// frame. Since the third slice the Patch sheet's blocks of the modules of sound too, the filters, the mixer, the echo and
// the space, whose rows the Nodes and Cables sheets read (version 12, the patch as a sheet), and the filters' modes.
// Since the fifth the MIDI port's two modules (version 14): the keyboard, whose rows read what the port wrote in the
// MidiIn sheet's lanes, a knob's cell as any other, and the four instruments, whose rows the MidiOut sheet's lanes
// read; and the lanes themselves, the keyboard's seven and the instruments' eight, at every frame.
//
// A knob is the cell a person types into, kept as the replay's rows leave it: a number, a word, or a cable, a formula
// the hand reads itself, sums, differences, products and quotients of numbers and jacks, a sign, MIN, MAX and ABS; a
// formula it reads not, a reference to a cell among them, throws by its words when its knob is read. A module is
// computed when its first jack is asked for, so a cable may read any jack the machine's graph lets it. Every operation
// is the formula's own, in its order, so the values are the machine's to the last bit.
(function (hands) {
  'use strict';
  var MODULUS = 2147483647, MULTIPLIER = 16807, RATE = 60;
  var TEMPO = 3, STEPS = 14, RANDOM = 27, CHAOS = 63, LFOS = 75, HARMONY = 105, ENVELOPES = 127, VOICES = 153, ROLL = 176;
  var FILTERS = 179, MIXER = 193, ECHO = 211, SPACE = 219, SCENES = 233, SPACE_TIMES = [0.0297, 0.0371, 0.0411, 0.0437, 0.0473, 0.0531];
  var KEYBOARD = 251, INSTRUMENTS = 270, CONTROLLERS = [1, 74, 71, 7];
  var PATCH_ROWS = 315, ROLL_TOP = 3, ROLL_ROWS = 60, ROLL_STEPS = 33, STEPS_DICE = 2017, RANDOM_DICE = 7001;
  var WAVES = ['sine', 'triangle', 'sawtooth', 'square'], MODES = ['lowpass', 'highpass', 'bandpass', 'notch'];
  // The knobs' cells as the patch writes them: a number, a word ('...) or a formula (=...).
  var PATCH = [
    ['Tempo', 'B4', '9'], ['Tempo', 'B5', '16'],
    ['Steps', 'B4', '=2*scene_density*(0.6+0.8*chaos_x)'], ['Steps', 'B5', '=pulse'], ['Steps', 'B6', '=step'],
    ['Random', 'B4', '8'], ['Random', 'B5', '=0.02+0.2*lfo_3'], ['Random', 'B6', '2'], ['Random', 'B7', '=pulse'],
    ['Random', 'B8', '=gate_4'], ['Random', 'B9', '=gate_2'],
    ['Chaos', 'B4', '0.0015'], ['Chaos', 'B5', '10'], ['Chaos', 'B6', '28'], ['Chaos', 'B7', '2.6667'],
    ['LFOs', 'B5', '37'], ['LFOs', 'B6', "'sine"], ['LFOs', 'B7', '0'], ['LFOs', 'B8', '1'],
    ['LFOs', 'C5', '13'], ['LFOs', 'C6', "'triangle"], ['LFOs', 'C7', '0.3'], ['LFOs', 'C8', '1'],
    ['LFOs', 'D5', '61'], ['LFOs', 'D6', "'sine"], ['LFOs', 'D7', '0'], ['LFOs', 'D8', '1'],
    ['LFOs', 'E5', '7'], ['LFOs', 'E6', "'ramp"], ['LFOs', 'E7', '0'], ['LFOs', 'E8', '1'],
    ['Harmony', 'B4', '4'], ['Harmony', 'B5', '4'], ['Harmony', 'B6', '=key_offset'], ['Harmony', 'B7', '=downbeat'],
    ['Harmony', 'B16', '=loop'], ['Harmony', 'C16', '=held_2'], ['Harmony', 'D16', '=held_1'],
    ['Envelopes', 'B5', '=gate_1'], ['Envelopes', 'C5', '=gate_2'], ['Envelopes', 'D5', '=gate_3'], ['Envelopes', 'E5', '=gate_4'],
    ['Envelopes', 'B6', '3'], ['Envelopes', 'B7', '9'], ['Envelopes', 'C6', '2.5'], ['Envelopes', 'C7', '7'],
    ['Envelopes', 'D6', '0'], ['Envelopes', 'D7', '1.8'], ['Envelopes', 'E6', '0'], ['Envelopes', 'E7', '3.5'],
    ['Voices', 'B5', "'sawtooth"], ['Voices', 'B6', '=tone_1-12'], ['Voices', 'B7', '=0.4*(0.3+0.35*lfo_1+0.35*env_1)'], ['Voices', 'B8', '0.1'],
    ['Voices', 'C5', "'sawtooth"], ['Voices', 'C6', '=note_b'], ['Voices', 'C7', '=0.3*env_2*(0.6+0.4*chaos_y)'], ['Voices', 'C8', '0.08'],
    ['Voices', 'D5', "'sine"], ['Voices', 'D6', '=note_a+12'], ['Voices', 'D7', '=0.42*env_3'], ['Voices', 'D8', '0'],
    ['Voices', 'E5', "'square"], ['Voices', 'E6', '=note_c'], ['Voices', 'E7', '=0.16*env_4*lfo_2'], ['Voices', 'E8', '0'],
    ['Voices', 'B10', '1'],
    ['Filters', 'B5', "'lowpass"], ['Filters', 'B6', '=pitch_1+6+24*scene_bright+26*lfo_1+24*knob_1'], ['Filters', 'B7', '3'],
    ['Filters', 'C5', "'lowpass"], ['Filters', 'C6', '=pitch_2+24*scene_bright+30*env_2+24*knob_1'], ['Filters', 'C7', '6'],
    ['Filters', 'D5', "'lowpass"], ['Filters', 'D6', '135'], ['Filters', 'D7', '0'],
    ['Filters', 'E5', "'lowpass"], ['Filters', 'E6', '=pitch_4+24*scene_bright+44*env_4-8+24*knob_1'], ['Filters', 'E7', '8'],
    ['Mixer', 'B5', '0'], ['Mixer', 'B6', '1'], ['Mixer', 'B7', '0'], ['Mixer', 'B8', '0.45'],
    ['Mixer', 'C5', '-0.35'], ['Mixer', 'C6', '0.8'], ['Mixer', 'C7', '0.2'], ['Mixer', 'C8', '0.7'],
    ['Mixer', 'D5', '0.4'], ['Mixer', 'D6', '0.6'], ['Mixer', 'D7', '0.55'], ['Mixer', 'D8', '0.8'],
    ['Mixer', 'E5', '=1.4*(lfo_2-0.65)'], ['Mixer', 'E6', '0.75'], ['Mixer', 'E7', '0.35'], ['Mixer', 'E8', '0.5'],
    ['Echo', 'B4', '0.45'], ['Echo', 'B5', '=0.25+0.4*scene_echo'], ['Echo', 'B6', '88'], ['Echo', 'B7', '=1.2*scene_echo'], ['Echo', 'B8', '0.7'],
    ['Space', 'B4', '1.5'], ['Space', 'B5', '=0.84+0.12*scene_space'], ['Space', 'B6', '100'], ['Space', 'B7', '=1.4*scene_space'], ['Space', 'B8', '0.8'],
    ['Scenes', 'B4', '=downbeat'], ['Scenes', 'B5', '6'], ['Scenes', 'B6', '20'],
    ['Keyboard', 'B4', '0'], ['Keyboard', 'B5', '60'], ['Keyboard', 'B6', '2'],
    ['Keyboard', 'B7', '1'], ['Keyboard', 'B8', '74'], ['Keyboard', 'B9', '71'], ['Keyboard', 'B10', '7'],
    ['Instruments', 'B5', '1'], ['Instruments', 'B6', '=tone_1-12'], ['Instruments', 'B7', '1'], ['Instruments', 'B8', '0.5'],
    ['Instruments', 'B9', '0.6'], ['Instruments', 'B10', '1'], ['Instruments', 'B11', '=0.3+0.35*lfo_1+0.35*env_1'],
    ['Instruments', 'C5', '2'], ['Instruments', 'C6', '=note_b'], ['Instruments', 'C7', '=gate_2'], ['Instruments', 'C8', '6'],
    ['Instruments', 'C9', '=0.5+0.3*chaos_y'], ['Instruments', 'C10', '1'], ['Instruments', 'C11', '=env_2'],
    ['Instruments', 'D5', '3'], ['Instruments', 'D6', '=note_a+12'], ['Instruments', 'D7', '=gate_3'], ['Instruments', 'D8', '0.4'],
    ['Instruments', 'D9', '=0.55+0.4*noise'], ['Instruments', 'D10', '1'], ['Instruments', 'D11', "'"],
    ['Instruments', 'E5', '4'], ['Instruments', 'E6', '=note_c'], ['Instruments', 'E7', '=gate_4'], ['Instruments', 'E8', '0.25'],
    ['Instruments', 'E9', '=0.4+0.5*lfo_2'], ['Instruments', 'E10', '1'], ['Instruments', 'E11', "'"]
  ];
  // The form's sections, Scenes!A9:F14, a section a line: its name, its bars, and its marks for the four macros.
  var SECTIONS = [
    ['opening', 16, [0.2, 0.3, 0.6, 0.8]], ['rising', 24, [0.45, 0.45, 0.5, 0.6]], ['full', 32, [0.7, 0.65, 0.4, 0.5]],
    ['bloom', 24, [0.6, 0.8, 0.7, 0.7]], ['thinning', 24, [0.35, 0.4, 0.6, 0.85]], ['night', 16, [0.15, 0.2, 0.8, 0.95]]
  ];
  var GRID = [
    [50, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [70, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0],
    [80, 0, 20, 0, 50, 0, 15, 10, 60, 0, 20, 0, 45, 10, 25, 0],
    [0, 0, 15, 0, 0, 20, 0, 0, 0, 0, 15, 0, 0, 25, 0, 10]
  ];
  var CHORDS = [
    [57, 60, 64, 69, 72, 76, 81, 84], [53, 60, 65, 69, 72, 77, 81, 84],
    [48, 60, 64, 67, 72, 76, 79, 84], [55, 59, 62, 67, 71, 74, 79, 83]
  ];

  // ---- a cable's formula, read ----
  function tokenize(s) {
    var out = [], i = 0, ch, start, t;
    while (i < s.length) {
      ch = s.charAt(i);
      if (ch === ' ') { i++; continue; }
      if (/[0-9]/.test(ch) || (ch === '.' && /[0-9]/.test(s.charAt(i + 1)))) {
        start = i;
        while (i < s.length && /[0-9.]/.test(s.charAt(i))) i++;
        if (i < s.length && /[eE]/.test(s.charAt(i))) {
          var j = i + 1;
          if (j < s.length && /[+-]/.test(s.charAt(j))) j++;
          if (j < s.length && /[0-9]/.test(s.charAt(j))) { i = j; while (i < s.length && /[0-9]/.test(s.charAt(i))) i++; }
        }
        t = s.slice(start, i);
        if (!/^(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$/.test(t)) throw new Error(s + ': ' + t + ' is no number');
        out.push({ num: Number(t) });
        continue;
      }
      if (/[A-Za-z_]/.test(ch)) {
        start = i;
        while (i < s.length && /[A-Za-z0-9_.]/.test(s.charAt(i))) i++;
        t = s.slice(start, i);
        if (/^[A-Za-z]{1,3}[0-9]+$/.test(t)) throw new Error(s + ': the hand reads no reference to a cell, ' + t);
        out.push({ name: t });
        continue;
      }
      if ('+-*/(),'.indexOf(ch) >= 0) { out.push({ op: ch }); i++; continue; }
      throw new Error(s + ': the hand reads no ' + JSON.stringify(ch));
    }
    return out;
  }
  function isOp(t, ops) { return !!t && t.op !== undefined && ops.indexOf(t.op) >= 0; }
  function readCable(text) {
    if (text.charAt(0) !== '=') throw new Error(text + ' is no formula');
    var t = tokenize(text.slice(1)), at = { i: 0 };
    var e = sum(t, at);
    if (at.i !== t.length) throw new Error(text + ': the hand reads no ' + JSON.stringify(t[at.i]) + ' here');
    return e;
  }
  function sum(t, at) {
    var e = product(t, at);
    while (isOp(t[at.i], '+-')) { var op = t[at.i].op; at.i++; e = { bin: op, a: e, b: product(t, at) }; }
    return e;
  }
  function product(t, at) {
    var e = sign(t, at);
    while (isOp(t[at.i], '*/')) { var op = t[at.i].op; at.i++; e = { bin: op, a: e, b: sign(t, at) }; }
    return e;
  }
  function sign(t, at) {
    if (isOp(t[at.i], '-')) { at.i++; return { neg: sign(t, at) }; }
    if (isOp(t[at.i], '+')) { at.i++; return sign(t, at); }
    return atom(t, at);
  }
  function atom(t, at) {
    var tok = t[at.i];
    if (!tok) throw new Error('a formula that ends too soon');
    at.i++;
    if (tok.num !== undefined) return { num: tok.num };
    if (tok.op === '(') {
      var e = sum(t, at);
      if (!isOp(t[at.i], ')')) throw new Error('a parenthesis left open');
      at.i++;
      return e;
    }
    if (tok.name !== undefined && isOp(t[at.i], '(')) {
      var f = tok.name.toUpperCase();
      if (['MIN', 'MAX', 'ABS'].indexOf(f) < 0) throw new Error('the hand reads no function ' + tok.name);
      at.i++;
      var args = [sum(t, at)];
      while (isOp(t[at.i], ',')) { at.i++; args.push(sum(t, at)); }
      if (!isOp(t[at.i], ')')) throw new Error(tok.name + '( left open');
      at.i++;
      return { call: f, args: args };
    }
    if (tok.name !== undefined) return { jack: tok.name.toLowerCase() };
    throw new Error('the hand reads no ' + JSON.stringify(tok.op) + ' here');
  }

  // ---- cells and places ----
  function colName(c) { var s = ''; while (c > 0) { var d = (c - 1) % 26; s = String.fromCharCode(65 + d) + s; c = Math.floor((c - 1) / 26); } return s; }
  function address(row, column) { return colName(column) + row; }
  function place(addr) {
    var m = /^\$?([A-Za-z]+)\$?(\d+)$/.exec(addr);
    if (!m) return null;
    var c = 0, L = m[1].toUpperCase();
    for (var i = 0; i < L.length; i++) c = c * 26 + (L.charCodeAt(i) - 64);
    return [+m[2], c];
  }
  function key(sheet, addr) { return sheet.toLowerCase() + '!' + addr.replace(/\$/g, '').toUpperCase(); }
  function modulo(n, d) { return n - d * Math.floor(n / d); }
  function held(low, high, x) { return Math.max(low, Math.min(high, x)); }
  function bit(b) { return b ? 1 : 0; }

  // ---- the units a frame is computed in, each when its first jack is asked for ----
  var TEMPO_UNIT = 0, CHAOS_UNIT = 1, LFO_UNIT = 2, STEPS_UNIT = 6, RANDOM_UNIT = 7, HARMONY_UNIT = 8, QUANTIZER_UNIT = 9;
  var ENVELOPE_UNIT = 12, MASTER_UNIT = 16, VOICE_UNIT = 17, ROLL_UNIT = 21, FILTER_UNIT = 22, MIXER_UNIT = 26, ECHO_UNIT = 30, SPACE_UNIT = 31, SCENES_UNIT = 32;
  var KEYBOARD_UNIT = 33, INSTRUMENT_UNIT = 34, UNITS = INSTRUMENT_UNIT + 4;
  function unitName(u) {
    if (u === TEMPO_UNIT) return 'the clock';
    if (u === CHAOS_UNIT) return 'the weather';
    if (u >= 2 && u <= 5) return 'oscillator ' + (u - LFO_UNIT + 1);
    if (u === STEPS_UNIT) return 'the tracker';
    if (u === RANDOM_UNIT) return 'the loop and the noise';
    if (u === HARMONY_UNIT) return 'the chords';
    if (u >= 9 && u <= 11) return 'quantizer ' + (u - QUANTIZER_UNIT + 1);
    if (u >= 12 && u <= 15) return 'envelope ' + (u - ENVELOPE_UNIT + 1);
    if (u === MASTER_UNIT) return 'the master';
    if (u >= 17 && u <= 20) return 'voice ' + (u - VOICE_UNIT + 1);
    if (u === ROLL_UNIT) return 'the Roll';
    if (u >= 22 && u <= 25) return 'filter ' + (u - FILTER_UNIT + 1);
    if (u >= 26 && u <= 29) return 'the mixer\'s channel ' + (u - MIXER_UNIT + 1);
    if (u === ECHO_UNIT) return 'the echo';
    if (u === SPACE_UNIT) return 'the space';
    if (u === SCENES_UNIT) return 'the form';
    return u === KEYBOARD_UNIT ? 'the keyboard' : 'instrument ' + (u - INSTRUMENT_UNIT + 1);
  }
  var JACKS = {
    pulse: [TEMPO_UNIT, TEMPO + 4], step: [TEMPO_UNIT, TEMPO + 5], steps: [TEMPO_UNIT, TEMPO + 6], downbeat: [TEMPO_UNIT, TEMPO + 7], bars: [TEMPO_UNIT, TEMPO + 8],
    chaos_x: [CHAOS_UNIT, CHAOS + 8], chaos_y: [CHAOS_UNIT, CHAOS + 9], chaos_z: [CHAOS_UNIT, CHAOS + 10],
    loop: [RANDOM_UNIT, RANDOM + 31], loop_moved: [RANDOM_UNIT, RANDOM + 13], held_1: [RANDOM_UNIT, RANDOM + 32], held_2: [RANDOM_UNIT, RANDOM + 33], noise: [RANDOM_UNIT, RANDOM + 34],
    chord: [HARMONY_UNIT, HARMONY + 6], note_a: [QUANTIZER_UNIT, HARMONY + 18], note_b: [QUANTIZER_UNIT + 1, HARMONY + 19], note_c: [QUANTIZER_UNIT + 2, HARMONY + 20],
    playhead: [ROLL_UNIT, ROLL + 1], scene: [SCENES_UNIT, SCENES + 6],
    scene_density: [SCENES_UNIT, SCENES + 13], scene_bright: [SCENES_UNIT, SCENES + 14], scene_echo: [SCENES_UNIT, SCENES + 15], scene_space: [SCENES_UNIT, SCENES + 16],
    key_note: [KEYBOARD_UNIT, KEYBOARD + 4], key_offset: [KEYBOARD_UNIT, KEYBOARD + 5], key_velocity: [KEYBOARD_UNIT, KEYBOARD + 6],
    key_gate: [KEYBOARD_UNIT, KEYBOARD + 7], key_trigger: [KEYBOARD_UNIT, KEYBOARD + 8], key_bend: [KEYBOARD_UNIT, KEYBOARD + 9]
  };
  for (var c4 = 0; c4 < 4; c4++) {
    JACKS['knob_' + (c4 + 1)] = [KEYBOARD_UNIT, KEYBOARD + 14 + c4];
    JACKS['lfo_' + (c4 + 1)] = [LFO_UNIT + c4, LFOS + 1 + 7 * c4 + 6];
    JACKS['gate_' + (c4 + 1)] = [STEPS_UNIT, STEPS + 8 + c4];
    JACKS['env_' + (c4 + 1)] = [ENVELOPE_UNIT + c4, ENVELOPES + 1 + 6 * c4 + 5];
    JACKS['pitch_' + (c4 + 1)] = [VOICE_UNIT + c4, VOICES + 2 + 5 * c4 + 3];
  }
  for (var t8 = 0; t8 < 8; t8++) JACKS['tone_' + (t8 + 1)] = [HARMONY_UNIT, HARMONY + 7 + t8];

  // ---- the rack ----
  function FragmentsHand(seed) {
    this.seed = seed; this.at = 0; this.cells = {}; this.rowsRead = 0; this.cables = 0;
    this.now = []; this.was = []; this.waves = ['sine', 'sine', 'sine', 'sine']; this.modes = [MODES[0], MODES[0], MODES[0], MODES[0]]; this.roll = []; this.scope = []; this.status = [];
    for (var r = 0; r < PATCH_ROWS; r++) { this.now.push(NaN); this.was.push(0); }
    for (var n = 0; n < ROLL_ROWS; n++) { var line = []; for (var s = 0; s < ROLL_STEPS; s++) line.push(0); this.roll.push(line); this.scope.push(0); }
    for (var i = 0; i < PATCH.length; i++) {
      var p = PATCH[i], typed = p[2];
      if (typed.charAt(0) === "'") this.cells[key(p[0], p[1])] = { text: typed.slice(1) };
      else if (typed.charAt(0) === '=') this.cells[key(p[0], p[1])] = this.cable(typed);
      else this.cells[key(p[0], p[1])] = { num: Number(typed) };
    }
    for (var g = 0; g < 4; g++) for (var cc = 0; cc < 16; cc++) this.cells[key('Steps', address(9 + g, 2 + cc))] = { num: GRID[g][cc] };
    for (var k = 0; k < 4; k++) for (var tt = 0; tt < 8; tt++) this.cells[key('Harmony', address(10 + k, 2 + tt))] = { num: CHORDS[k][tt] };
    for (var s = 0; s < SECTIONS.length; s++) {
      this.cells[key('Scenes', address(9 + s, 1))] = { text: SECTIONS[s][0] };
      this.cells[key('Scenes', address(9 + s, 2))] = { num: SECTIONS[s][1] };
      for (var mk = 0; mk < 4; mk++) this.cells[key('Scenes', address(9 + s, 3 + mk))] = { num: SECTIONS[s][2][mk] };
    }
  }
  // A formula kept with what the hand read in it, or why it read nothing.
  FragmentsHand.prototype.cable = function (text) {
    try { return { formula: text, expr: readCable(text) }; } catch (e) { return { formula: text, why: e.message }; }
  };
  // What a person wrote before a frame, as the replay holds it: each cell, formula or empty row's cells, a range's every
  // cell, kept as its knob; the Clock's seed. Any other row, the Input sheet's, leaves the rack as it stands.
  FragmentsHand.prototype.write = function (rows) {
    for (var i = 0; i < rows.length; i++) {
      var row = rows[i];
      if (!Array.isArray(row) || !row[0] || typeof row[1] !== 'string' || typeof row[2] !== 'string') continue;
      var kind = row[0].sym, v = null, x = row[3];
      if (kind === 'cell' && x !== undefined) {
        if (x && typeof x === 'object' && x.num !== undefined) v = { num: +x.num };
        else if (typeof x === 'string') v = { text: x };
        else if (x && typeof x === 'object' && x.sym !== undefined) v = { text: x.sym };
        else v = { text: '' };
      } else if (kind === 'formula' && typeof x === 'string') { v = this.cable(x); this.cables++; }
      else if (kind === 'empty' && x === undefined) v = { text: '' };
      else continue;
      this.rowsRead++;
      if (row[1].toLowerCase() === 'clock' && row[2].toUpperCase() === 'B3') { if (v.num !== undefined) this.seed = v.num; continue; }
      var ends = row[2].split(':'), a = place(ends[0]), b = place(ends[1] || ends[0]);
      if (!a || !b) continue;
      for (var r = Math.min(a[0], b[0]); r <= Math.max(a[0], b[0]); r++)
        for (var c = Math.min(a[1], b[1]); c <= Math.max(a[1], b[1]); c++) this.cells[key(row[1], address(r, c))] = v;
    }
  };
  FragmentsHand.prototype.start = function () { return this.at === 1; };
  FragmentsHand.prototype.v = function (r) { return this.now[r]; };
  FragmentsHand.prototype.last = function (r) { return this.was[r]; };
  FragmentsHand.prototype.jack = function (name) {
    var j = JACKS[name.toLowerCase()];
    if (!j) return null;
    this.ensure(j[0]);
    return this.now[j[1]];
  };
  FragmentsHand.prototype.evalExpr = function (e) {
    var v;
    if (e.num !== undefined) v = e.num;
    else if (e.jack !== undefined) v = this.jack(e.jack);
    else if (e.neg !== undefined) { var x = this.evalExpr(e.neg); v = x === null ? null : -x; }
    else if (e.bin !== undefined) {
      var p = this.evalExpr(e.a), q = this.evalExpr(e.b);
      if (p === null || q === null) v = null;
      else if (e.bin === '+') v = p + q;
      else if (e.bin === '-') v = p - q;
      else if (e.bin === '*') v = p * q;
      else v = q !== 0 ? p / q : null;
    } else {
      var vals = [];
      for (var i = 0; i < e.args.length; i++) vals.push(this.evalExpr(e.args[i]));
      if (vals.some(function (w) { return w === null; })) v = null;
      else if (e.call === 'MIN') v = vals.reduce(function (m, w) { return Math.min(m, w); });
      else if (e.call === 'MAX') v = vals.reduce(function (m, w) { return Math.max(m, w); });
      else v = vals.length === 1 ? Math.abs(vals[0]) : null;
    }
    return v !== null && isFinite(v) ? v : null;
  };
  // ISNUMBER's reading of a knob's cell: its number, a cable's value, or null.
  FragmentsHand.prototype.number = function (sheet, addr) {
    var c = this.cells[key(sheet, addr)];
    if (!c) return null;
    if (c.num !== undefined) return c.num;
    if (c.formula !== undefined) {
      if (c.why) throw new Error(sheet + '!' + addr + ' holds ' + c.formula + ': ' + c.why);
      return this.evalExpr(c.expr);
    }
    return null;
  };
  FragmentsHand.prototype.word = function (sheet, addr) { var c = this.cells[key(sheet, addr)]; return c && c.text !== undefined ? c.text : null; };
  FragmentsHand.prototype.is = function (sheet, addr, w) { var x = this.word(sheet, addr); return x !== null && x.toLowerCase() === w; };
  FragmentsHand.prototype.knob = function (sheet, addr, low, high, fallback) { var n = this.number(sheet, addr); return n === null ? fallback : held(low, high, n); };
  FragmentsHand.prototype.whole = function (sheet, addr, low, high, fallback) { var n = this.number(sheet, addr); return n === null ? fallback : held(low, high, Math.floor(n)); };
  FragmentsHand.prototype.trigger = function (sheet, addr) { var n = this.number(sheet, addr); return n === null ? 0 : n; };
  FragmentsHand.prototype.dice = function (row, count, module) {
    this.now[row] = this.start() ? modulo(this.seed * module, MODULUS) : modulo(this.last(row + count - 1) * MULTIPLIER, MODULUS);
    for (var d = 1; d < count; d++) this.now[row + d] = modulo(this.v(row + d - 1) * MULTIPLIER, MODULUS);
  };
  FragmentsHand.prototype.die = function (row) { return this.v(row) / MODULUS; };
  FragmentsHand.prototype.ensure = function (u) {
    if (this.status[u] === 2) return;
    if (this.status[u] === 1) throw new Error('a cable reads ' + unitName(u) + ' while it is being computed: a circle, or two of its own jacks the hand computes as one');
    this.status[u] = 1;
    if (u === TEMPO_UNIT) this.tempo();
    else if (u === CHAOS_UNIT) this.chaos();
    else if (u >= 2 && u <= 5) this.lfo(u - LFO_UNIT);
    else if (u === STEPS_UNIT) this.steps();
    else if (u === RANDOM_UNIT) this.random();
    else if (u === HARMONY_UNIT) this.harmony();
    else if (u >= 9 && u <= 11) this.quantizer(u - QUANTIZER_UNIT);
    else if (u >= 12 && u <= 15) this.envelope(u - ENVELOPE_UNIT);
    else if (u === MASTER_UNIT) this.master();
    else if (u >= 17 && u <= 20) this.voice(u - VOICE_UNIT);
    else if (u === ROLL_UNIT) this.rollUnit();
    else if (u >= 22 && u <= 25) this.filter(u - FILTER_UNIT);
    else if (u >= 26 && u <= 29) this.channel(u - MIXER_UNIT);
    else if (u === ECHO_UNIT) this.echo();
    else if (u === SPACE_UNIT) this.space();
    else if (u === SCENES_UNIT) this.scenes();
    else if (u === KEYBOARD_UNIT) this.keyboard();
    else this.instrument(u - INSTRUMENT_UNIT);
    this.status[u] = 2;
  };
  FragmentsHand.prototype.step = function () {
    this.at++;
    var w = this.was; this.was = this.now; this.now = w;
    for (var r = 0; r < PATCH_ROWS; r++) this.now[r] = NaN;
    this.status = []; for (var u = 0; u < UNITS; u++) this.status.push(0);
    for (var v = 0; v < UNITS; v++) this.ensure(v);
  };
  FragmentsHand.prototype.tempo = function () {
    var b = TEMPO;
    this.now[b + 1] = this.whole('Tempo', 'B4', 2, 240, 9);
    this.now[b + 2] = this.whole('Tempo', 'B5', 1, 16, 16);
    this.now[b + 3] = this.start() || this.last(b + 3) + 1 >= this.v(b + 1) ? 0 : this.last(b + 3) + 1;
    this.now[b + 4] = bit(this.v(b + 3) === 0);
    this.now[b + 5] = this.start() ? 1 : (this.v(b + 4) === 1 ? (this.last(b + 5) >= this.v(b + 2) ? 1 : this.last(b + 5) + 1) : this.last(b + 5));
    this.now[b + 6] = this.start() ? 1 : this.last(b + 6) + this.v(b + 4);
    this.now[b + 7] = bit(this.v(b + 4) === 1 && this.v(b + 5) === 1);
    this.now[b + 8] = this.start() ? 1 : this.last(b + 8) + this.v(b + 7);
    this.now[b + 9] = 3600 / this.v(b + 1);
  };
  FragmentsHand.prototype.chaos = function () {
    var b = CHAOS;
    this.now[b + 1] = this.knob('Chaos', 'B4', 0, 0.02, 0.0015);
    this.now[b + 2] = this.knob('Chaos', 'B5', 0, 50, 10);
    this.now[b + 3] = this.knob('Chaos', 'B6', 0, 100, 28);
    this.now[b + 4] = this.knob('Chaos', 'B7', 0, 10, 2.6667);
    var speed = this.v(b + 1), sigma = this.v(b + 2), rho = this.v(b + 3), beta = this.v(b + 4);
    var x = this.last(b + 5), y = this.last(b + 6), z = this.last(b + 7);
    if (this.start()) { this.now[b + 5] = 1 + modulo(this.seed, 1000) / 1000; this.now[b + 6] = 1; this.now[b + 7] = 20; }
    else {
      this.now[b + 5] = held(-100, 100, x + speed * sigma * (y - x));
      this.now[b + 6] = held(-100, 100, y + speed * (x * (rho - z) - y));
      this.now[b + 7] = held(-100, 100, z + speed * (x * y - beta * z));
    }
    this.now[b + 8] = held(0, 1, (this.v(b + 5) + 20) / 40);
    this.now[b + 9] = held(0, 1, (this.v(b + 6) + 27) / 54);
    this.now[b + 10] = held(0, 1, (this.v(b + 7) - 2) / 46);
  };
  FragmentsHand.prototype.lfo = function (c) {
    var col = colName(c + 2), b = LFOS + 1 + 7 * c;
    this.now[b] = this.knob('LFOs', col + 5, 0.1, 600, 10);
    this.now[b + 1] = this.is('LFOs', col + 6, 'triangle') ? 2 : (this.is('LFOs', col + 6, 'ramp') ? 3 : (this.is('LFOs', col + 6, 'square') ? 4 : 1));
    this.now[b + 2] = this.knob('LFOs', col + 7, 0, 1, 0);
    this.now[b + 3] = this.knob('LFOs', col + 8, 0, 1, 1);
    this.now[b + 4] = this.start() ? c / 4 : modulo(this.last(b + 4) + 1 / (RATE * this.v(b)), 1);
    var p = this.v(b + 4);
    this.now[b + 5] = 16 * p * (1 - p) / (5 - 4 * p * (1 - p));
    var bump = this.v(b + 5), shape = this.v(b + 1), shaped;
    if (shape === 2) shaped = 1 - Math.abs(2 * p - 1);
    else if (shape === 3) shaped = p;
    else if (shape === 4) shaped = p < 0.5 ? 0 : 1;
    else shaped = bump * bump;
    var low = this.v(b + 2), high = this.v(b + 3);
    this.now[b + 6] = low + (high - low) * shaped;
  };
  FragmentsHand.prototype.steps = function () {
    var b = STEPS;
    this.now[b + 1] = this.knob('Steps', 'B4', 0, 4, 1);
    this.now[b + 2] = this.trigger('Steps', 'B5');
    this.now[b + 3] = this.whole('Steps', 'B6', 1, 16, 1);
    this.dice(b + 4, 4, STEPS_DICE);
    var column = this.v(b + 3);
    for (var g = 0; g < 4; g++) {
      var n = this.number('Steps', address(9 + g, 1 + column)), chance = n === null ? 0 : held(0, 100, n);
      this.now[b + 8 + g] = bit(this.v(b + 2) === 1 && this.die(b + 4 + g) * 100 < chance * this.v(b + 1));
    }
  };
  FragmentsHand.prototype.random = function () {
    var b = RANDOM;
    this.now[b + 1] = this.whole('Random', 'B4', 1, 16, 8);
    this.now[b + 2] = this.knob('Random', 'B5', 0, 1, 0.1);
    this.now[b + 3] = this.whole('Random', 'B6', 1, 16, 2);
    this.now[b + 4] = this.trigger('Random', 'B7');
    this.now[b + 5] = this.trigger('Random', 'B8');
    this.now[b + 6] = this.trigger('Random', 'B9');
    this.dice(b + 7, 5, RANDOM_DICE);
    this.now[b + 12] = this.start() ? 0 : (this.v(b + 4) === 1 ? (this.last(b + 12) + 1 >= this.v(b + 3) ? 0 : this.last(b + 12) + 1) : this.last(b + 12));
    this.now[b + 13] = bit(this.v(b + 4) === 1 && this.v(b + 12) === 0);
    this.now[b + 14] = this.start() ? 1 : (this.v(b + 13) === 1 ? modulo(this.last(b + 14), this.v(b + 1)) + 1 : this.last(b + 14));
    for (var i = 1; i <= 16; i++) {
      var row = b + 14 + i;
      if (this.start()) this.now[row] = modulo(this.seed * (7919 * i + 1), MODULUS) / MODULUS;
      else if (this.v(b + 13) === 1 && this.v(b + 14) === i && this.die(b + 7) < this.v(b + 2)) this.now[row] = this.die(b + 8);
      else this.now[row] = this.last(row);
    }
    this.now[b + 31] = this.v(b + 14 + this.v(b + 14));
    this.now[b + 32] = this.start() ? 0.5 : (this.v(b + 5) === 1 ? this.die(b + 9) : this.last(b + 32));
    this.now[b + 33] = this.start() ? 0.5 : (this.v(b + 6) === 1 ? this.die(b + 10) : this.last(b + 33));
    this.now[b + 34] = this.die(b + 11);
  };
  FragmentsHand.prototype.harmony = function () {
    var b = HARMONY;
    this.now[b + 1] = this.whole('Harmony', 'B4', 1, 64, 4);
    this.now[b + 2] = this.whole('Harmony', 'B5', 1, 4, 4);
    this.now[b + 3] = this.whole('Harmony', 'B6', -24, 24, 0);
    this.now[b + 4] = this.trigger('Harmony', 'B7');
    this.now[b + 5] = this.start() ? 1 : (this.v(b + 4) === 1 ? (this.last(b + 5) >= this.v(b + 1) ? 1 : this.last(b + 5) + 1) : this.last(b + 5));
    this.now[b + 6] = this.start() ? 1 : (this.v(b + 4) === 1 && this.v(b + 5) === 1 ? (this.last(b + 6) >= this.v(b + 2) ? 1 : this.last(b + 6) + 1) : this.last(b + 6));
    var playing = this.v(b + 6);
    for (var t = 0; t < 8; t++) {
      var n = this.number('Harmony', address(9 + playing, 2 + t)), tone = n === null ? 60 : n;
      this.now[b + 7 + t] = held(0, 127, tone + this.v(b + 3));
    }
  };
  FragmentsHand.prototype.quantizer = function (q) {
    this.ensure(HARMONY_UNIT);
    var b = HARMONY;
    this.now[b + 15 + q] = this.knob('Harmony', address(16, 2 + q), 0, 1, 0);
    var at = 1 + Math.min(7, Math.floor(this.v(b + 15 + q) * 8));
    this.now[b + 18 + q] = this.v(b + 6 + at);
  };
  FragmentsHand.prototype.envelope = function (c) {
    var col = colName(c + 2), b = ENVELOPES + 1 + 6 * c, n;
    this.now[b] = this.trigger('Envelopes', col + 5);
    n = this.number('Envelopes', col + 6);
    this.now[b + 1] = n === null ? 1 : Math.max(1, Math.floor(held(0, 30, n) * RATE + 0.5));
    n = this.number('Envelopes', col + 7);
    this.now[b + 2] = n === null ? 60 : Math.max(1, Math.floor(held(0, 60, n) * RATE + 0.5));
    this.now[b + 3] = this.v(b) >= 0.5 ? 0 : (this.start() ? 1000000000 : Math.min(1000000000, this.last(b + 3) + 1));
    var attack = this.v(b + 1), decay = this.v(b + 2), age = this.v(b + 3);
    this.now[b + 4] = age < attack ? 1 : Math.max(0, 1 - (age - attack) / decay);
    var before = this.start() ? 0 : this.last(b + 5);
    this.now[b + 5] = age < attack ? before + (1 - before) / (attack - age) : this.v(b + 4) * this.v(b + 4);
  };
  FragmentsHand.prototype.master = function () { this.now[VOICES + 1] = this.knob('Voices', 'B10', 0, 1, 0.8); };
  FragmentsHand.prototype.voice = function (c) {
    this.ensure(MASTER_UNIT);
    var col = colName(c + 2), r = VOICES + 2 + 5 * c, w = this.word('Voices', col + 5);
    this.waves[c] = w !== null && WAVES.indexOf(w.toLowerCase()) >= 0 ? w : 'sine';
    this.now[r + 1] = this.knob('Voices', col + 6, 0, 127, 60);
    this.now[r + 2] = this.knob('Voices', col + 8, 0, 12, 0);
    var pitch = this.v(r + 1), glide = this.v(r + 2);
    if (this.start() || glide <= 0) this.now[r + 3] = pitch;
    else { var last = this.last(r + 3); this.now[r + 3] = last + Math.max(0 - glide, Math.min(glide, pitch - last)); }
    var n = this.number('Voices', col + 7);
    this.now[r + 4] = (n === null ? 0 : held(0, 1, n)) * this.v(VOICES + 1);
  };
  FragmentsHand.prototype.rollUnit = function () {
    for (var v = 0; v < 4; v++) this.ensure(VOICE_UNIT + v);
    var steps = this.jack('steps');
    this.now[ROLL + 1] = modulo(steps - 1, 64) + 1;
    for (var r = 0; r < ROLL_ROWS; r++) {
      var note = 95 - r, code = 0;
      for (var k = 0; k < 4; k++) {
        var vr = VOICES + 2 + 5 * k, sounds = this.now[vr + 3], level = this.now[vr + 4];
        if (level >= 0.01 && Math.floor(sounds + 0.5) === note) code = Math.max(code, 10 * (k + 1) + Math.min(4, 1 + Math.floor(level * 8)));
      }
      this.scope[r] = code;
    }
    // the roll flows from right to left past now, its middle column (the owner's word, 2026-12-27): at the frame the step
    // in play changes every column before now takes its right neighbor's last value, and now takes the Scope's at every
    // frame; the steps to come, AI to BM, hold no cell, and ROLL_STEPS counts the columns B to AH
    var moved = this.now[ROLL + 1] !== this.last(ROLL + 1), first = this.at <= 1;
    for (var rr = 0; rr < ROLL_ROWS; rr++) {
      var line = this.roll[rr];
      if (first) for (var c = 0; c < ROLL_STEPS; c++) line[c] = 0;
      else if (moved) line.copyWithin(0, 1);
      line[ROLL_STEPS - 1] = this.scope[rr];
    }
  };
  // A filter: its mode, the first of the four words its knob holds without case, or a lowpass; its cutoff, a note; and
  // its resonance.
  FragmentsHand.prototype.filter = function (c) {
    var col = colName(c + 2), k = FILTERS + 1 + 3 * c, mode = MODES[0];
    for (var m = 1; m < MODES.length; m++) if (this.is('Filters', col + 5, MODES[m])) { mode = MODES[m]; break; }
    this.modes[c] = mode;
    this.now[k + 1] = this.knob('Filters', col + 6, 0, 135, 135);
    this.now[k + 2] = this.knob('Filters', col + 7, 0, 20, 0);
  };
  // A channel of the mixer: its pan, its dry level and its two sends.
  FragmentsHand.prototype.channel = function (c) {
    var col = colName(c + 2), k = MIXER + 1 + 4 * c;
    this.now[k] = this.knob('Mixer', col + 5, -1, 1, 0);
    this.now[k + 1] = this.knob('Mixer', col + 6, 0, 1, 1);
    this.now[k + 2] = this.knob('Mixer', col + 7, 0, 1, 0);
    this.now[k + 3] = this.knob('Mixer', col + 8, 0, 1, 0);
  };
  // The echo: its five knobs, and the left side's pan, the width less than 0.
  FragmentsHand.prototype.echo = function () {
    var b = ECHO;
    this.now[b + 1] = this.knob('Echo', 'B4', 0.02, 2, 0.45);
    this.now[b + 2] = this.knob('Echo', 'B5', 0, 0.9, 0.45);
    this.now[b + 3] = this.knob('Echo', 'B6', 0, 135, 88);
    this.now[b + 4] = this.knob('Echo', 'B7', 0, 1, 0.5);
    this.now[b + 5] = this.knob('Echo', 'B8', 0, 1, 0.7);
    this.now[b + 6] = 0 - this.v(b + 5);
  };
  // The space: its five knobs, the left side's pan, and its six delays' times, each its time at a size of 1 times the size.
  FragmentsHand.prototype.space = function () {
    var b = SPACE;
    this.now[b + 1] = this.knob('Space', 'B4', 0.25, 2, 1.5);
    this.now[b + 2] = this.knob('Space', 'B5', 0, 0.97, 0.9);
    this.now[b + 3] = this.knob('Space', 'B6', 0, 135, 100);
    this.now[b + 4] = this.knob('Space', 'B7', 0, 1, 0.5);
    this.now[b + 5] = this.knob('Space', 'B8', 0, 1, 0.8);
    this.now[b + 6] = 0 - this.v(b + 5);
    for (var n = 0; n < SPACE_TIMES.length; n++) this.now[b + 7 + n] = SPACE_TIMES[n] * this.v(b + 1);
  };
  // A section's length as the form reads it: the whole bars its table's cell holds, from 1 to 256, or 8.
  FragmentsHand.prototype.sectionBars = function (section) { var n = this.number('Scenes', address(8 + section, 2)); return n === null ? 8 : held(1, 256, Math.floor(n)); };
  // A section's mark for macro k, from 1: the number its cell holds, from 0 to 1, or the middle.
  FragmentsHand.prototype.mark = function (section, k) { var n = this.number('Scenes', address(8 + section, 2 + k)); return n === null ? 0.5 : held(0, 1, n); };
  // The form: the bars into the section in play and its turn at the downbeat after its bars, the section, and the glide's
  // part done, a sum of its frames' steps so that a glide retyped while it runs never jumps, eased by smoothstep; and each
  // macro from where it stood at the turn to the mark.
  FragmentsHand.prototype.scenes = function () {
    var b = SCENES, n;
    this.now[b + 1] = this.trigger('Scenes', 'B4');
    this.now[b + 2] = this.whole('Scenes', 'B5', 1, 8, 1);
    n = this.number('Scenes', 'B6');
    this.now[b + 3] = n === null ? 1200 : Math.floor(held(0, 600, n) * RATE + 0.5);
    if (this.start()) this.now[b + 4] = 1;
    else if (this.v(b + 1) === 1) this.now[b + 4] = this.last(b + 4) >= this.sectionBars(this.last(b + 6)) ? 1 : this.last(b + 4) + 1;
    else this.now[b + 4] = this.last(b + 4);
    this.now[b + 5] = this.start() ? 0 : bit(this.v(b + 1) === 1 && this.v(b + 4) === 1);
    if (this.start()) this.now[b + 6] = 1;
    else if (this.v(b + 5) === 1) this.now[b + 6] = this.last(b + 6) >= this.v(b + 2) ? 1 : this.last(b + 6) + 1;
    else this.now[b + 6] = this.last(b + 6);
    if (this.start() || this.v(b + 3) <= 0) this.now[b + 7] = 1;
    else if (this.v(b + 5) === 1) this.now[b + 7] = 0;
    else this.now[b + 7] = Math.min(1, this.last(b + 7) + 1 / this.v(b + 3));
    var p = this.v(b + 7);
    this.now[b + 8] = p * p * (3 - 2 * p);
    for (var k = 1; k <= 4; k++) {
      if (this.start()) this.now[b + 8 + k] = this.mark(1, k);
      else if (this.v(b + 5) === 1) this.now[b + 8 + k] = this.last(b + 12 + k);
      else this.now[b + 8 + k] = this.last(b + 8 + k);
      var from = this.v(b + 8 + k), mark = this.mark(this.v(b + 6), k);
      this.now[b + 12 + k] = from + (mark - from) * this.v(b + 8);
    }
  };
  // The keyboard: its channel, its middle key and its bend's range; the key last pressed, the MidiIn sheet's second row as
  // the port wrote it, or the middle key until it has; how far that stands from the middle key; how hard it is held, a
  // gate while it is and a trigger at the frame a key is struck, the gate's rise or the key's change while it is held; the
  // bend in semitones; and four knobs, each its controller's number and its value from 0 to 1.
  FragmentsHand.prototype.keyboard = function () {
    var b = KEYBOARD;
    this.now[b + 1] = this.whole('Keyboard', 'B4', 0, 16, 0);
    this.now[b + 2] = this.whole('Keyboard', 'B5', 0, 127, 60);
    this.now[b + 3] = this.knob('Keyboard', 'B6', 0, 24, 2);
    var middle = this.v(b + 2);
    this.now[b + 4] = this.whole('MidiIn', 'D2', 0, 127, middle);
    this.now[b + 5] = this.v(b + 4) - this.v(b + 2);
    this.now[b + 6] = this.knob('MidiIn', 'D3', 0, 127, 0) / 127;
    this.now[b + 7] = bit(this.v(b + 6) > 0);
    this.now[b + 8] = this.start() ? 0 : bit(this.v(b + 7) === 1 && (this.last(b + 7) === 0 || this.v(b + 4) !== this.last(b + 4)));
    this.now[b + 9] = this.knob('MidiIn', 'D4', -8192, 8191, 0) / 8192 * this.v(b + 3);
    for (var n = 0; n < CONTROLLERS.length; n++) {
      this.now[b + 10 + n] = this.whole('Keyboard', address(7 + n, 2), 0, 127, CONTROLLERS[n]);
      this.now[b + 14 + n] = this.knob('MidiIn', address(5 + n, 4), 0, 127, 0) / 127;
    }
  };
  // An instrument of the MIDI port: its channel, its pitch, its gate, its hold in frames, its velocity and its controller;
  // whether its gate opens at this frame, the frames left to hold, its key, the pitch while the gate is open and kept
  // after, and its note, how hard, 0 for none, a note that still sounds when the gate opens let go for the frame; and its
  // controller's value, -1 where its level holds no number.
  FragmentsHand.prototype.instrument = function (c) {
    var col = colName(c + 2), k = INSTRUMENTS + 1 + 11 * c, n;
    this.now[k] = this.whole('Instruments', col + 5, 1, 16, c + 1);
    this.now[k + 1] = this.knob('Instruments', col + 6, 0, 127, 60);
    this.now[k + 2] = this.trigger('Instruments', col + 7);
    n = this.number('Instruments', col + 8);
    this.now[k + 3] = n === null ? 30 : Math.max(2, Math.floor(held(0, 60, n) * RATE + 0.5));
    this.now[k + 4] = this.knob('Instruments', col + 9, 0, 1, 0.8);
    this.now[k + 5] = this.whole('Instruments', col + 10, 0, 127, 1);
    var open = this.v(k + 2) >= 0.5;
    this.now[k + 6] = bit(open && (this.start() || this.last(k + 2) < 0.5));
    this.now[k + 7] = this.v(k + 6) === 1 ? this.v(k + 3) : (this.start() ? 0 : Math.max(0, this.last(k + 7) - 1));
    this.now[k + 8] = this.start() || open ? Math.floor(this.v(k + 1) + 0.5) : this.last(k + 8);
    if (this.v(k + 6) === 1 && !this.start() && this.last(k + 9) > 0) this.now[k + 9] = 0;
    else if (open || this.v(k + 7) > 0) this.now[k + 9] = Math.max(1, Math.floor(this.v(k + 4) * 127 + 0.5));
    else this.now[k + 9] = 0;
    n = this.number('Instruments', col + 11);
    this.now[k + 10] = n === null ? -1 : Math.floor(held(0, 1, n) * 127 + 0.5);
  };
  // The MIDI port's lanes as the two modules write them: the keyboard's seven of the MidiIn sheet, rows 2 to 8, each its
  // kind, its channel, the empty text for every channel, and its controller's number; and the instruments' eight of the
  // MidiOut sheet, rows 2 to 9, an instrument's note and then its controller, each its kind, its channel, its number and
  // its value, the empty text where nothing is sent.
  FragmentsHand.prototype.lanes = function (out) {
    var channel = this.now[KEYBOARD + 1] === 0 ? '' : this.now[KEYBOARD + 1], kinds = ['key', 'note', 'bend', 'control', 'control', 'control', 'control'];
    for (var r = 0; r < kinds.length; r++) {
      out['MidiIn!A' + (r + 2)] = kinds[r];
      out['MidiIn!B' + (r + 2)] = channel;
      if (r >= 3) out['MidiIn!C' + (r + 2)] = this.now[KEYBOARD + 10 + r - 3];
    }
    for (var i = 0; i < 4; i++) {
      var k = INSTRUMENTS + 1 + 11 * i, note = 2 + 2 * i, level = this.now[k + 10];
      out['MidiOut!A' + note] = 'note'; out['MidiOut!B' + note] = this.now[k]; out['MidiOut!C' + note] = this.now[k + 8]; out['MidiOut!D' + note] = this.now[k + 9];
      out['MidiOut!A' + (note + 1)] = 'control'; out['MidiOut!B' + (note + 1)] = this.now[k]; out['MidiOut!C' + (note + 1)] = this.now[k + 5];
      out['MidiOut!D' + (note + 1)] = level < 0 ? '' : level;
    }
  };
  // One frame of the replay: its rows written into the knobs, the frame computed, and the cells the hand holds it to.
  FragmentsHand.prototype.frame = function (n, rows) {
    this.write(rows);
    this.step();
    if (this.at !== n) throw new Error('the hand is at frame ' + this.at + ', and the replay at ' + n);
    var out = {}, r;
    for (r = 1; r < PATCH_ROWS; r++) if (!isNaN(this.now[r])) out['Patch!B' + r] = this.now[r];
    for (var v = 0; v < 4; v++) {
      var vr = VOICES + 2 + 5 * v;
      out['Patch!B' + vr] = this.waves[v];
      out['Audio!B' + (v + 2)] = this.waves[v];
      out['Audio!C' + (v + 2)] = this.now[vr + 3];
      out['Audio!D' + (v + 2)] = this.now[vr + 4];
      out['Patch!B' + (FILTERS + 1 + 3 * v)] = this.modes[v];
    }
    this.lanes(out);
    if (n % 64 === 0) for (r = 0; r < ROLL_ROWS; r++) for (var s = 0; s < ROLL_STEPS; s++) out['Roll!' + address(r + ROLL_TOP, s + 2)] = this.roll[r][s];
    return { cells: out };
  };
  // The rows a person wrote that the hand read, and the cables among them: the case's fragmentsRows, fragmentsCables.
  FragmentsHand.prototype.counts = function () { return { rows: this.rowsRead, cables: this.cables }; };
  hands.fragments = FragmentsHand;
})(window.AlonzoHands = window.AlonzoHands || {});
