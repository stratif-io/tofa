import { expect, test } from '@playwright/test';
import { described } from './described';

test('the icon comes in the formats that Google reads, and SVG is not one of them', async ({ page, request }) => {
  await page.goto('/');
  const icon = await page.locator('link[rel="icon"][type="image/png"]').getAttribute('href');
  const picture = await (await request.get(icon!)).body();
  expect([picture.readUInt32BE(16), picture.readUInt32BE(20)]).toEqual([192, 192]);
});

test('the icon is also where programs look for it without reading the page', async ({ request }) => {
  const [ico, apple] = await Promise.all([request.get('/favicon.ico'), request.get('/apple-touch-icon.png')]);
  expect([ico.status(), ico.headers()['content-type']]).toEqual([200, 'image/x-icon']);
  expect([apple.status(), (await apple.body()).readUInt32BE(16)]).toEqual([200, 180]);
});

test('the home page gives its name, what it is, and a picture of it', async ({ page, request }) => {
  await page.goto('/');
  const [site, app, ...rest] = await described(page);
  expect(site).toMatchObject({ '@type': 'WebSite', name: 'TOFA', url: 'https://tofa.stratif.io/' });
  expect(app).toMatchObject({ '@type': 'SoftwareApplication', name: 'TOFA', mainEntityOfPage: 'https://tofa.stratif.io/' });
  expect(rest).toMatchObject([{ '@type': 'FAQPage' }]);
  expect((await request.get(new URL(app.image).pathname)).headers()['content-type']).toBe('image/webp');
});

test('the film is described to search engines on its own page', async ({ page }) => {
  await page.goto('/film');
  expect(await described(page)).toMatchObject([{ '@type': 'VideoObject', name: 'How TOFA works, in half a minute' }]);
});

test('a page lets search engines show its picture large, but not the one for lost visitors', async ({ page }) => {
  const robots = page.locator('meta[name="robots"]');
  await page.goto('/');
  await expect(robots).toHaveAttribute('content', 'max-image-preview:large');
  await page.goto('/does-not-exist');
  await expect(robots).toHaveAttribute('content', 'noindex');
});

test('the first page leads to the guides that people look for most', async ({ page }) => {
  await page.goto('/');
  const links = await page.locator('main a, header a').evaluateAll((all) => all.map((one) => one.getAttribute('href')));
  expect(links).toEqual(expect.arrayContaining([
    '/guides', '/guides/google-authenticator-mac', '/guides/export-google-authenticator', '/guides/export-authy',
    '/guides/authy-desktop-alternative', '/guides/export-2fa-codes', '/guides/totp-cli', '/guides/aws-cli-mfa',
  ]));
});
