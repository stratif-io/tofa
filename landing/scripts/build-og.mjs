// Draws public/og.png, the picture that comes with a shared link, from og.html.
import { chromium } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { digits, HALF, ROWS, TALL } from '../src/lib/blocks.ts';

const path = fileURLToPath(new URL('../public/og.png', import.meta.url));
const drawn = digits('856429'); // The code of the film.
const halves = [drawn.slice(0, 3).join(''), drawn.slice(3).join('')];

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
await page.goto(new URL('og.html', import.meta.url).href);
await page.evaluate(([halves, viewBox]) => draw(halves, viewBox), [halves, `0 0 ${HALF} ${ROWS * TALL}`]);
await page.screenshot({ path });
await browser.close();
console.log(`✓ wrote ${path}`);
