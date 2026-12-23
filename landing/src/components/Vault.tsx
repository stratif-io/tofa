import { useEffect, useMemo, useRef, useState } from 'react';
import { TALL } from '@/lib/blocks';
import { useMoment } from '@/lib/hooks';
import { openAside, type Opening } from '@/lib/open';
import { COLUMNS, fileBits, LINES, unlocked, type Lit } from '@/lib/vault';

const PASSPHRASE = 'winkwink';
const TURNING = 1100; // Milliseconds.

/** Every bit of the demo vault. Its passphrase really opens it, and the same cells become its accounts. */
export default function Vault({ file }: { file: string }) {
  const { step } = useMoment();
  const [opening, setOpening] = useState<Opening | 'working'>();
  const canvas = useRef<HTMLCanvasElement>(null);
  const shown = useRef<Lit>(undefined);
  const bytes = useMemo(() => Uint8Array.from(atob(file), (letter) => letter.charCodeAt(0)), [file]);
  const accounts = opening !== 'working' && !opening?.failed ? opening?.accounts : undefined;

  useEffect(() => {
    const next = accounts ? unlocked(accounts, step) : fileBits(bytes);
    const before = shown.current;
    shown.current = next;
    if (!before || matchMedia('(prefers-reduced-motion: reduce)').matches) return draw(canvas.current!, next);

    // The cells turn one after the other, from the left, a little out of step.
    const start = performance.now();
    let frame = requestAnimationFrame(function turn(now) {
      const front = ((now - start) / TURNING) * (COLUMNS + 40) - 40;
      draw(canvas.current!, (x, y) => ((x * 7 + y * 13) % 40 + x - 40 < front ? next(x, y) : before(x, y)));
      if (now - start < TURNING) frame = requestAnimationFrame(turn);
      else draw(canvas.current!, next);
    });
    return () => cancelAnimationFrame(frame);
  }, [bytes, accounts, step]);

  async function unlock(passphrase: string) {
    setOpening('working');
    setOpening(await openAside(bytes, passphrase));
  }

  return (
    <>
      <div className="mt-8 mb-12 flex flex-wrap items-end justify-between gap-x-16 gap-y-8">
        <p className="max-w-[31em] text-lead font-medium">
          Eight accounts in 1,467 bytes, drawn here bit by bit. It is all that anyone can read without the passphrase, us included. The passphrase of this one is <strong className="font-black text-violet">{PASSPHRASE}</strong>.
        </p>
        {accounts ? (
          <button type="button" onClick={() => setOpening(undefined)} className="button text-violet"><span>Lock it again</span></button>
        ) : (
          <form
            className="flex w-full max-w-[34rem] [html:not(.live)_&]:hidden"
            onSubmit={(event) => {
              event.preventDefault();
              if (opening !== 'working') void unlock(String(new FormData(event.currentTarget).get('passphrase')));
            }}
          >
            <input
              name="passphrase"
              required
              aria-label="Passphrase"
              aria-describedby="vault-answer"
              placeholder="Passphrase"
              autoCapitalize="none"
              autoComplete="off"
              spellCheck={false}
              className="h-[3.75rem] min-w-0 flex-1 bg-raised px-5 text-lead font-bold text-paper outline-none placeholder:text-muted focus-visible:outline-3 focus-visible:-outline-offset-3 focus-visible:outline-violet"
            />
            <button className="button text-violet" data-umami-event="demo-vault-unlock"><span>Unlock</span></button>
          </form>
        )}
      </div>
      {/* Without its script, the page has nothing to draw here and no way to open it. */}
      <canvas
        ref={canvas}
        width={COLUMNS}
        height={LINES}
        role="img"
        aria-label={accounts ? 'The vault, open: eight accounts and their codes' : 'Every bit of an encrypted vault, which looks like noise'}
        className="block w-full [image-rendering:pixelated] [html:not(.live)_&]:hidden"
        style={{ aspectRatio: `${COLUMNS} / ${LINES * TALL}` }}
      />
      <p id="vault-answer" role="status" className="mt-5">
        <Answer opening={opening} />
      </p>
    </>
  );
}

function Answer({ opening }: { opening?: Opening | 'working' }) {
  if (opening === 'working') return 'Making the key: 64 MiB of memory, three passes…';
  if (opening && !opening.failed && !opening.accounts) {
    return <><strong className="text-red">Wrong passphrase.</strong> Your browser took {opening.took} ms to find out: guessing is meant to be slow.</>;
  }
  return (
    <>
      {!opening ? 'Not convinced by a drawing?' : opening.failed ? 'This browser could not make the key.' : `Your browser has just opened it, in ${opening.took} ms, and nothing was sent.`}{' '}
      <a className="link font-bold text-violet" href="/demo-vault.enc" download data-umami-event="demo-vault-download">Take the file</a> and open it on your machine: <code className="font-bold whitespace-nowrap">tofa --vault demo-vault.enc</code>
    </>
  );
}

function draw(canvas: HTMLCanvasElement, lit: Lit) {
  const context = canvas.getContext('2d')!;
  context.clearRect(0, 0, COLUMNS, LINES);
  context.fillStyle = '#b89eff';
  for (let y = 0; y < LINES; y++) for (let x = 0; x < COLUMNS; x++) if (lit(x, y)) context.fillRect(x, y, 1, 1);
}
