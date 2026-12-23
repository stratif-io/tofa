// Draws the icons of the site and of the documentation from public/favicon.svg. Browsers take the
// SVG. Google does not read it and wants a picture, an iPhone wants a ground behind it, and many
// programs only look for favicon.ico.
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs';
import { chromium } from '@playwright/test';

const site = new URL('../public/', import.meta.url);
const docs = new URL('../../docs/book/theme/', import.meta.url);
const svg = readFileSync(new URL('favicon.svg', site), 'utf8');

const browser = await chromium.launch();
const page = await browser.newPage();

/** The icon as a PNG of `size` pixels. On a ground, it leaves room around it. */
async function draw(size, ground) {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<style>body { margin: 0; background: ${ground ?? 'transparent'}; } svg { display: block; box-sizing: border-box; height: 100vh; padding: ${ground ? '17vh' : 0}; }</style>${svg}`);
  return page.screenshot({ omitBackground: !ground });
}

/** Several PNGs in one ICO: a header, a line of sixteen bytes for each, then the pictures. */
function ico(pictures) {
  const head = Buffer.alloc(6 + 16 * pictures.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pictures.length, 4);
  pictures.reduce((offset, { size, png }, i) => {
    const line = 6 + 16 * i;
    head.writeUInt8(size, line);
    head.writeUInt8(size, line + 1);
    head.writeUInt16LE(1, line + 4);
    head.writeUInt16LE(32, line + 6);
    head.writeUInt32LE(png.length, line + 8);
    head.writeUInt32LE(offset, line + 12);
    return offset + png.length;
  }, head.length);
  return Buffer.concat([head, ...pictures.map(({ png }) => png)]);
}

const small = [];
for (const size of [16, 32, 48]) small.push({ size, png: await draw(size) });
writeFileSync(new URL('favicon.ico', site), ico(small));
writeFileSync(new URL('favicon.png', site), await draw(192));
writeFileSync(new URL('apple-touch-icon.png', site), await draw(180, '#0a0a12'));
await browser.close();

for (const name of ['favicon.svg', 'favicon.png']) copyFileSync(new URL(name, site), new URL(name, docs));
console.log('✓ wrote the icons of the site and of the documentation');
