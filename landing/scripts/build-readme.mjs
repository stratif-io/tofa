// Draws the top of the project's README in docs/readme/: the first screen of the site, with its
// countdown (header.svg), and without it for who asks for less motion (header-still.svg). GitHub
// shows them as pictures, without fonts nor scripts, so the letters are drawn and what moves is in
// the file itself.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as fontkit from 'fontkit';
import { digits, HALF, ROWS, TALL } from '../src/lib/blocks.ts';

const [WIDTH, HEIGHT, MARGIN] = [1280, 540, 40];
const SIZE = 134;

const font = fontkit.openSync(fileURLToPath(new URL('../src/assets/fonts/schibsted-grotesk.woff2', import.meta.url))).getVariation({ wght: 900 });

/** A line of the headline, set as on the site. */
function line(text, baseline) {
  const scale = SIZE / font.unitsPerEm;
  let x = MARGIN - 0.045 * SIZE;
  const { glyphs, positions } = font.layout(text);
  return glyphs.map(({ path }, i) => {
    const drawn = path.scale(scale, -scale).translate(x, baseline).toSVG();
    x += positions[i].xAdvance * scale - 0.052 * SIZE;
    return drawn.replace(/\d+\.\d+/g, (number) => String(+(+number).toFixed(1)));
  }).join('');
}

/** A code, in two halves that take the whole width. */
function code(number, moves = '') {
  const [gap, top] = [68, HEIGHT - MARGIN - 196];
  const [across, down] = [(WIDTH - 2 * MARGIN - gap) / 2 / HALF, 196 / (ROWS * TALL)];
  const drawn = digits(number);
  const half = (from, x) => `<path transform="translate(${x} ${top}) scale(${across.toFixed(4)} ${down.toFixed(4)})" d="${drawn.slice(from, from + 3).join('')}"/>`;
  return `<g>${half(0, MARGIN)}${half(3, MARGIN + across * HALF + gap)}${moves}</g>`;
}

/** `<animate>` for as long as the picture is shown. */
const animate = (attribute, seconds, how) => `<animate attributeName="${attribute}" dur="${seconds}s" repeatCount="indefinite" ${how}/>`;

/** The header: `left` is the share of the thirty seconds that it shows, or nothing to count down. */
function header(left) {
  const moves = left === undefined;
  const codes = moves
    ? code('856429', animate('opacity', 60, 'values="1;0" calcMode="discrete"')) + code('528936', animate('opacity', 60, 'values="0;1" calcMode="discrete"'))
    : code('856429');
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDTH} ${HEIGHT}" role="img" aria-labelledby="title">
<title id="title">TOFA. Leave your phone in your pocket.</title>
<defs>
<mask id="face"><rect x="18" y="10" width="92" height="108" fill="#fff"/><rect x="40" y="46" width="18" height="18" rx="3"/><g fill="none" stroke="#000" stroke-width="4.5" stroke-linecap="round"><path d="M70 56Q79 50 88 56"/><path d="M48 82Q64 94 80 82"/></g></mask>
<g id="words">
<path d="${line('Leave your phone', 142)}"/>
<path d="${line('in your pocket.', 142 + 0.88 * SIZE)}"/>
<g transform="translate(${WIDTH - MARGIN - 92 * 1.08} 40) scale(1.08) translate(-18 -10)"><path mask="url(#face)" d="M64 14C78 14 92 18 102 22C104 23 106 25 106 28V60C106 86 90 104 66 114C65 114 63 114 62 114C38 104 22 86 22 60V28C22 25 24 23 26 22C36 18 50 14 64 14Z"/><rect x="46" y="52" width="6" height="6" rx="1"/></g>
<g shape-rendering="crispEdges">${codes}</g>
</g>
<clipPath id="left"><rect width="${moves ? WIDTH : WIDTH * left}" height="${HEIGHT}">${moves ? animate('width', 30, `values="${WIDTH};0"`) : ''}</rect></clipPath>
</defs>
<rect width="${WIDTH}" height="${HEIGHT}" fill="#0a0a12"/>
<g color="#b89eff" fill="currentColor">${moves ? animate('color', 30, 'values="#b89eff;#fbbf24;#f87171" keyTimes="0;0.7;0.8667" calcMode="discrete"') : ''}
<use href="#words"/>
<g clip-path="url(#left)"><rect width="${WIDTH}" height="${HEIGHT}"/><use href="#words" fill="#0a0a12"/></g>
</g>
</svg>
`;
}

const folder = new URL('../../docs/readme/', import.meta.url);
mkdirSync(folder, { recursive: true });
for (const [name, left] of [['header.svg'], ['header-still.svg', 0.62]]) {
  const svg = header(left);
  writeFileSync(new URL(name, folder), svg);
  console.log(`✓ wrote docs/readme/${name}, ${(svg.length / 1024).toFixed(1)} KB`);
}
