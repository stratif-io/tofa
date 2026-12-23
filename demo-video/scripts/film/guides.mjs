// Gives the pictures of out/guides the names of the guides of the site, and makes them light: they
// are flat, so 64 colours are plenty. PNG, because every site that shows a shared link reads it.
// usage: npm run film:guides (needs ffmpeg: brew install ffmpeg)
import { execFile } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import { promisify } from 'node:util';
import { GUIDES } from '../../src/film/pictures.ts';

process.chdir(new URL('../../', import.meta.url).pathname);
const SITE = '../landing/public/guides';
const COLOURS = 'split[a][b];[a]palettegen=max_colors=64:stats_mode=single:reserve_transparent=0[p];[b][p]paletteuse=dither=none';

await mkdir(SITE, { recursive: true });
await Promise.all(GUIDES.map((guide, i) =>
  promisify(execFile)('ffmpeg', ['-y', '-loglevel', 'error', '-i', `out/guides/element-${i}.png`, '-vf', COLOURS, '-pred', 'none', '-compression_level', '100', `${SITE}/${guide}.png`])));
console.log(`✓ ${SITE}: ${GUIDES.length} pictures`);
