// Which of the next codes read well on screen: six different digits, that all change at the end.
// usage: node scripts/film/moments.mjs
import { ACCOUNTS } from '../../../landing/src/lib/demo.ts';
import { spaced, totp } from '../../../landing/src/lib/totp.ts';

const HOURS = 3;
const { secret } = ACCOUNTS[0];
const now = Date.now() / 1000;
const first = Math.ceil(now / 30);

for (let step = first; step < first + HOURS * 120; step++) {
  const [code, next] = [totp(secret, step), totp(secret, step + 1)];
  const reads = new Set(code).size === 6 && !/^0|1/.test(code) && new Set(next).size >= 5;
  if (reads && [...code].every((digit, i) => digit !== next[i])) {
    console.log(`${step * 30}  ${spaced(code)}, then ${spaced(next)}  in ${Math.round((step * 30 - now) / 60)} min`);
  }
}
