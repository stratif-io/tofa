import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { account, calls, close, COMMANDS, open, openVault, unlock } from './app.js';

after(close);

const button = (page, name) => page.getByRole('button', { name });
const row = (page, name) => page.locator(`[data-account^="${name}"].account-item`);

/** All that the page holds, on screen or not. */
const everything = (page) => page.evaluate(() => document.documentElement.outerHTML);

// ----- what must never happen -----

const HOSTILE = '<img src=x onerror="document.title=\'pwned\'"><b>Bank';

test('a name from a QR code is text, never HTML', async (t) => {
  const page = await openVault(t, [HOSTILE]);
  await page.getByText(HOSTILE).first().waitFor();
  await button(page, /^<img/).click();
  await button(page, 'Delete account').click();
  await page.getByRole('dialog').getByText(HOSTILE).waitFor();
  assert.equal(await page.title(), 'TOFA');
});

test('a search is text too', async (t) => {
  const page = await openVault(t, ['AWS']);
  await page.getByRole('searchbox').fill(HOSTILE);
  await page.getByText(HOSTILE).waitFor();
  assert.equal(await page.title(), 'TOFA');
});

test('a name is text in the export as well', async (t) => {
  const page = await openVault(t, [HOSTILE]);
  await button(page, 'Export as QR code').click();
  await page.getByRole('checkbox', { name: HOSTILE }).waitFor();
  assert.equal(await page.title(), 'TOFA');
});

test('a script that got into the page anyway cannot run', async (t) => {
  const page = await open(t);
  await page.evaluate(() => {
    document.body.insertAdjacentHTML('beforeend', '<img src="x:" onerror="document.title=\'pwned\'">');
    return new Promise((done) => { setTimeout(done, 200); });
  });
  assert.equal(await page.title(), 'TOFA');
  page.problems.length = 0; // The refusal is an error in the console.
});

test('nothing can be sent anywhere but to the app', async (t) => {
  const page = await open(t);
  const sent = await page.evaluate(() => fetch('http://127.0.0.1:9/').then(() => 'sent', () => 'refused'));
  assert.equal(sent, 'refused');
  assert.match(page.problems.join(), /Content Security Policy/);
  page.problems.length = 0;
});

// ----- locking -----

test('locking leaves nothing of the vault in the page', async (t) => {
  const page = await openVault(t, ['AWS:alice']);
  await button(page, /^AWS/).click();
  await button(page, 'QR').click();
  await page.getByRole('img', { name: 'QR code' }).waitFor();
  await page.evaluate(() => window.fake.emit('session-locked', null));
  await button(page, 'Unlock').waitFor();
  assert.doesNotMatch(await everything(page), /AWS|alice|data:image/);
});

test('an answer that comes after the lock is not shown', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, /^AWS/).click();
  await page.evaluate(() => {
    window.fake.answers.generate_entry_qr = () => new Promise((done) => { setTimeout(done, 300, 'data:late'); });
  });
  await button(page, 'QR').click();
  await page.evaluate(() => window.fake.emit('session-locked', null));
  await button(page, 'Unlock').waitFor();
  await page.waitForTimeout(500);
  assert.doesNotMatch(await everything(page), /data:late/);
});

test('a lock the user did not ask for is explained', async (t) => {
  const page = await openVault(t, ['AWS']);
  await page.evaluate(() => window.fake.emit('session-locked', 'The passphrase was changed elsewhere.'));
  await page.getByText('The passphrase was changed elsewhere.').waitFor();
});

test('using the page keeps the vault open', async (t) => {
  const page = await openVault(t, ['AWS']);
  const signs = await page.evaluate(() => window.fake.calls.filter(([name]) => name === 'stay_unlocked').length);
  assert.equal(signs, 1);
});

test('the lock button locks', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, 'Lock vault').click();
  assert.deepEqual(await calls(page), [['lock', {}]]);
});

// ----- unlocking -----

test('a wrong passphrase says so and lets one try again', async (t) => {
  const page = await open(t, { answers: { unlock: { error: 'Wrong passphrase.' } } });
  await unlock(page, 'nope');
  await page.getByText('Wrong passphrase.').waitFor();
  assert.equal(await page.locator('#input-passphrase').inputValue(), '');
  assert.ok(await button(page, 'Unlock').isEnabled());
});

test('a new vault needs its passphrase twice', async (t) => {
  const page = await open(t, { exists: false });
  await page.getByLabel('Confirm passphrase').fill('correct house');
  await unlock(page, 'correct horse');
  await page.getByText('Passphrases do not match.').waitFor();
  assert.deepEqual(await calls(page), []);
});

// ----- codes -----

test('a code is replaced even if the Mac slept when it ran out', async (t) => {
  const page = await openVault(t, ['AWS'], { at: '2026-01-01T10:00:05Z' });
  const old = await row(page, 'AWS').locator('.code').textContent();
  await page.clock.fastForward('10:07');
  await page.clock.runFor(1000);
  const current = await page.evaluate(() => `N${Math.floor(Date.now() / 30000)}`);
  assert.notEqual(old, current);
  assert.equal(await row(page, 'AWS').locator('.code').textContent(), current);
});

test('codes are set right as soon as the popover shows again', async (t) => {
  const page = await openVault(t, ['AWS'], { at: '2026-01-01T10:00:05Z' });
  await page.clock.pauseAt('2026-01-01T10:00:20Z'); // WebKit puts hidden pages to sleep.
  await page.clock.setSystemTime('2026-01-01T11:00:00Z');
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await row(page, 'AWS').getByText('N58908840').waitFor();
});

test('each account counts down its own period', async (t) => {
  const slow = account('Slow', { period: 60 });
  const page = await openVault(t, ['AWS', slow], { at: '2026-01-01T10:00:05Z' });
  await page.clock.pauseAt('2026-01-01T10:00:20Z'); // However long the page took to open.
  assert.equal(await row(page, 'AWS').locator('.timer').textContent(), '10s');
  assert.equal(await row(page, 'Slow').locator('.timer').textContent(), '40s');
});

test('new codes move neither the list nor the focus', async (t) => {
  const page = await openVault(t, ['AWS', 'GitHub'], { at: '2026-01-01T10:00:05Z' });
  await button(page, /^GitHub/).focus();
  await page.clock.runFor(60_000);
  const focused = await page.evaluate(() => document.activeElement.parentElement.dataset.account);
  assert.equal(focused, 'GitHub@1');
});

test('an account deleted by another tofa leaves the list', async (t) => {
  const page = await openVault(t, ['AWS', 'GitHub'], { at: '2026-01-01T10:00:05Z' });
  await button(page, /^AWS/).click();
  await page.evaluate(() => window.fake.accounts.shift());
  await page.clock.runFor(30_000);
  await button(page, /^GitHub/).waitFor();
  assert.equal(await row(page, 'AWS').count(), 0);
});

test('Escape in the search brings every account back', async (t) => {
  const page = await openVault(t, ['AWS', 'GitHub']);
  await page.getByRole('searchbox').fill('git');
  assert.equal(await page.locator('.account-item').count(), 1);
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('.account-item').count(), 2);
});

test('a name without an issuer is not repeated', async (t) => {
  const page = await openVault(t, ['alice']);
  assert.equal(await row(page, 'alice').locator('.account-names').textContent(), 'alice');
});

// ----- copying -----

test('the code of an account is one key away', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, 'Copy the code of AWS').press('Enter');
  await page.getByText('Copied!').waitFor();
  assert.deepEqual(await calls(page), [['copy_code', { id: 'AWS@1' }]]);
});

test('⌘-click copies the code without opening the account', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, /^AWS/).click({ modifiers: ['Meta'] });
  await page.getByText('Copied!').waitFor();
  assert.deepEqual(await calls(page), [['copy_code', { id: 'AWS@1' }]]);
});

// ----- one account -----

test('an account opens with the keyboard and Escape goes back', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, /^AWS/).press('Enter');
  await button(page, 'Delete account').waitFor();
  await page.keyboard.press('Escape');
  await page.getByRole('searchbox').waitFor();
});

test('deleting an account takes two clicks', async (t) => {
  const page = await openVault(t, ['AWS', 'GitHub']);
  await button(page, /^AWS/).click();
  await button(page, 'Delete account').click();
  assert.deepEqual(await calls(page), []);
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
  await page.getByText('Deleted').waitFor();
  assert.deepEqual(await calls(page), [['delete_entry', { id: 'AWS@1' }]]);
});

test('a deletion can be called off', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, /^AWS/).click();
  await button(page, 'Delete account').click();
  await page.getByRole('dialog').getByRole('button', { name: 'Cancel' }).click();
  assert.deepEqual(await calls(page), []);
});

test('a secret shows for thirty seconds once the passphrase is given', async (t) => {
  const page = await openVault(t, ['AWS'], { at: '2026-01-01T10:00:00Z' });
  await button(page, /^AWS/).click();
  await button(page, '●●●●').click();
  await page.getByRole('dialog').getByLabel('Passphrase').fill('correct horse');
  await page.keyboard.press('Enter');
  await page.getByText('THESECRET').waitFor();
  await page.clock.runFor(30_000);
  assert.doesNotMatch(await everything(page), /THESECRET|revealed/);
});

test('a secret does not outlive its view', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, /^AWS/).click();
  await button(page, '●●●●').click();
  await page.getByRole('dialog').getByLabel('Passphrase').fill('correct horse');
  await page.keyboard.press('Enter');
  await page.getByText('THESECRET').waitFor();
  await page.keyboard.press('Escape');
  assert.doesNotMatch(await everything(page), /THESECRET|revealed/);
});

// ----- adding accounts -----

test('several addresses can be pasted at once', async (t) => {
  const page = await openVault(t, ['AWS'], {
    answers: { add_from_text: { message: 'Imported 2 account(s).', complete: true } },
  });
  const text = 'otpauth://totp/a?secret=AAAA\notpauth://totp/b?secret=BBBB';
  await button(page, 'Add account').click();
  await page.getByLabel('Or paste URIs, one per line').fill(text);
  await button(page, 'Add').last().click();
  await page.getByText('Imported 2 account(s).').waitFor();
  assert.deepEqual(await calls(page), [['add_from_text', { text }]]);
});

test('accounts left out stay on screen until they are read', async (t) => {
  const message = 'Imported 1 account(s). Left out 1: Steam (unsupported).';
  const page = await openVault(t, ['AWS'], {
    answers: { pick_and_import_files: { message, complete: false } },
    at: '2026-01-01T10:00:00Z',
  });
  await button(page, 'Add account').click();
  await button(page, /^Open files/).click();
  await page.clock.runFor(60_000);
  await page.getByText(message).click();
  assert.equal(await page.locator('.toast.visible').count(), 0);
});

test('picking no file changes nothing', async (t) => {
  const page = await openVault(t, ['AWS'], { answers: { pick_and_import_files: null } });
  await button(page, 'Add account').click();
  await button(page, /^Open files/).click();
  await page.getByRole('heading', { name: 'Add account' }).waitFor();
  assert.equal(await page.locator('.toast.visible').count(), 0);
});

test('a camera scan can be given up', async (t) => {
  const page = await openVault(t, ['AWS']);
  await button(page, 'Add account').click();
  await button(page, 'Camera').click();
  await page.getByRole('status').getByRole('button', { name: 'Cancel' }).click();
  await page.getByRole('heading', { name: 'Add account' }).waitFor();
  assert.deepEqual(await calls(page), [['scan_camera', {}], ['cancel_scan', {}]]);
  assert.equal(await page.locator('.toast.visible').count(), 0);
});

// ----- moving accounts elsewhere -----

test('only the ticked accounts are exported', async (t) => {
  const page = await openVault(t, ['AWS', 'GitHub']);
  await button(page, 'Export as QR code').click();
  await page.getByRole('checkbox', { name: 'AWS' }).uncheck();
  await button(page, /^Single QR/).click();
  await page.getByRole('heading', { name: '1 account' }).waitFor();
  assert.deepEqual(await calls(page), [['generate_selection_qr', { ids: ['GitHub@1'] }]]);
});

test('a file that was not saved is not said to be', async (t) => {
  const page = await openVault(t, ['AWS'], { answers: { save_uri_list: false } });
  await button(page, 'Export as QR code').click();
  await button(page, /^Save URI list/).click();
  assert.equal(await page.locator('.toast.visible').count(), 0);
});

// ----- settings -----

test('the settings can be read and saved', async (t) => {
  const page = await open(t);
  await button(page, 'Settings').first().click();
  await page.getByRole('heading', { name: 'Settings' }).waitFor();
  await page.getByLabel('1h').check();
  await page.getByLabel('Look for updates').uncheck();
  await button(page, 'Save').click();
  await page.getByText('Settings saved').waitFor();
  const settings = {
    vault_path: '/home/vault.enc', theme: 'dark', lock_after_seconds: 3600, check_for_updates: false,
  };
  assert.deepEqual(await calls(page), [['save_settings', { settings }]]);
});

test('a delay written by hand survives a visit to the settings', async (t) => {
  const settings = { vault_path: '/v.enc', theme: 'light', lock_after_seconds: 420, check_for_updates: true };
  const page = await open(t, { answers: { get_settings: settings } });
  await button(page, 'Settings').first().click();
  await button(page, 'Save').click();
  await page.getByText('Settings saved').waitFor();
  assert.deepEqual(await calls(page), [['save_settings', { settings }]]);
});

test('a theme that was only tried on is not kept', async (t) => {
  const page = await open(t);
  await button(page, 'Settings').first().click();
  await page.getByLabel('Light').check();
  await button(page, 'Back').click();
  assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), 'dark');
});

// ----- everybody can use it -----

test('every button has a name', async (t) => {
  const page = await openVault(t, ['AWS']);
  const nameless = await page.evaluate(() => [...document.querySelectorAll('button')]
    .filter((one) => !one.textContent.trim() && !one.ariaLabel)
    .map((one) => one.outerHTML));
  assert.deepEqual(nameless, []);
});

/** The WCAG contrast between two colours of the theme, as the page renders them. */
const contrast = (page, text, background) => page.evaluate((colors) => {
  const luminance = (color) => {
    const probe = document.body.appendChild(document.createElement('i'));
    probe.style.color = `var(${color})`;
    const channels = getComputedStyle(probe).color.match(/\d+/g).slice(0, 3).map((byte) => {
      const value = byte / 255;
      return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
    });
    probe.remove();
    return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
  };
  const [dark, light] = colors.map(luminance).sort((a, b) => a - b);
  return (light + 0.05) / (dark + 0.05);
}, [text, background]);

const READABLE = 4.5; // WCAG AA

for (const theme of ['light', 'dark']) {
  for (const color of ['--text-muted', '--text-subtle', '--brand', '--warning', '--danger', '--success']) {
    test(`${color} is readable in the ${theme} theme`, async (t) => {
      const page = await open(t);
      await page.evaluate((name) => window.applyTheme(name), theme);
      const measured = await contrast(page, color, '--bg');
      assert.ok(measured >= READABLE, `${measured.toFixed(2)}:1`);
    });
  }
}

// ----- the app and its pages -----

test('the app offers nothing that no page uses', async (t) => {
  const page = await open(t);
  const scripts = await page.evaluate(() => Promise.all(['app', 'about'].map(async (name) => (await fetch(`js/${name}.js`)).text())));
  const unused = Object.keys(COMMANDS).filter((name) => !scripts.join().includes(`'${name}'`));
  assert.deepEqual(unused, []);
});
