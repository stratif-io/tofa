import { argon2id } from 'hash-wasm';
import type { Account } from './demo';

/**
 * Opens a vault as `tofa` does (tofa-core/src/crypto.rs): Argon2id makes a key from the passphrase,
 * at the cost that the file asks for, then AES-256-GCM opens the rest with it. A wrong key opens
 * nothing, and that is the only way to learn that a passphrase is wrong.
 */
export async function openVault(file: Uint8Array<ArrayBuffer>, passphrase: string): Promise<Account[] | undefined> {
  // [ "TOFAVLT" 2 ][ memory, passes, lanes ][ salt 32 ][ nonce 12 ][ sealed ]
  const cost = new DataView(file.buffer, file.byteOffset + 8, 12);
  const key = await argon2id({
    password: passphrase,
    memorySize: cost.getUint32(0, true),
    iterations: cost.getUint32(4, true),
    parallelism: cost.getUint32(8, true),
    salt: file.subarray(20, 52),
    hashLength: 32,
    outputType: 'binary',
  });
  const aes = await crypto.subtle.importKey('raw', key as Uint8Array<ArrayBuffer>, 'AES-GCM', false, ['decrypt']);
  const opened = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: file.subarray(52, 64) }, aes, file.subarray(64)).catch(() => undefined);
  if (!opened) return undefined;

  const { entries }: { entries: { id: string; name: string; secret: string }[] } = JSON.parse(new TextDecoder().decode(opened));
  return entries.map(({ id, name: full, secret }) => {
    const [issuer, name] = full.split(':');
    return { issuer, name, secret, added: Number(id.slice(id.lastIndexOf('@') + 1)) };
  });
}

/** What came out of the vault, if the passphrase was right, and how many milliseconds it took. */
export type Opening = { accounts?: Account[]; took: number; failed?: undefined } | { failed: true };

/** Opens it away from the page, which would freeze meanwhile. The memory of the key goes with the worker. */
export async function openAside(file: Uint8Array<ArrayBuffer>, passphrase: string): Promise<Opening> {
  const worker = new Worker(new URL('./open.worker.ts', import.meta.url), { type: 'module' });
  const opening = await new Promise<Opening>((resolve) => {
    worker.onmessage = ({ data }) => resolve(data);
    worker.onerror = () => resolve({ failed: true });
    worker.postMessage({ file, passphrase });
  });
  worker.terminate();
  return opening;
}
