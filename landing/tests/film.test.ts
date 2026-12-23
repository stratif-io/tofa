import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { videoSchema } from '../src/lib/schema';

const film = readFileSync('public/film/tofa.mp4');
const captions = readFileSync('public/film/tofa.en.vtt', 'utf8');

/** What the header of the file says: a duration, and how many units make a second. */
const header = film.indexOf('mvhd') + 16;
const seconds = film.readUInt32BE(header + 4) / film.readUInt32BE(header);

it('tells search engines how long the film lasts', () => {
  expect(videoSchema.duration).toBe(`PT${Math.round(seconds)}S`);
});

it('has captions until the end of the film, and no further', () => {
  const [minutes, rest] = captions.match(/--> (\S+)\n[^\n]+\n$/)![1].split(':').map(Number);
  expect(minutes * 60 + rest).toBeCloseTo(seconds, 0);
});
