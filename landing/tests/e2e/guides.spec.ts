import { readdirSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { described } from './described';

const guides = readdirSync('src/content/guides').map((file) => `/guides/${file.replace('.md', '')}`);

for (const path of ['/', '/film', '/guides', ...guides]) {
  test(`${path} is no wider than a phone`, async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    await page.goto(path);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360);
  });
}

for (const path of guides) {
  test(`${path} tells search engines what readers see`, async ({ page }) => {
    const address = `https://tofa.stratif.io${path}`;
    await page.goto(path);
    const updated = await page.locator('header time').first().getAttribute('datetime');
    expect(await described(page)).toMatchObject([
      { '@type': 'Article', headline: await page.locator('h1').textContent(), mainEntityOfPage: address, image: `${address}.png`, dateModified: `${updated}T00:00:00.000Z` },
      { '@type': 'BreadcrumbList' },
    ]);
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', address);
    await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', `${address}.png`);
  });

  test(`${path} shows its picture, which has a text for who cannot see it`, async ({ page }) => {
    await page.goto(path);
    const picture = page.locator(`article img[src="${path}.png"]`);
    await expect(picture).toHaveAttribute('alt', /\w{3,} \w+/);
    await expect(picture).toHaveJSProperty('naturalWidth', 1600);
  });
}

test('the bar of a guide leads to the others', async ({ page }) => {
  await page.goto(guides[0]);
  await page.getByRole('navigation', { name: 'Shortcuts' }).getByRole('link', { name: 'Guides' }).click();
  await expect(page).toHaveURL('/guides');
});

test('on a phone, each cell of a table carries the title of its column', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto('/guides/mac-authenticator-apps');
  const title = await page.locator('td', { hasText: '$3.99' }).evaluate((cell) => getComputedStyle(cell, '::before').content);
  expect(title).toBe('"Price"');
});

test('a page has one address: with a slash at the end, it leads to the one without', async ({ request }) => {
  const answer = await request.get(`${guides[0]}/`, { maxRedirects: 0 });
  expect([answer.status(), answer.headers().location]).toEqual([301, guides[0]]);
});

test('the site map says when a guide was last checked, and does not guess for the rest', async ({ request }) => {
  const map = await (await request.get('/sitemap-0.xml')).text();
  expect(map).toContain('<url><loc>https://tofa.stratif.io/</loc></url><url><loc>https://tofa.stratif.io/film</loc></url>');
  expect(map).toMatch(/<loc>https:\/\/tofa\.stratif\.io\/guides\/totp-cli<\/loc><lastmod>\d{4}-\d\d-\d\d/);
});
