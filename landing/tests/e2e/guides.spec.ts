import { readdirSync } from 'node:fs';
import { expect, test } from '@playwright/test';

const guides = readdirSync('src/content/guides').map((file) => `/guides/${file.replace('.md', '')}`);

for (const path of ['/', '/guides', ...guides]) {
  test(`${path} is no wider than a phone`, async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    await page.goto(path);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360);
  });
}

for (const path of guides) {
  test(`${path} says what it is, and where`, async ({ page }) => {
    await page.goto(path);
    await expect(page.locator('h1')).toHaveCount(1);
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', `https://tofa.stratif.io${path}`);
    const kinds = await page.locator('script[type="application/ld+json"]').evaluateAll((all) => all.map((one) => JSON.parse(one.textContent!)['@type']));
    expect(kinds).toEqual(['TechArticle', 'BreadcrumbList']);
  });
}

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
  expect(map).toContain('<url><loc>https://tofa.stratif.io/</loc></url>');
  expect(map).toMatch(/<loc>https:\/\/tofa\.stratif\.io\/guides\/totp-cli<\/loc><lastmod>\d{4}-\d\d-\d\d/);
});
