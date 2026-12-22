import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { calls, close, open } from './app.js';

after(close);

const about = (test, answers) => open(test, { page: 'about.html', answers });

test('the versions are shown', async (t) => {
  const page = await about(t, {});
  await page.getByText('1.2.3').waitFor();
  await page.getByText('4.5.6').waitFor();
});

test('an update is offered, and installed on a click', async (t) => {
  const page = await about(t, { check_for_updates: '9.9.9' });
  await page.getByRole('button', { name: 'Check for updates' }).click();
  await page.getByRole('button', { name: 'Download v9.9.9' }).click();
  await page.getByText('Downloading update…').waitFor();
  assert.equal((await calls(page)).at(-1)[0], 'download_and_install');
});

test('an update nobody asked for is not installed', async (t) => {
  const page = await about(t, { check_for_updates: '9.9.9', take_pending_download: false });
  await page.getByText('1.2.3').waitFor();
  assert.deepEqual((await calls(page)).map(([name]) => name), ['get_versions', 'take_pending_download']);
});

test('an update asked for in the tray is installed once', async (t) => {
  const page = await about(t, { check_for_updates: '9.9.9' });
  await page.getByText('1.2.3').waitFor();
  await page.evaluate(() => {
    let asked = true;
    window.fake.answers.take_pending_download = () => [asked, asked = false][0];
    window.fake.emit('trigger-download');
    window.fake.emit('trigger-download');
  });
  await page.getByText('Downloading update…').waitFor();
  const downloads = (await calls(page)).filter(([name]) => name === 'download_and_install');
  assert.equal(downloads.length, 1);
});

test('a check that fails says why', async (t) => {
  const page = await about(t, { check_for_updates: { error: 'no network' } });
  await page.getByRole('button', { name: 'Check for updates' }).click();
  await page.getByText('no network').waitFor();
});
