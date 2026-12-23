// Makes every version of the film that is shown, from out/film-master.mp4 and its soundtrack: the
// site's and the README's. And, from out/three-faces.png, the picture that opens the documentation,
// which is also the one that search engines show for the site.
// usage: node scripts/film/export.mjs (needs ffmpeg, cwebp and img2webp: brew install ffmpeg webp)
import { execFile } from 'node:child_process';
import { mkdtemp, readdir, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { promisify } from 'node:util';

process.chdir(new URL('../../', import.meta.url).pathname);
const MASTER = 'out/film-master.mp4';
const SOUND = 'public/film/soundtrack.wav'; // The master has it too, but compressed, and 43 ms late.
const FACES = 'out/three-faces.png';
const SITE = '../landing/public/film';
const README = '../docs/readme';
const FACES_SHOWN = ['../docs/book/src/three-faces.webp', '../landing/public/tofa-terminal-and-menu-bar.webp'];
const STILL = 8.2; // The second that tells the most by itself: the code is read, the account is kept.
const LOOP = 15; // Pictures a second in the README, where a film can only be a moving picture.

const run = promisify(execFile);
const ffmpeg = (...options) => run('ffmpeg', ['-y', '-loglevel', 'error', ...options.flat()]);
const work = await mkdtemp(join(tmpdir(), 'tofa-film-'));

const film = ['-i', MASTER, '-i', SOUND, '-map', '0:v', '-map', '1:a'];
/** Level 4.0 plays everywhere, and the colours are named so that they do not shift. */
const mp4 = () => ffmpeg(film,
  '-c:v libx264 -preset slow -tune animation -crf 21 -refs 4 -level 4.0 -pix_fmt yuv420p'.split(' '),
  '-color_primaries bt709 -color_trc bt709 -colorspace bt709'.split(' '),
  '-c:a aac -b:a 160k -movflags +faststart'.split(' '), `${SITE}/tofa.mp4`);

const webm = () => ffmpeg(film,
  '-c:v libvpx-vp9 -crf 35 -b:v 0 -row-mt 1 -tile-columns 2 -deadline good -cpu-used 4 -threads 4 -g 240 -pix_fmt yuv420p'.split(' '),
  '-c:a libopus -b:a 112k'.split(' '), `${SITE}/tofa.webm`);

async function still(source, width, quality, out) {
  const picture = join(work, `still-${basename(out)}.png`);
  await ffmpeg(...source, '-frames:v', '1', '-vf', `scale=${width}:-1:flags=lanczos`, picture);
  await run('cwebp', ['-quiet', '-q', String(quality), '-m', '6', picture, '-o', out]);
}
const poster = ['-ss', String(STILL), '-i', MASTER];

async function moving(width, quality, out) {
  await ffmpeg('-i', MASTER, '-vf', `fps=${LOOP},scale=${width}:-1:flags=lanczos`, join(work, 'moving-%04d.png'));
  const pictures = (await readdir(work)).filter((name) => name.startsWith('moving-')).sort().map((name) => join(work, name));
  const how = ['-loop', '0', '-min_size', '-lossy', '-q', String(quality), '-m', '4', '-d', String(Math.round(1000 / LOOP))];
  await run('img2webp', [...how, ...pictures, '-o', out], { maxBuffer: 1e8 });
}

try {
  await Promise.all([
    mp4(),
    webm(),
    still(poster, 1920, 84, `${SITE}/poster.webp`),
    still(poster, 1200, 82, `${README}/film-still.webp`),
    ...FACES_SHOWN.map((out) => still(['-i', FACES], 1200, 82, out)),
    moving(1200, 80, `${README}/film.webp`),
  ]);
  console.log(`✓ ${[SITE, README, ...FACES_SHOWN].join(', ')}`);
} finally {
  await rm(work, { recursive: true });
}
