// The real pages in the engine that macOS gives the app, under the app's own
// security policy. Only the Rust side is fake, and it refuses any command or
// argument that the real one would not understand.

import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname } from 'node:path';
import { webkit } from 'playwright-core';

const APP = new URL('../src-tauri/', import.meta.url);
const TYPES = {
  '.css': 'text/css',
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.woff2': 'font/woff2',
};

const config = JSON.parse(await readFile(new URL('tauri.conf.json', APP), 'utf8'));

const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, 'http://localhost');
  const file = await readFile(new URL(`ui${pathname}`, APP)).catch(() => null);
  response.writeHead(file ? 200 : 404, {
    'content-security-policy': config.app.security.csp,
    'content-type': TYPES[extname(pathname)] ?? 'text/plain',
  });
  response.end(file);
});
await new Promise((ready) => { server.listen(0, '127.0.0.1', ready); });
const browser = await webkit.launch();

export async function close() {
  await browser.close();
  server.close();
}

/** Each command of the app, with the arguments that the page has to give. */
export const COMMANDS = Object.fromEntries(
  [...(await readFile(new URL('src/commands.rs', APP), 'utf8'))
    .matchAll(/#\[tauri::command\]\npub (?:async )?fn (\w+)\(([^)]*)\)/g)]
    .map(([, name, signature]) => [name, argumentsOf(signature)]),
);

/** `data_uri: String, app: AppHandle` → `['dataUri']` */
function argumentsOf(signature) {
  const given = signature.matchAll(/(\w+): (?!AppHandle|State)/g);
  return [...given].map(([, name]) => name.replace(/_(\w)/g, (_, letter) => letter.toUpperCase())).sort();
}

/** Runs in the page before its own scripts, as Tauri's does. */
function fakeApp({ commands, accounts, exists, answers }) {
  const listeners = {};
  const now = () => Math.floor(Date.now() / 1000);
  // The code is the number of the period, so that tests can tell which it is.
  const withCode = (account) => {
    const step = Math.floor(now() / account.period);
    return { ...account, code: `N${step}`, valid_until: (step + 1) * account.period };
  };
  const entries = () => accounts.map(withCode);
  const drawn = (name) => ({ name, data_uri: 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=' });
  const fake = {
    calls: [],
    mistakes: [],
    accounts,
    emit: (event, payload) => (listeners[event] ?? []).forEach((heard) => heard({ payload })),
    answers: {
      get_settings: () => ({ vault_path: '/home/vault.enc', theme: 'dark', lock_after_seconds: 600, check_for_updates: true }),
      vault_exists: () => exists,
      unlock: entries,
      create_vault: entries,
      get_entries: entries,
      get_masked_uri: () => 'otpauth://totp/masked',
      get_versions: () => ({ app: '1.2.3', core: '4.5.6' }),
      reveal: () => ({ secret: 'THESECRET', uri: 'otpauth://totp/revealed' }),
      generate_entry_qr: () => drawn('').data_uri,
      generate_selection_qr: () => drawn('').data_uri,
      generate_otpauth_list: ({ ids }) => accounts.filter(({ id }) => ids.includes(id)).map(({ name }) => drawn(name)),
      scan_camera: () => new Promise((_, fail) => { fake.stopScan = fail; }),
      cancel_scan: () => fake.stopScan('The scan was cancelled.'),
      delete_entry: ({ id }) => { accounts.splice(accounts.findIndex((account) => account.id === id), 1); },
      ...Object.fromEntries(Object.entries(answers).map(([name, answer]) => [name, () => answer])),
    },
  };
  window.fake = fake;
  const invoke = async (name, args = {}) => {
    const given = Object.keys(args).sort();
    if (String(commands[name]) !== String(given)) fake.mistakes.push(`${name}(${given})`);
    fake.calls.push([name, args]);
    const answer = fake.answers[name]?.(args) ?? null;
    if (answer?.error) throw answer.error;
    return answer;
  };
  const listen = async (event, heard) => { (listeners[event] ??= []).push(heard); };
  window.__TAURI__ = { core: { invoke }, event: { listen } };
}

export const account = (name, more = {}) => {
  const [issuer, login] = name.includes(':') ? name.split(':') : ['', name];
  return {
    id: `${name}@1`,
    name,
    issuer,
    account: login,
    period: 30,
    digits: 6,
    algorithm: 'SHA1',
    created_at: '2026-01-01',
    ...more,
  };
};

/**
 * Open a page of the app. `answers` are what some commands return, where
 * `{ error }` makes one fail. The test fails if the page broke a rule of the
 * app: an unknown command, a script error, a blocked request.
 */
export async function open(test, { page: name = 'index.html', accounts = [], exists = true, answers = {}, at } = {}) {
  const page = await browser.newPage({ viewport: { width: 320, height: 480 }, deviceScaleFactor: 2 });
  page.setDefaultTimeout(15_000); // A cold WebKit on a busy machine takes seconds.
  if (at) await page.clock.install({ time: new Date(at) });
  const problems = [];
  page.on('pageerror', (error) => problems.push(error.message));
  page.on('console', (message) => {
    if (message.type() === 'error') problems.push(message.text());
  });
  await page.addInitScript(fakeApp, { commands: COMMANDS, accounts, exists, answers });
  await page.goto(`http://127.0.0.1:${server.address().port}/${name}`);
  page.problems = problems;
  test.after(async () => {
    problems.push(...await page.evaluate(() => window.fake.mistakes));
    await page.close();
    if (problems.length) throw new Error(problems.join('\n'));
  });
  return page;
}

export async function unlock(page, passphrase = 'correct horse') {
  await page.locator('#input-passphrase').fill(passphrase);
  await page.locator('#btn-unlock-submit').click();
}

/** The same, with the vault open. */
export async function openVault(test, names, options = {}) {
  const accounts = names.map((name) => (typeof name === 'string' ? account(name) : name));
  const page = await open(test, { accounts, ...options });
  await unlock(page);
  await page.getByRole('searchbox').waitFor();
  return page;
}

/** What the page asked of the app, without what it does by itself. */
export const calls = (page) => page.evaluate(() => {
  const byItself = ['get_entries', 'get_masked_uri', 'get_settings', 'stay_unlocked', 'unlock', 'vault_exists'];
  return window.fake.calls.filter(([name]) => !byItself.includes(name));
});
