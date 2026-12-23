// Composes the soundtrack of the film: public/film/soundtrack.wav.
// Everything is synthesised here, so there is no licence to clear, and every
// sound falls on what the film shows: the times are those of src/film/script.ts,
// in seconds. 120 beats per minute, so a second is two beats.
import { readFileSync, writeFileSync } from 'node:fs';
import { ASK, END, LENGTH, PAGE, SCAN, SCREEN, SHELL, SIGNED, TRAY, VAULT } from '../../src/film/script.ts';

const RATE = 44100;
const N = Math.round(RATE * LENGTH);

const bus = () => [new Float32Array(N), new Float32Array(N)];
const [drums, music, effects, echo] = [bus(), bus(), bus(), bus()];

// The same noise at every run.
let seed = 7;
const noise = () => {
  seed = (seed * 1664525 + 1013904223) % 4294967296;
  return seed / 2147483648 - 1;
};
const note = (name) => {
  const [, letter, sharp, octave] = name.match(/([A-G])(#?)(\d)/);
  const step = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }[letter] + (sharp ? 1 : 0);
  return 440 * 2 ** ((step - 9) / 12 + Number(octave) - 4);
};

/** Adds `length` seconds of `voice(time since the start)` to a bus. */
function play(to, start, length, voice, { gain = 1, pan = 0, send = 0 } = {}) {
  const first = Math.round(start * RATE);
  const [left, right] = [gain * Math.min(1, 1 - pan), gain * Math.min(1, 1 + pan)];
  for (let i = Math.max(0, -first); i < length * RATE && first + i < N; i++) {
    const value = voice(i / RATE);
    to[0][first + i] += value * left;
    to[1][first + i] += value * right;
    if (send) {
      echo[0][first + i] += value * left * send;
      echo[1][first + i] += value * right * send;
    }
  }
}

// ── Voices ──────────────────────────────────────────────────────────────────

const TAU = 2 * Math.PI;
/** Starts and ends without a click. */
const shape = (t, attack, decay) => Math.min(1, t / attack) * Math.exp(-t / decay);

function lowpass(cutoff) {
  let [a, b] = [0, 0];
  return (value, moved = cutoff) => {
    const k = 1 - Math.exp((-TAU * moved) / RATE);
    a += k * (value - a);
    b += k * (a - b);
    return b;
  };
}
function highpass(cutoff) {
  const low = lowpass(cutoff);
  return (value) => value - low(value);
}

function kick(time, gain = 0.9) {
  let phase = 0;
  play(drums, time, 0.32, (t) => {
    phase += (TAU * (46 + 120 * Math.exp(-t / 0.028))) / RATE;
    return Math.sin(phase) * shape(t, 0.001, 0.11) + noise() * 0.14 * Math.exp(-t / 0.003);
  }, { gain });
}
function hat(time, { gain = 0.12, decay = 0.03, pan = 0.15 } = {}) {
  const cut = highpass(7000);
  play(drums, time, decay * 6, (t) => cut(noise()) * shape(t, 0.0008, decay), { gain, pan });
}
function clap(time, gain = 0.3) {
  const [high, low] = [highpass(900), lowpass(5200)];
  play(drums, time, 0.3, (t) => {
    const hands = [0, 0.011, 0.023].reduce((sum, late) => sum + (t >= late ? Math.exp(-(t - late) / 0.006) : 0), 0);
    return low(high(noise())) * (hands * 0.5 + (t > 0.023 ? shape(t - 0.023, 0.001, 0.07) : 0));
  }, { gain, send: 0.25 });
}
/** The clock: a dry knock on wood. */
function tick(time, { pitch = 1500, gain = 0.2, pan = 0 } = {}) {
  play(effects, time, 0.09, (t) =>
    (Math.sin(TAU * pitch * t) + 0.5 * Math.sin(TAU * pitch * 2.41 * t)) * shape(t, 0.0006, 0.013), { gain, pan, send: 0.12 });
}
/** A key of the keyboard. */
function key(time, gain = 0.3) {
  const [high, low] = [highpass(1400 + 500 * noise()), lowpass(5200)];
  const pan = noise() * 0.25;
  play(effects, time, 0.05, (t) =>
    low(high(noise())) * (shape(t, 0.0005, 0.005) + 0.4 * (t > 0.018 ? shape(t - 0.018, 0.0005, 0.004) : 0)), { gain, pan });
}
/** The wink: two quick notes, each time a code is copied. */
function wink(time, gain = 0.24) {
  for (const [name, late] of [['B5', 0], ['E6', 0.085]]) {
    const hz = note(name);
    play(effects, time + late, 0.6, (t) =>
      (Math.sin(TAU * hz * t) + 0.28 * Math.sin(TAU * hz * 2 * t) * Math.exp(-t / 0.05)) * shape(t, 0.002, 0.14), { gain, send: 0.45 });
  }
}
const saw = (phase) => 2 * (phase - Math.floor(phase + 0.5));

/** Some notes together, through a filter that closes. */
function chord(time, length, names, { gain = 0.1, bright = 1500, decay = 0.16, attack = 0.004, send = 0.35, to = music } = {}) {
  names.forEach((name, i) => {
    const hz = note(name);
    const low = lowpass(bright);
    const pan = names.length > 1 ? ((i / (names.length - 1)) - 0.5) * 0.7 : 0;
    play(to, time, length, (t) => {
      const wave = saw(hz * t) + saw(hz * 1.004 * t + 0.3) + saw(hz * 0.996 * t + 0.6);
      const end = Math.min(1, (length - t) / 0.03);
      return low(wave, 260 + bright * Math.exp(-t / (decay * 1.2))) * shape(t, attack, decay) * end * 0.33;
    }, { gain, pan, send });
  });
}
function bass(time, length, name, gain = 0.34) {
  const hz = note(name);
  const low = lowpass(520);
  play(music, time, length, (t) => {
    const end = Math.min(1, (length - t) / 0.012);
    return (Math.sin(TAU * hz * t) * 0.8 + low(saw(hz * t), 220 + 700 * Math.exp(-t / 0.06)) * 0.55) * Math.min(1, t / 0.004) * end * Math.exp(-t / 0.5);
  }, { gain });
}
function pluck(time, name, { gain = 0.06, pan = 0 } = {}) {
  const hz = note(name);
  play(music, time, 0.35, (t) => Math.sin(TAU * hz * t + 1.6 * Math.exp(-t / 0.04) * Math.sin(TAU * hz * 2 * t)) * shape(t, 0.002, 0.075), { gain, pan, send: 0.4 });
}
/** Air that rises until `end`. */
function rise(start, end, gain = 0.2) {
  const [high, low] = [highpass(500), lowpass(900)];
  const length = end - start;
  play(effects, start, length, (t) => {
    const done = t / length;
    return low(high(noise()), 700 + 7500 * done ** 2) * done ** 2.4;
  }, { gain, send: 0.15 });
}
function hit(time, gain = 1) {
  kick(time, 0.7 * gain);
  const high = highpass(2600);
  play(drums, time, 1.9, (t) => high(noise()) * shape(t, 0.001, 0.42), { gain: 0.26 * gain, send: 0.3 });
  let phase = 0;
  play(drums, time, 1.2, (t) => {
    phase += (TAU * (38 + 40 * Math.exp(-t / 0.09))) / RATE;
    return Math.sin(phase) * shape(t, 0.003, 0.34);
  }, { gain: 0.3 * gain });
}

/** A page that slides. */
function slide(time, gain = 0.12) {
  const [high, low] = [highpass(300), lowpass(900)];
  play(effects, time, 0.34, (t) => {
    const swell = Math.sin((Math.PI * t) / 0.34) ** 2;
    return low(high(noise()), 500 + 2600 * swell) * swell;
  }, { gain, send: 0.1 });
}
/** The light that goes over the QR code. */
function sweep(start, end, gain = 0.09) {
  const length = end - start;
  let phase = 0;
  play(effects, start, length, (t) => {
    const done = t / length;
    phase += (TAU * 330 * 2 ** (done * 2)) / RATE;
    return (Math.sin(phase) + 0.35 * Math.sin(phase * 2.01)) * Math.min(1, t / 0.03, (length - t) / 0.02) * (0.7 + 0.3 * Math.sin(TAU * 24 * t));
  }, { gain, send: 0.4 });
  rise(start, end, 0.12);
}
/** An account that lands in the vault. */
function drop(time, name) {
  tick(time, { pitch: 420, gain: 0.5 });
  tick(time, { pitch: 190, gain: 0.5 });
  pluck(time, name, { gain: 0.2 });
}
/** The lid of the computer. */
function shut(time) {
  kick(time, 0.85);
  const [high, low] = [highpass(700), lowpass(4200)];
  play(effects, time, 0.12, (t) => low(high(noise())) * (shape(t, 0.0005, 0.012) + 0.5 * (t > 0.03 ? shape(t - 0.03, 0.0005, 0.01) : 0)), { gain: 0.9, send: 0.3 });
  tick(time, { pitch: 260, gain: 0.6 });
}

// ── Score ───────────────────────────────────────────────────────────────────

/** Root, chord and arpeggio. */
const Em = ['E2', ['G3', 'B3', 'D4', 'F#4'], ['E5', 'B4', 'G5', 'D5']];
const C = ['C2', ['G3', 'B3', 'E4', 'G4'], ['E5', 'G4', 'B4', 'G5']];
const G = ['G1', ['G3', 'B3', 'D4', 'A4'], ['D5', 'B4', 'G5', 'A5']];
const Am = ['A1', ['G3', 'C4', 'E4', 'B4'], ['E5', 'C5', 'A5', 'B4']];
const D = ['D2', ['F#3', 'A3', 'E4', 'F#4'], ['F#5', 'E5', 'A4', 'D5']];
const E = ['E2', ['G#3', 'B3', 'D#4', 'F#4'], ['E5', 'B4', 'G#5', 'F#5']];

const beats = []; // Where the drum falls: the music gives way there.
const drum = (time, gain) => { kick(time, gain); beats.push(time); };

/** The band, from one second to another. `full` adds the clap, the chords and the arpeggio. */
function band(from, to, [root, tones, notes], { full = true, bright = 2200 } = {}) {
  for (let time = from; time < to; time += 0.5) {
    drum(time, 0.42);
    hat(time + 0.25, { gain: 0.24, decay: 0.05 });
    bass(time + 0.25, 0.2, root, 0.13);
    if (!full) continue;
    if ((time * 2) % 2) clap(time, 0.4);
    chord(time + 0.25, 0.24, tones, { gain: 0.36, bright });
    for (const step of [0, 1, 2, 3]) {
      const sixteenth = time * 8 + step;
      hat(sixteenth / 8, { gain: step % 2 ? 0.09 : 0.05, decay: 0.016, pan: -0.25 });
      if ((sixteenth * 7) % 16 < 7) pluck(sixteenth / 8, notes[(sixteenth * 3) % 4], { pan: step % 2 ? 0.4 : -0.4, gain: 0.09 });
    }
  }
  chord(from, to - from, tones, { gain: full ? 0.11 : 0.15, bright: 1300, decay: 1.4, attack: 0.05, send: 0.5 });
}

// A site asks for a phone: only a clock. For a computer: the first hit.
for (const time of [0, 0.5, 1, 1.5]) tick(time, { pitch: time % 1 ? 1500 : 880, gain: 0.2 });
hit(PAGE.computer, 0.7);
chord(PAGE.computer, 1.5, Em[1], { gain: 0.2, bright: 1300, decay: 1, attack: 0.02, send: 0.6 });
bass(PAGE.computer, 1.2, 'E2', 0.2);

// The command. The band only comes in when it has found something.
slide(SCAN.start);
band(4, SCAN.found - 1, Em, { full: false });
sweep(SCAN.sweep, SCAN.found);
hit(SCAN.found, 0.5);
wink(SCAN.found, 0.3);
band(SCAN.found, 8, C);
band(8, VAULT.start, D);

// The vault: each account lands on a higher note, then the lid shuts on silence.
hit(VAULT.start, 0.6);
band(VAULT.start, 11, Em);
band(11, 12, C);
band(12, VAULT.shut, D);
VAULT.drops.forEach((time, i) => drop(time, ['E4', 'G4', 'B4', 'D5', 'E5'][i]));
shut(VAULT.shut);
// It opens again: they are still there.
slide(VAULT.open, 0.1);
chord(VAULT.open, 1.5, G[1], { gain: 0.24, bright: 2400, decay: 0.9, attack: 0.02, send: 0.7 });
bass(VAULT.open, 1.2, 'G1', 0.2);
wink(VAULT.wink, 0.3);

// Another day: the clock again.
slide(ASK.start);
chord(ASK.start, 2, Am[1], { gain: 0.18, bright: 1200, decay: 1.3, attack: 0.03, send: 0.6 });
bass(ASK.start, 1.6, 'A1', 0.18);
for (let time = ASK.start; time < SHELL.start; time += 0.5) tick(time, { pitch: time % 1 ? 1500 : 880, gain: 0.22 });

// Three places to take the code from.
slide(SHELL.start);
hit(SHELL.start, 0.5);
band(SHELL.start, 19, Em);
band(19, SCREEN.start, C);
hit(SCREEN.start, 0.4);
band(SCREEN.start, TRAY.start, Am, { bright: 2600 });
hit(TRAY.start, 0.4);
band(TRAY.start, 24.5, D, { bright: 2800 });
band(24.5, SIGNED.start, D, { bright: 3200 });
wink(SHELL.take + 3.478);
for (const move of [SHELL.close, TRAY.close, TRAY.copied]) slide(move, 0.07);
for (const click of [TRAY.open, TRAY.click]) key(click, 0.7);
wink(TRAY.click);

// The code goes in, one digit after the other.
slide(SIGNED.start);
rise(SIGNED.start, SIGNED.done, 0.3);
['E4', 'F#4', 'G#4', 'B4', 'D#5', 'E5'].forEach((name, i) => {
  key(SIGNED.paste + i / 15, 0.5);
  pluck(SIGNED.paste + i / 15, name, { gain: 0.16 });
});
hit(SIGNED.done);
band(SIGNED.done, END.start, E, { bright: 3000 });

// Sir Wink has the last word.
slide(END.start);
hit(END.start, 0.5);
band(END.start, END.wink, E, { bright: 3400 });
wink(END.wink, 0.34);
chord(END.wink, LENGTH - END.wink, ['E3', 'B3', 'G#4', 'D#5'], { gain: 0.24, bright: 1900, decay: 1, attack: 0.01, send: 0.7 });
bass(END.wink, 1.6, 'E2', 0.18);

// The hands on the keyboard: each key at the moment it was really pressed.
const film = new URL('../../src/film/', import.meta.url);
const pressed = (name, start) => {
  const { frames } = JSON.parse(readFileSync(new URL(`takes/${name}.json`, film), 'utf8'));
  frames.forEach(([time, , x, y], i) => {
    const before = frames[i - 1];
    if (time > 0 && before && (x === before[2] + 1 || y === before[3] + 1)) key(start + time);
  });
};
pressed('scan', SCAN.take);
pressed('shell', SHELL.take);

// ── Mix ─────────────────────────────────────────────────────────────────────

// A small room, from delays that share no common length.
for (const side of [0, 1]) {
  const wet = new Float32Array(N);
  for (const [length, back] of [[1557, 0.8], [1617, 0.79], [1491, 0.81], [1422, 0.8], [1277, 0.78], [1356, 0.79]]) {
    const line = new Float32Array(length + side * 23);
    let low = 0;
    for (let i = 0, j = 0; i < N; i++, j = (j + 1) % line.length) {
      low += 0.35 * (line[j] - low);
      wet[i] += line[j];
      line[j] = echo[side][i] + low * back;
    }
  }
  for (let i = 0; i < N; i++) effects[side][i] += wet[i] * 0.11;
}

// The music gives way under each beat of the drum.
const duck = new Float32Array(N).fill(1);
for (const beat of beats) {
  const start = Math.round(beat * RATE);
  for (let i = 0; i < 0.28 * RATE && start + i < N; i++) duck[start + i] = 1 - 0.55 * Math.exp(-i / RATE / 0.085);
}

const out = [new Float32Array(N), new Float32Array(N)];
let peak = 0;
for (const side of [0, 1]) {
  const rumble = highpass(26);
  for (let i = 0; i < N; i++) {
    const fade = Math.min(1, (N - i) / (0.9 * RATE), i / 60);
    const mixed = drums[side][i] * 0.8 + music[side][i] * duck[i] + effects[side][i];
    out[side][i] = Math.tanh(rumble(mixed) * 1.35) * fade;
    peak = Math.max(peak, Math.abs(out[side][i]));
  }
}
const data = Buffer.alloc(N * 4);
for (let i = 0; i < N; i++) for (const side of [0, 1]) data.writeInt16LE(Math.round((out[side][i] / peak) * 0.86 * 32767), i * 4 + side * 2);
const head = Buffer.alloc(44);
head.write('RIFF', 0); head.writeUInt32LE(36 + data.length, 4); head.write('WAVEfmt ', 8);
head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22);
head.writeUInt32LE(RATE, 24); head.writeUInt32LE(RATE * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34);
head.write('data', 36); head.writeUInt32LE(data.length, 40);
const path = new URL('../../public/film/soundtrack.wav', import.meta.url);
writeFileSync(path, Buffer.concat([head, data]));
console.log(`✓ ${path.pathname}, ${LENGTH} s`);
