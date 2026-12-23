import { expect, test, type Page } from '@playwright/test';

const second = (page: Page) => page.locator('video').evaluate((film: HTMLVideoElement) => Math.floor(film.currentTime));

test('the first page leads to the one of the film', async ({ page }) => {
  await page.goto('/');
  await page.locator('#film').getByRole('link', { name: 'step by step' }).click();
  await expect(page).toHaveURL('/film');
  await expect(page.locator('h1')).toHaveText('How TOFA works, in half a minute.');
});

test('the film is what its page shows first, whole', async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await page.goto('/film');
  await expect(page.locator('video')).toBeInViewport({ ratio: 0.99 });
});

test('an address opens the film at the moment that it gives', async ({ page }) => {
  await page.goto('/film?t=17');
  await expect.poll(() => second(page)).toBeGreaterThanOrEqual(17);
  await expect(page.locator('[data-now]')).toContainText('In your shell.');
});

test('a click on a moment plays it, with its sound, and gives its address', async ({ page }) => {
  await page.goto('/film');
  await page.getByRole('link', { name: /Keep it forever/ }).click();
  await expect.poll(() => second(page)).toBeGreaterThanOrEqual(9);
  await expect(page.locator('video')).toHaveJSProperty('muted', false);
  await expect(page.locator('video')).toBeInViewport({ ratio: 0.99 });
  await expect(page).toHaveURL('/film?t=9');
});
