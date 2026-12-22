import { test, expect, type Page } from '@playwright/test';

test('home page renders with all key sections', async ({ page }) => {
  await page.goto('/');
  await expect(page).toHaveTitle(/TOFA/);
  await expect(page.locator('h1')).toContainText('Stop grabbing your');
  await expect(page.locator('#demos')).toBeVisible();
  await expect(page.locator('#install')).toBeVisible();
  await expect(page.locator('#faq')).toBeVisible();
});

test('SEO metadata is present', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('meta[name="description"]')).toHaveAttribute('content', /TOTP authenticator/);
  await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', /og\.png$/);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', 'https://tofa.stratif.io');
  const jsonLd = await page.locator('script[type="application/ld+json"]').all();
  expect(jsonLd.length).toBeGreaterThanOrEqual(3);
});

test('the page needs nothing that its security policy refuses', async ({ page }) => {
  const errors: string[] = [];
  page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
  await openTab(page, 'macOS');
  await page.locator('#demos').scrollIntoViewIfNeeded();
  await page.waitForLoadState('networkidle');
  expect(errors).toEqual([]);
});

test('404 page renders', async ({ page }) => {
  await page.goto('/does-not-exist');
  await expect(page.locator('h1')).toContainText(/not found/i);
});

/** The tabs only answer once React has taken them over, which it does when they come into view. */
async function openTab(page: Page, name: string) {
  await page.goto('/#install');
  await expect(page.locator('#install astro-island')).not.toHaveAttribute('ssr');
  await page.getByRole('tab', { name }).click();
}

test('install tabs render: shell tab is default, macOS tab shows brew command', async ({ page }) => {
  await page.goto('/#install');
  await expect(page.locator('#install').getByText('tofa.stratif.io/install.sh').first()).toBeVisible();
  await openTab(page, 'macOS');
  await expect(page.locator('#install').getByText('brew install tofa').first()).toBeVisible();
});

test('the download button always gives the latest app', async ({ page }) => {
  await openTab(page, 'macOS');
  await expect(page.getByRole('link', { name: /download/i }))
    .toHaveAttribute('href', 'https://github.com/stratif-io/tofa/releases/latest/download/Tofa.dmg');
});

test('the help for the first launch opens and closes with the keyboard', async ({ page }) => {
  await openTab(page, 'macOS');
  await page.getByRole('button', { name: /first launch/i }).press('Enter');
  const help = page.getByRole('dialog', { name: 'First launch on macOS' });
  await expect(help).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(help).toBeHidden();
});
