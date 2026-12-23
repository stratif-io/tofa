/**
 * One-time codes as every authenticator computes them (RFC 6238): HMAC-SHA1, six digits, a new one
 * every thirty seconds. The browser's own crypto only answers later, and the code has to be there
 * when the page is first drawn.
 */
const BASE32 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
const BLOCK = 64;

function decode(secret: string): number[] {
  const bytes: number[] = [];
  let held = 0;
  let bits = 0;
  for (const letter of secret) {
    held = (held << 5) | BASE32.indexOf(letter);
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.push(held >> bits);
      held &= (1 << bits) - 1;
    }
  }
  return bytes;
}

const rotate = (word: number, by: number) => (word << by) | (word >>> (32 - by));
const toBytes = (word: number) => [24, 16, 8, 0].map((shift) => (word >>> shift) & 0xff);

function sha1(message: number[]): number[] {
  const bytes = [...message, 0x80];
  while (bytes.length % BLOCK !== 56) bytes.push(0);
  bytes.push(0, 0, 0, 0, ...toBytes(message.length * 8));

  const hash = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
  for (let start = 0; start < bytes.length; start += BLOCK) {
    const words: number[] = [];
    for (let i = 0; i < 80; i++) {
      const at = start + i * 4;
      words[i] = i < 16
        ? (bytes[at] << 24) | (bytes[at + 1] << 16) | (bytes[at + 2] << 8) | bytes[at + 3]
        : rotate(words[i - 3] ^ words[i - 8] ^ words[i - 14] ^ words[i - 16], 1);
    }
    let [a, b, c, d, e] = hash;
    words.forEach((word, i) => {
      const [mix, constant] =
        i < 20 ? [(b & c) | (~b & d), 0x5a827999]
        : i < 40 ? [b ^ c ^ d, 0x6ed9eba1]
        : i < 60 ? [(b & c) | (b & d) | (c & d), 0x8f1bbcdc]
        : [b ^ c ^ d, 0xca62c1d6];
      const next = (rotate(a, 5) + mix + e + constant + word) | 0;
      [a, b, c, d, e] = [next, a, rotate(b, 30), c, d];
    });
    [a, b, c, d, e].forEach((word, i) => { hash[i] = (hash[i] + word) | 0; });
  }
  return hash.flatMap(toBytes);
}

function hmac(key: number[], message: number[]): number[] {
  const padded = [...key, ...Array<number>(BLOCK - key.length).fill(0)];
  const inner = sha1([...padded.map((byte) => byte ^ 0x36), ...message]);
  return sha1([...padded.map((byte) => byte ^ 0x5c), ...inner]);
}

/** The code of a base32 secret during one step of thirty seconds, counted since 1970. */
export function totp(secret: string, step: number): string {
  const mac = hmac(decode(secret), [0, 0, 0, 0, ...toBytes(step)]);
  const at = mac[19] & 0x0f;
  const number = ((mac[at] & 0x7f) << 24) | (mac[at + 1] << 16) | (mac[at + 2] << 8) | mac[at + 3];
  return String(number % 1_000_000).padStart(6, '0');
}

/** The way TOFA prints a code, in two halves that are easier to read. */
export const spaced = (code: string) => `${code.slice(0, 3)} ${code.slice(3)}`;
