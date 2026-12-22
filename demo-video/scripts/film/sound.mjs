// Composes the soundtrack of the film: public/film/soundtrack.wav.
// Everything is synthesised here, so there is no licence to clear, and every
// sound falls on what the film shows. Times are seconds of the film; the code is
// born at BIRTH. 120 beats per minute, so a second is two beats.
import { readFileSync, writeFileSync } from 'node:fs';

const RATE = 44100;
const BIRTH = 4;
const LENGTH = 40;
const N = RATE * LENGTH;
const at = (second) => BIRTH + second;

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

// ── Score ───────────────────────────────────────────────────────────────────

// Before the code: a sign-in screen, three excuses, one answer.
tick(0, { pitch: 880, gain: 0.16 });
tick(0.5, { pitch: 880, gain: 0.1 });
for (const beat of [1, 1.5, 2]) {
  kick(beat, 0.5);
  clap(beat, 0.4);
}
hit(2.5, 0.7);
rise(2.75, BIRTH, 0.3);

/** Root, chord and arpeggio of each bar of two seconds. */
const Em = ['E2', ['G3', 'B3', 'D4', 'F#4'], ['E5', 'B4', 'G5', 'D5']];
const C = ['C2', ['G3', 'B3', 'E4', 'G4'], ['E5', 'G4', 'B4', 'G5']];
const Am = ['A1', ['G3', 'C4', 'E4', 'B4'], ['E5', 'C5', 'A5', 'B4']];
const Bm = ['B1', ['F#3', 'A3', 'D4', 'F#4'], ['F#5', 'D5', 'A4', 'B4']];
const D = ['D2', ['F#3', 'A3', 'E4', 'F#4'], ['F#5', 'E5', 'A4', 'D5']];
const E = ['E2', ['G#3', 'B3', 'D#4', 'F#4'], ['E5', 'B4', 'G#5', 'F#5']];
const BARS = [Em, Em, C, C, Am, Am, Bm, Em, Em, C, C, D];

hit(at(0));
BARS.forEach(([root, tones, notes], bar) => {
  const start = at(bar * 2);
  // The first bar only has the clock, the drum and the bass: the code speaks alone.
  const full = bar >= 1;
  for (let beat = 0; beat < 4; beat++) {
    const time = start + beat / 2;
    kick(time, bar === 11 && beat === 3 ? 0 : 0.42);
    hat(time + 0.25, { gain: 0.24, decay: 0.05 });
    if (full && beat % 2) clap(time, 0.42);
    bass(time + 0.25, 0.2, root, 0.13);
    if (beat === 3) bass(time + 0.125, 0.1, root, 0.1);
    if (full) chord(time + 0.25, 0.24, tones, { gain: 0.36, bright: 1700 + 170 * bar });
  }
  for (let step = 0; step < 16; step++) {
    if (full) hat(start + step / 8, { gain: step % 2 ? 0.09 : 0.05, decay: 0.016, pan: -0.25 });
    if (bar >= 4 && (step * 7) % 16 < 9) pluck(start + step / 8, notes[(step * 3) % 4], { pan: step % 2 ? 0.4 : -0.4, gain: 0.1 });
  }
  chord(start, 2, tones, { gain: full ? 0.11 : 0.15, bright: 1300, decay: 1.4, attack: 0.05, send: 0.5 });
});

// "Same code. Same second." Everything stops but the clock.
hit(at(24), 0.55);
bass(at(24), 1.4, 'B1', 0.2);
chord(at(24), 2.4, ['F#3', 'A3', 'B3', 'E4'], { gain: 0.17, bright: 1300, decay: 1.6, attack: 0.02, send: 0.6 });
// The last four seconds climb.
rise(at(26), at(29.75), 0.34);
for (let step = 0; step < 30; step++) {
  const time = at(26 + step / 8);
  bass(time, 0.1, 'B1', 0.03 + 0.0025 * step);
  if (step % 4 === 0) kick(time, 0.34);
  if (step >= 16) clap(time, 0.1 + 0.014 * (step - 16));
  if (step % 2 === 0) chord(time, 0.12, ['F#4', 'A4', 'B4'], { gain: 0.08 + 0.007 * step, bright: 900 + 150 * step, decay: 0.07 });
}
// All at once.
hit(at(30));
wink(at(30), 0.3);
for (const bar of [15, 16]) {
  const [root, tones, notes] = E;
  const start = at(bar * 2);
  for (let beat = 0; beat < 4; beat++) {
    const time = start + beat / 2;
    if (bar === 16 && beat > 1) break;
    kick(time, 0.42);
    hat(time + 0.25, { gain: 0.24, decay: 0.05 });
    if (beat % 2) clap(time, 0.42);
    bass(time + 0.25, 0.2, root, 0.13);
    chord(time + 0.25, 0.24, tones, { gain: 0.42, bright: 3400 });
  }
  if (bar === 15) for (let step = 0; step < 16; step++) if ((step * 7) % 16 < 9) pluck(start + step / 8, notes[(step * 3) % 4], { pan: step % 2 ? 0.4 : -0.4, gain: 0.11 });
  chord(start, 2, tones, { gain: 0.12, bright: 1400, decay: 1.5, attack: 0.02, send: 0.6 });
}
// Sir Wink has the last word.
wink(at(33.5), 0.34);
chord(at(33.5), 2.5, ['E3', 'B3', 'G#4', 'D#5'], { gain: 0.24, bright: 1900, decay: 1, attack: 0.01, send: 0.7 });
bass(at(33.5), 1.6, 'E2', 0.18);

// The clock of the code: it hurries when the interface turns amber, then red.
for (let second = 0; second < 30; second++) {
  const [amber, red] = [second > 20, second > 25];
  tick(at(second), { pitch: red ? 2300 : amber ? 1850 : 1500, gain: red ? 0.42 : amber ? 0.36 : 0.26 });
  if (amber) tick(at(second + 0.5), { pitch: red ? 1900 : 1500, gain: red ? 0.32 : 0.18 });
  if (red && second < 29) for (const quarter of [0.25, 0.75]) tick(at(second + quarter), { pitch: 1700, gain: 0.18 });
}

// The hands on the keyboard: each key at the moment it was really pressed.
const film = new URL('../../src/film/', import.meta.url);
const pressed = (name, from, to) => {
  const { frames } = JSON.parse(readFileSync(new URL(`takes/${name}.json`, film), 'utf8'));
  let last = '';
  for (const [time, , x, y] of frames) {
    const cursor = `${x},${y}`;
    if (time >= from && time < to && cursor !== last) key(at(time));
    last = cursor;
  }
};
pressed('shell', 1.4, 8.2);
pressed('tui', 8.2, 8.9);
for (let i = 0; i < 8; i++) key(at(9.25 + i * 0.07));
for (const time of [11, 11.25, 11.5, 11.75, 12.25, 12.5, 12.75, 13, 13.3, 13.42, 13.54, 14.2, 15, 17]) key(at(time), 0.42);
for (const time of [18.9, 20, 20.2, 20.4, 22]) key(at(time), 0.42);

wink(at(3.5));
chord(at(4.8), 0.9, ['E5', 'G5', 'B5'], { gain: 0.06, bright: 3200, decay: 0.3, send: 0.6, to: effects });
wink(at(17));
wink(at(22));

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
for (let beat = BIRTH * 2; beat < at(24) * 2; beat++) {
  const start = Math.round((beat / 2) * RATE);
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
