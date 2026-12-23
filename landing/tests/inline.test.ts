import { expect, it } from 'vitest';
import { inline } from '../src/lib/inline';

it('writes the code and the links of a sentence, and leaves the rest as it is', () => {
  expect(inline('Run `tofa scan`, or read [the guide](/guides/totp-cli): 1 < 2 & so on.')).toBe(
    'Run <code>tofa scan</code>, or read <a href="/guides/totp-cli">the guide</a>: 1 &lt; 2 &amp; so on.',
  );
});
