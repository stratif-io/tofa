import { describe, expect, it } from 'vitest';
import { ACCOUNTS } from '../src/lib/demo';
import { totp } from '../src/lib/totp';

describe('totp', () => {
  // The SHA-1 examples of RFC 6238, appendix B, whose secret is "12345678901234567890".
  it.each([
    [59, '287082'],
    [1111111109, '081804'],
    [1111111111, '050471'],
    [1234567890, '005924'],
    [2000000000, '279037'],
    [20000000000, '353130'],
  ])('gives the code that the standard gives at second %i', (second, code) => {
    expect(totp('GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ', Math.floor(second / 30))).toBe(code);
  });

  it('gives the codes that TOFA showed in the film', () => {
    const [github] = ACCOUNTS;
    expect([totp(github.secret, 59932429), totp(github.secret, 59932430)]).toEqual(['856429', '528936']);
  });
});
