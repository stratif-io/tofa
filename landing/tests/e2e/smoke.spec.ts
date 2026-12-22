import { test, expect, type Page } from '@playwright/test';
import { ACCOUNTS } from '../../src/lib/demo';
import { spaced, totp } from '../../src/lib/totp';

const BIRTH = 59932429; // The step of a code whose digits are known: 856 429.
const [GITHUB, , AWS] = ACCOUNTS;

// Not the time zone where the page was built, which is that of a visitor only by chance.
test.use({ timezoneId: 'Asia/Tokyo' });

/** Opens the page at this second of that code's life. */
async function openAt(page: Page, second: number, path = '/') {
  await page.clock.setSystemTime((BIRTH * 30 + second) * 1000);
  await page.goto(path);
}

/** The pieces of interface only answer once React has taken them over, near the screen. */
async function wake(page: Page, section: string) {
  await page.locator(section).scrollIntoViewIfNeeded();
  await expect(page.locator(`${section} astro-island[ssr]`)).toHaveCount(0);
}

test('home page renders with all key sections', async ({ page }) => {
  await page.goto('/');
  await expect(page).toHaveTitle(/TOFA/);
  await expect(page.locator('h1')).toHaveCount(1);
  await expect(page.locator('h1')).toContainText('Leave your phone');
  for (const section of ['film', 'faces', 'scripts', 'import', 'security', 'compare', 'install', 'faq']) {
    await expect(page.locator(`#${section} h2`).first()).toBeVisible();
  }
});

test('SEO metadata is present', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('meta[name="description"]')).toHaveAttribute('content', /TOTP authenticator/);
  await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', /og\.png$/);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', 'https://tofa.stratif.io');
  const jsonLd = await page.locator('script[type="application/ld+json"]').all();
  expect(jsonLd.length).toBeGreaterThanOrEqual(4);
});

test('the whole page works without an error, under its security policy', async ({ page }) => {
  const errors: string[] = [];
  page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
  page.on('pageerror', ({ message }) => errors.push(message));
  await page.goto('/');
  for (const section of ['film', 'faces', 'import', 'security', 'install', 'faq']) {
    await page.locator(`#${section}`).scrollIntoViewIfNeeded();
  }
  await page.waitForLoadState('networkidle');
  expect(await page.evaluate(() => [...document.fonts].filter(({ status }) => status === 'error').length)).toBe(0);
  expect(errors).toEqual([]);
});

test('404 page renders', async ({ page }) => {
  await page.goto('/does-not-exist');
  await expect(page.locator('h1')).toContainText(/not found/i);
});

test('the first screen counts down a real code, and the next one follows it', async ({ page }) => {
  await openAt(page, 27);
  await expect(page.locator('html')).toHaveAttribute('data-urgency', 'now');
  await expect(page.locator('[data-time]').first()).toContainText(/A real code, for the next \d seconds?/);
  await expect(page.locator('[data-code="AWS"]')).toHaveText(totp(AWS.secret, BIRTH));
  await expect(page.locator('[data-code="AWS"]')).toHaveText(totp(AWS.secret, BIRTH + 1));
  await expect(page.locator('html')).toHaveAttribute('data-urgency', 'calm');
});

test('the focus is shown on the field too, which covers what has it', async ({ page }) => {
  await openAt(page, 2);
  await page.keyboard.press('Tab'); // "Skip to content".
  await page.keyboard.press('Tab');
  await expect(page.locator('.gauge-field a').first()).toHaveCSS('outline-style', 'solid');
});

test('the field waits for the new code and its colour before it fills again', async ({ page }) => {
  await page.goto('/');
  const covered = await page.evaluate(() => {
    const field = document.querySelector('.gauge-field')!;
    const [countdown] = field.getAnimations();
    countdown.pause();
    return [50, 15_000, 29_999].map((ms) => {
      countdown.currentTime = ms;
      return Math.max(0, Math.round((field.getBoundingClientRect().right / innerWidth) * 100));
    });
  });
  expect(covered).toEqual([0, 50, 0]); // Percents of the screen.
});

test('once the first screen is gone, a bar keeps the code and the way to install', async ({ page }) => {
  await openAt(page, 5);
  const bar = page.getByRole('navigation', { name: 'Shortcuts' });
  await expect(bar).toBeHidden();
  await page.locator('#security').scrollIntoViewIfNeeded();
  await expect(bar).toContainText(spaced('856429'));
  await bar.getByRole('link', { name: 'Install' }).click();
  await expect(page.locator('#install h2').first()).toBeInViewport();
});

test('the film fits in a low window, and stops when it is left', async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 650 });
  await page.goto('/');
  await page.getByRole('button', { name: 'Play with sound' }).click();
  const film = page.locator('#film video');
  await expect(film).toBeInViewport({ ratio: 1 });
  await expect(film).toHaveJSProperty('paused', false);
  await page.locator('#faq').scrollIntoViewIfNeeded();
  await expect(film).toHaveJSProperty('paused', true);
});

test('a click on the big digits copies them', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'only Chromium lets a test read the clipboard');
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await openAt(page, 5);
  await page.getByRole('button', { name: 'Copy the current code' }).click();
  await expect(page.locator('[data-time]').first()).toContainText(/Copied\. You have \d+ seconds/);
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('856429');
});

test('the shell, the terminal and the app show the same code', async ({ page }) => {
  await openAt(page, 3);
  await wake(page, '#faces');
  const shell = page.getByLabel('Type a tofa command');
  await shell.fill('tofa code github');
  await shell.press('Enter');
  const terminal = page.getByRole('listbox', { name: 'Accounts' });
  await expect(page.locator('#faces').getByText(spaced('856429'), { exact: true })).toHaveCount(2); // Shell, terminal.
  await expect(page.getByRole('button', { name: /GitHub sirwink 856429/ })).toBeVisible();

  await terminal.focus();
  await terminal.press('j');
  await expect(terminal.getByRole('option', { selected: true })).toContainText('npm');
  await terminal.press('/');
  await page.keyboard.type('git');
  await expect(terminal.getByRole('option')).toHaveCount(2);
});

test('only its passphrase opens the vault', async ({ page }) => {
  await page.goto('/');
  await wake(page, '#security');
  const passphrase = page.getByLabel('Passphrase');
  await passphrase.fill('hunter2');
  await passphrase.press('Enter');
  await expect(page.getByText(/Wrong passphrase\. Your browser took \d+ ms/)).toBeVisible();
  await passphrase.fill('winkwink');
  await passphrase.press('Enter');
  await expect(page.getByRole('img', { name: /The vault, open/ })).toBeVisible();
  await expect(page.getByText(/just opened it, in \d+ ms, and nothing was sent/)).toBeVisible();
});

test('install tabs: the shell comes first, Homebrew shows its commands', async ({ page }) => {
  await page.goto('/#install');
  await wake(page, '#install');
  await expect(page.locator('#install').getByText('tofa.stratif.io/install.sh')).toBeVisible();
  await page.getByRole('tab', { name: 'Homebrew' }).click();
  await expect(page.locator('#install').getByText('brew install stratif-io/tofa/tofa', { exact: true })).toBeVisible();
});

test('the download button always gives the latest app', async ({ page }) => {
  await page.goto('/#install');
  await expect(page.getByRole('link', { name: /download/i }))
    .toHaveAttribute('href', 'https://github.com/stratif-io/tofa/releases/latest/download/Tofa.dmg');
});

test('the help for the first launch opens and closes with the keyboard', async ({ page }) => {
  await page.goto('/#install');
  await wake(page, '#install');
  await page.getByRole('button', { name: /first launch/i }).press('Enter');
  const help = page.getByRole('dialog', { name: 'First launch on macOS' });
  await expect(help).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(help).toBeHidden();
});
