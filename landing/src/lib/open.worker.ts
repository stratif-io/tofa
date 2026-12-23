import { openVault } from './open';

addEventListener('message', async ({ data: { file, passphrase } }) => {
  const start = performance.now();
  try {
    const accounts = await openVault(file, passphrase);
    postMessage({ accounts, took: Math.round(performance.now() - start) });
  } catch {
    postMessage({ failed: true });
  }
});
