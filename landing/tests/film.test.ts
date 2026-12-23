import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { ASK, SCAN, SCREEN, SHELL, SIGNED, TRAY, VAULT } from '../../demo-video/src/film/script';
import { MOMENTS } from '../src/lib/film';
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

it('names every shot of the film, from the first whole second that shows it', () => {
  const shots = [SCAN, VAULT, ASK, SHELL, SCREEN, TRAY, SIGNED].map(({ start }) => Math.ceil(start));
  expect(MOMENTS.map(({ at }) => at)).toEqual([0, ...shots]);
});

it('tells search engines what each moment is, and its address', () => {
  expect(videoSchema.hasPart[1]).toEqual({
    '@type': 'Clip', name: 'Scan it once', startOffset: 4, endOffset: 9, url: 'https://tofa.stratif.io/film?t=4',
  });
  expect(videoSchema.hasPart.at(-1)!.endOffset).toBe(Math.round(seconds));
});
