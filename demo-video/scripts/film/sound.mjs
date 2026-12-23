// Mixes the soundtrack of the film: public/film/soundtrack.wav (needs ffmpeg).
// The music is a real track, in the public domain: the README says which one. The sounds are
// synthesised here. All of it falls on what the film shows: the times are those of
// src/film/script.ts, in seconds. 120 beats per minute, so a second is two beats.
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { ASK, END, LENGTH, PAGE, SCAN, SCREEN, SHELL, SIGNED, TRAY, VAULT } from '../../src/film/script.ts';

const RATE = 44100;
const N = Math.round(RATE * LENGTH);
const PUBLIC = new URL('../../public/film/', import.meta.url);
const TAKES = new URL('../../src/film/takes/', import.meta.url);
const TAU = 2 * Math.PI;

const bus = () => [new Float32Array(N), new Float32Array(N)];
const mix = (a, b, share) => a + (b - a) * share;
const clamp = (value) => Math.max(0, Math.min(1, value));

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

// ── Music ───────────────────────────────────────────────────────────────────

/** Which part of the track plays when: [second of the film, second of the track, how loud]. Cut on the bars. */
const CUTS = [
  [0, 0.5, 2.3], // The opening, without a drum.
  [SCAN.start, 60, 1], // The drum rolls for two seconds, up to SCAN.found: it is written like that.
  [ASK.start, 6, 2], // A site asks: no drum again.
  [SHELL.start, 80, 1], // All of it.
  [SIGNED.start, 7, 2],
  [SIGNED.done, 96, 1],
  [END.wink, 0, 2],
];
/** Where the music comes from. 0 is a full room. */
const PHONE = [[0, 1], [PAGE.computer, 0]]; // A small loudspeaker, until there is a computer.
const SHUT = [[0, 0], [VAULT.shut, 1], [VAULT.open, 0]]; // In a computer that is closed.

const { stdout, stderr } = spawnSync('ffmpeg', ['-v', 'error', '-i', fileURLToPath(new URL('music.opus', PUBLIC)), '-f', 'f32le', '-ac', '2', '-ar', String(RATE), '-'], { maxBuffer: 2 ** 29 });
if (!stdout?.length) throw new Error(`The music cannot be read: ${stderr}`);
const track = new Float32Array(Uint8Array.from(stdout).buffer);

/** The value of a curve at a second: it moves in `glide` seconds at each of its points. */
const curve = (points, time, glide) => points.reduce((value, [start, next]) => mix(value, next, clamp((time - start) / glide + 0.5)), points[0][1]);

const music = bus();
CUTS.forEach(([start, from, gain], i) => {
  const end = CUTS[i + 1]?.[0] ?? LENGTH;
  const seam = 0.006; // Long enough not to click, short enough not to be heard.
  for (let n = Math.max(0, Math.round((start - seam) * RATE)); n < Math.min(N, (end + seam) * RATE); n++) {
    const time = n / RATE;
    const share = Math.sin((Math.PI / 2) * Math.min(i ? clamp((time - start) / seam / 2 + 0.5) : 1, clamp((end - time) / seam / 2 + 0.5)));
    const at = Math.round((from + time - start) * RATE) * 2;
    for (const side of [0, 1]) music[side][n] += (track[at + side] ?? 0) * share * gain;
  }
});
{
  const [thin, round] = [highpass(520), lowpass(3400)];
  const doors = [lowpass(420), lowpass(420)];
  for (let n = 0; n < N; n++) {
    const time = n / RATE;
    const [phone, shut] = [curve(PHONE, time, 0.02), curve(SHUT, time, 0.03)];
    const small = Math.tanh(round(thin((music[0][n] + music[1][n]) / 2)) * 4) * 0.4;
    for (const side of [0, 1]) music[side][n] = mix(mix(music[side][n], doors[side](music[side][n]), shut), small, phone);
  }
}

// ── Sounds ──────────────────────────────────────────────────────────────────

const [effects, echo] = [bus(), bus()];

// The same noise at every run.
let seed = 7;
const noise = () => {
  seed = (seed * 1664525 + 1013904223) % 4294967296;
  return seed / 2147483648 - 1;
};
/** Starts and ends without a click. */
const shape = (t, attack, decay) => Math.min(1, t / attack) * Math.exp(-t / decay);

/** Adds `length` seconds of `voice(time since the start)`. */
function play(start, length, voice, { gain = 1, pan = 0, send = 0 } = {}) {
  const first = Math.round(start * RATE);
  const sides = [gain * Math.min(1, 1 - pan), gain * Math.min(1, 1 + pan)];
  for (let i = Math.max(0, -first); i < length * RATE && first + i < N; i++) {
    const value = voice(i / RATE);
    for (const side of [0, 1]) {
      effects[side][first + i] += value * sides[side];
      echo[side][first + i] += value * sides[side] * send;
    }
  }
}

/** The key of the track. The sounds that have a pitch only use its root, its second and its fifth. */
const ROOT = 329.63;
const step = (semitones) => ROOT * 2 ** (semitones / 12);

/** The clock: a dry knock on wood. */
function tick(time, { pitch = 1500, gain = 0.2, pan = 0 } = {}) {
  play(time, 0.09, (t) =>
    (Math.sin(TAU * pitch * t) + 0.5 * Math.sin(TAU * pitch * 2.41 * t)) * shape(t, 0.0006, 0.013), { gain, pan, send: 0.12 });
}
/** A key of the keyboard. */
function key(time, gain = 0.5) {
  const [high, low] = [highpass(1400 + 500 * noise()), lowpass(5200)];
  const pan = noise() * 0.25;
  play(time, 0.05, (t) =>
    low(high(noise())) * (shape(t, 0.0005, 0.005) + 0.4 * (t > 0.018 ? shape(t - 0.018, 0.0005, 0.004) : 0)), { gain, pan });
}
function pluck(time, semitones, gain) {
  const hz = step(semitones);
  play(time, 0.35, (t) => Math.sin(TAU * hz * t + 1.6 * Math.exp(-t / 0.04) * Math.sin(TAU * hz * 2 * t)) * shape(t, 0.002, 0.075), { gain, send: 0.4 });
}
/** The wink: two quick notes, each time a code is copied. */
function wink(time, gain = 0.24) {
  for (const [semitones, late] of [[19, 0], [24, 0.085]]) {
    const hz = step(semitones);
    play(time + late, 0.6, (t) =>
      (Math.sin(TAU * hz * t) + 0.28 * Math.sin(TAU * hz * 2 * t) * Math.exp(-t / 0.05)) * shape(t, 0.002, 0.14), { gain, send: 0.45 });
  }
}
/** Air that rises until `end`. */
function rise(start, end, gain = 0.2) {
  const [high, low] = [highpass(500), lowpass(900)];
  const length = end - start;
  play(start, length, (t) => {
    const done = t / length;
    return low(high(noise()), 700 + 7500 * done ** 2) * done ** 2.4;
  }, { gain, send: 0.15 });
}
/** Something big arrives: a low thump and a splash. */
function hit(time, gain = 1) {
  const high = highpass(2600);
  play(time, 1.9, (t) => high(noise()) * shape(t, 0.001, 0.42), { gain: 0.2 * gain, send: 0.3 });
  let phase = 0;
  play(time, 0.6, (t) => {
    phase += (TAU * (44 + 120 * Math.exp(-t / 0.03))) / RATE;
    return Math.sin(phase) * shape(t, 0.001, 0.16);
  }, { gain: 0.5 * gain });
}
/** A page that slides. */
function slide(time, gain = 0.12) {
  const [high, low] = [highpass(300), lowpass(900)];
  play(time, 0.34, (t) => {
    const swell = Math.sin((Math.PI * t) / 0.34) ** 2;
    return low(high(noise()), 500 + 2600 * swell) * swell;
  }, { gain, send: 0.1 });
}
/** The light that goes over the QR code. */
function sweep(start, end, gain = 0.09) {
  const length = end - start;
  let phase = 0;
  play(start, length, (t) => {
    phase += (TAU * ROOT * 2 ** ((t / length) * 2)) / RATE;
    return (Math.sin(phase) + 0.35 * Math.sin(phase * 2.01)) * Math.min(1, t / 0.03, (length - t) / 0.02) * (0.7 + 0.3 * Math.sin(TAU * 24 * t));
  }, { gain, send: 0.4 });
  rise(start, end, 0.12);
}
/** An account that lands in the vault. */
function drop(time, semitones) {
  tick(time, { pitch: 420, gain: 0.5 });
  tick(time, { pitch: 190, gain: 0.5 });
  pluck(time, semitones, 0.2);
}
/** The lid of the computer. */
function shut(time) {
  const [high, low] = [highpass(700), lowpass(4200)];
  play(time, 0.12, (t) => low(high(noise())) * (shape(t, 0.0005, 0.012) + 0.5 * (t > 0.03 ? shape(t - 0.03, 0.0005, 0.01) : 0)), { gain: 0.9, send: 0.3 });
  tick(time, { pitch: 260, gain: 0.6 });
  hit(time, 0.5);
}

for (const time of [SCAN.start, VAULT.open, ASK.start, SHELL.start, SHELL.close, SCREEN.start, TRAY.start, TRAY.close, TRAY.copied, SIGNED.start, END.start]) slide(time);
hit(PAGE.computer, 0.7);

sweep(SCAN.sweep, SCAN.found);
hit(SCAN.found);
wink(SCAN.found, 0.3);

VAULT.drops.forEach((time, i) => drop(time, [0, 7, 12, 14, 19][i]));
shut(VAULT.shut);
wink(VAULT.wink, 0.3);

for (let time = ASK.start; time < SHELL.start; time += 0.5) tick(time, { pitch: time % 1 ? 1500 : 880, gain: 0.22 });
wink(SHELL.take + 3.478);
for (const press of [TRAY.open, ...TRAY.type, TRAY.click]) key(press, 1.2);
wink(TRAY.click);

rise(SIGNED.start, SIGNED.done, 0.3);
key(SIGNED.paste, 1.3);
[0, 2, 7, 12, 14, 19].forEach((semitones, i) => pluck(SIGNED.paste + i / 30, semitones, 0.16));
hit(SIGNED.done);
wink(END.wink, 0.34);

// The hands on the keyboard: each key at the moment it was really pressed.
for (const [name, start] of [['scan', SCAN.take], ['shell', SHELL.take]]) {
  const { frames } = JSON.parse(readFileSync(new URL(`${name}.json`, TAKES), 'utf8'));
  frames.forEach(([time, , x, y], i) => {
    const before = frames[i - 1];
    if (time > 0 && before && (x === before[2] + 1 || y === before[3] + 1)) key(start + time);
  });
}

// A small room, from delays that share no common length.
for (const side of [0, 1]) {
  for (const [length, back] of [[1557, 0.8], [1617, 0.79], [1491, 0.81], [1422, 0.8], [1277, 0.78], [1356, 0.79]]) {
    const line = new Float32Array(length + side * 23);
    let low = 0;
    for (let i = 0, j = 0; i < N; i++, j = (j + 1) % line.length) {
      low += 0.35 * (line[j] - low);
      effects[side][i] += line[j] * 0.11;
      line[j] = echo[side][i] + low * back;
    }
  }
}

// ── Mix ─────────────────────────────────────────────────────────────────────

const [MUSIC, SOUNDS] = [0.62, 0.5];
const data = Buffer.alloc(N * 4);
for (const side of [0, 1]) {
  for (let i = 0; i < N; i++) {
    const fade = Math.min(1, (N - i) / (0.9 * RATE), i / 60);
    data.writeInt16LE(Math.round(Math.tanh(music[side][i] * MUSIC + effects[side][i] * SOUNDS) * fade * 0.89 * 32767), i * 4 + side * 2);
  }
}
const head = Buffer.alloc(44);
head.write('RIFF', 0); head.writeUInt32LE(36 + data.length, 4); head.write('WAVEfmt ', 8);
head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22);
head.writeUInt32LE(RATE, 24); head.writeUInt32LE(RATE * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34);
head.write('data', 36); head.writeUInt32LE(data.length, 40);
const out = fileURLToPath(new URL('soundtrack.wav', PUBLIC));
writeFileSync(out, Buffer.concat([head, data]));
console.log(`✓ ${out}, ${LENGTH} s`);
