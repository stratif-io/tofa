// Photographs the real pages of the menu bar app, in the WebKit that runs them, at the same seconds
// of the same code as the terminals: public/film/app/.
// usage: node scripts/film/app.mjs <start: the one given to record.py>
import { execFile } from 'node:child_process';
import { mkdir, readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { ACCOUNTS } from '../../../landing/src/lib/demo.ts';
import { totp } from '../../../landing/src/lib/totp.ts';

const ROOT = new URL('../../../', import.meta.url);
const PAGES = new URL('tofa-app/src-tauri/ui/', ROOT);
const PICTURES = new URL('../../public/film/app/', import.meta.url);
const { webkit } = createRequire(new URL('landing/package.json', ROOT))('@playwright/test');
const T0 = Number(process.argv[2]);

const TYPES = { '.css': 'text/css', '.html': 'text/html', '.js': 'text/javascript', '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };
const server = createServer(async ({ url }, response) => {
  const { pathname } = new URL(url, 'http://localhost');
  const file = await readFile(new URL(`.${pathname}`, PAGES)).catch(() => null);
  response.writeHead(file ? 200 : 404, { 'content-type': TYPES[extname(pathname)] ?? 'text/plain' }).end(file);
});
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
await mkdir(PICTURES, { recursive: true });

const accounts = ACCOUNTS.map(({ issuer, name, secret }) => ({
  id: `${issuer}:${name}`, name: `${issuer}:${name}`, issuer, account: name, period: 30, digits: 6, algorithm: 'SHA1',
  codes: Object.fromEntries([-1, 0, 1, 2].map((n) => [T0 / 30 + n, totp(secret, T0 / 30 + n)])),
}));

/** What the Rust side of the app would answer. */
function backend(accounts) {
  const entries = () => accounts.map(({ codes, ...account }) => {
    const step = Math.floor(Date.now() / 30_000);
    return { ...account, code: codes[step], valid_until: (step + 1) * 30 };
  });
  const answers = {
    get_settings: () => ({ vault_path: '', theme: 'dark', lock_after_seconds: 600, check_for_updates: true }),
    vault_exists: () => true,
    unlock: entries,
    get_entries: entries,
  };
  localStorage.setItem('theme', 'dark');
  window.__TAURI__ = { core: { invoke: async (name) => answers[name]?.() ?? null }, event: { listen: async () => {} } };
}

/** The pointer on the first code. The mouse does not move while the clock is stopped: `:hover` becomes a class. */
function point() {
  if (!document.getElementById('pointed')) {
    const rules = [...document.styleSheets].flatMap((sheet) => [...sheet.cssRules]).map((rule) => rule.cssText)
      .filter((text) => /^\.account-(item|copy):hover/.test(text)).map((text) => text.replace(':hover', '.pointed'));
    document.head.append(Object.assign(document.createElement('style'), { id: 'pointed', textContent: rules.join('\n') }));
  }
  for (const name of ['.account-item', '.account-copy']) document.querySelector(name).classList.add('pointed');
}

const browser = await webkit.launch();

/** One use of the app, from the moment it is unlocked. */
async function pass(work) {
  const page = await browser.newPage({ viewport: { width: 320, height: 480 }, deviceScaleFactor: 4 });
  const time = (second) => new Date((T0 + second) * 1000 + 40);
  await page.clock.install({ time: time(17) });
  await page.addInitScript(backend, accounts);
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html`);
  await page.evaluate(() => document.fonts.ready);
  // The film draws the time bar itself, at thirty pictures a second. The caret does not blink.
  await page.addStyleTag({ content: '.otp-progress-bar{visibility:hidden}*{caret-color:transparent!important;transition:none!important;animation:none!important}' });
  await page.clock.pauseAt(time(17.5));
  await page.locator('#input-passphrase').fill('winkwink');
  await page.locator('#input-passphrase').press('Enter');
  await page.locator('.account-item').first().waitFor();

  const at = async (second) => {
    await page.clock.pauseAt(time(second));
    await page.waitForTimeout(25);
  };
  const pictures = [];
  const keep = async (name) => {
    const file = fileURLToPath(new URL(`${name}.webp`, PICTURES));
    const picture = await page.screenshot();
    pictures.push(new Promise((done, failed) => {
      const cwebp = execFile('cwebp', ['-quiet', '-lossless', '-z', '6', '-o', file, '--', '-'], (error) => (error ? failed(error) : done()));
      cwebp.stdin.end(picture);
    }));
  };
  await work({ page, at, keep });
  await page.close();
  await Promise.all(pictures);
}

await Promise.all([
  pass(async ({ at, keep }) => {
    for (let second = 18; second <= 34; second++) {
      await at(second);
      await keep(`list-${second}`);
    }
  }),
  pass(async ({ page, at, keep }) => {
    await at(20);
    for (const text of ['g', 'gi', 'git']) {
      await page.locator('#search-input').fill(text);
      await keep(`search-${text}-20`);
    }
    await at(21);
    await keep('search-git-21');
    for (const second of [22, 24]) {
      await at(second);
      await page.evaluate(point);
      await keep(`hover-${second}`);
    }
  }),
  pass(async ({ page, at, keep }) => {
    await at(20);
    await page.locator('#search-input').fill('git');
    await at(22);
    await page.evaluate(point);
    await page.evaluate(() => document.querySelector('.account-copy').click());
    await page.waitForTimeout(60);
    await keep('copied-22');
    for (const second of [22.4, 23]) {
      await at(second);
      await page.evaluate(point);
      await keep(`copied-${second}`);
    }
  }),
]);
await browser.close();
server.close();
console.log('✓ public/film/app');
