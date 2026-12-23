// @vitest-environment node
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { ACCOUNTS } from '../src/lib/demo';
import { openVault } from '../src/lib/open';
import { COLUMNS, fileBits, LINES, unlocked } from '../src/lib/vault';

const file = new Uint8Array(readFileSync('public/demo-vault.enc'));

const row = (lit: (x: number, y: number) => boolean, y: number, from: number, to: number) =>
  Array.from({ length: to - from }, (_, i) => (lit(from + i, y) ? '#' : '.')).join('');

describe('the demo vault', () => {
  it('holds the accounts that the rest of the page shows', async () => {
    expect(await openVault(file, 'winkwink')).toEqual(ACCOUNTS);
  });

  it('gives nothing to another passphrase', async () => {
    expect(await openVault(file, 'hunter2')).toBeUndefined();
  });
});

describe('the drawing of the vault', () => {
  it('has one cell for each bit of the 1,467 bytes', () => {
    expect(COLUMNS * LINES).toBe(1467 * 8);
  });

  it('reads the bits of the file from left to right, highest first', () => {
    const lit = fileBits(Uint8Array.from([0b10100001, 0xff]));
    expect(row(lit, 0, 0, 16)).toBe('#.#....#########');
    expect(row(lit, 0, 16, 20)).toBe('....');
  });

  it('writes each account on a line, its code against the right edge', () => {
    const lit = unlocked(ACCOUNTS, 59932429);
    expect(row(lit, 0, 0, 8)).toBe('..####..'); // The top of the G of GITHUB.
    expect(row(lit, 6, COLUMNS - 8, COLUMNS)).toBe('...###..'.padStart(8, '.').slice(0, 8)); // The foot of a 9.
    expect(row(lit, 7, 0, COLUMNS)).not.toContain('#');
  });
});
