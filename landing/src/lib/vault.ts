import { HALF, isLit, WIDTH } from './blocks';
import type { Account } from './demo';
import { totp } from './totp';

/** The file of the demo vault, 1,467 bytes, has one bit for each cell of this grid. */
export const COLUMNS = 163;
export const LINES = 72;
const PITCH = LINES / 8; // Eight accounts, so nine lines each: seven of letters, two of air.

export type Lit = (x: number, y: number) => boolean;

/** The file as it is: noise. */
export const fileBits = (file: Uint8Array): Lit => (x, y) => {
  const bit = y * COLUMNS + x;
  return ((file[bit >> 3] ?? 0) >> (7 - (bit & 7)) & 1) === 1;
};

/** The same grid once the vault is open: its accounts, and their codes at this step. */
export function unlocked(accounts: readonly Account[], step: number): Lit {
  const codes = accounts.map(({ secret }) => totp(secret, step));
  const start = COLUMNS - 2 * HALF - WIDTH / 2; // Where the first half of the codes starts.
  return (x, y) => {
    const line = Math.floor(y / PITCH);
    const row = y % PITCH;
    if (x < start) return isLit(accounts[line].issuer.toUpperCase(), x, row);
    const second = COLUMNS - HALF;
    return x < second
      ? isLit(codes[line].slice(0, 3), x - start, row)
      : isLit(codes[line].slice(3), x - second - narrower(codes[line]), row);
  };
}

/** Digits are six or seven cells wide: what the last one leaves at the right edge. */
const narrower = (code: string) => (/[04]$/.test(code) ? 0 : 1);
