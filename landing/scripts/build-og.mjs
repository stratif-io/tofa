// Draws public/og.png, the picture that comes with a shared link, from og.html.
import { chromium } from '@playwright/test';
import { fileURLToPath } from 'node:url';

const path = fileURLToPath(new URL('../public/og.png', import.meta.url));
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
await page.goto(new URL('og.html', import.meta.url).href, { waitUntil: 'networkidle' });
await page.screenshot({ path });
await browser.close();
console.log(`✓ wrote ${path}`);
