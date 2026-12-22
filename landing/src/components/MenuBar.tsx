import { useState } from 'react';
import { PERIOD } from '@/lib/clock';
import { ACCOUNTS } from '@/lib/demo';
import { useCopy, useMoment } from '@/lib/hooks';
import { ISSUERS } from '@/lib/issuers';
import { totp } from '@/lib/totp';
import { Toast } from './Tui';
import Wink from './Wink';

/** The menu bar of a Mac, and what opens when Sir Wink is clicked. */
export default function MenuBar() {
  const { step, left } = useMoment();
  const [open, setOpen] = useState(true);
  const [query, setQuery] = useState('');
  const [copied, copy] = useCopy();
  const found = ACCOUNTS.filter(({ issuer, name }) => `${issuer} ${name}`.toLowerCase().includes(query.trim().toLowerCase()));

  return (
    <div data-ui className="relative flex h-full min-h-[33rem] flex-col overflow-hidden rounded-xl bg-[#cfc3f2] font-app text-[0.9375rem] font-semibold text-ink">
      <div className="flex h-11 items-center justify-end gap-4 bg-[#e9e3fa] px-3">
        <button
          type="button"
          aria-expanded={open}
          aria-label="Sir Wink, the menu bar icon of TOFA"
          onClick={() => setOpen(!open)}
          data-umami-event="demo-app-open"
          className="grid h-9 w-11 place-items-center rounded-md transition-colors [--behind:#e9e3fa] hover:bg-ink/10 aria-expanded:bg-ink aria-expanded:text-violet aria-expanded:[--behind:var(--color-ink)]"
        >
          <Wink className="h-6" />
        </button>
        <span suppressHydrationWarning /* The server has another time zone. */ className="tabular-nums">{new Date((step * PERIOD + PERIOD - left) * 1000).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })}</span>
      </div>

      {open && (
        <div className="interface relative m-3 mt-2 flex flex-1 flex-col overflow-hidden rounded-lg text-white">
          <div className="flex items-center gap-3 px-5 py-3.5 text-violet [--behind:var(--color-ink)]">
            <Wink className="is-awake h-8" />
            <span className="font-app-title text-lg font-bold text-white">TOFA</span>
          </div>
          <input
            type="search"
            aria-label="Search accounts"
            placeholder="Search accounts…"
            value={query}
            autoCapitalize="none"
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => setQuery(event.target.value)}
            className="mx-4 h-11 rounded-lg border border-line bg-panel px-4 font-mono font-normal outline-none placeholder:text-muted focus:border-violet max-sm:text-base"
          />
          <div className="mx-4 mt-3 h-[3px] bg-line">
            <div key={step} className="h-full origin-left bg-(--now) transition-transform duration-1000 ease-linear" style={{ transform: `scaleX(${left / PERIOD})` }} />
          </div>
          <ul className="mt-1 grid flex-1 grid-cols-1 grid-rows-8">
            {found.map(({ issuer, name, secret }) => {
              const { color, path } = ISSUERS[issuer];
              const code = totp(secret, step);
              return (
                <li key={issuer} className="grid grid-cols-1 border-b border-line last:border-0">
                  <button type="button" onClick={() => copy(code)} data-umami-event="demo-app-copy" className="group flex items-center gap-4 px-5 py-2.5 text-left transition-colors hover:bg-violet/10">
                    <svg viewBox="0 0 24 24" aria-hidden="true" fill={color} className="size-10 shrink-0 rounded-lg bg-violet/10 p-2"><path d={path} /></svg>
                    <span className="min-w-0 flex-1 leading-snug">
                      <span className="block truncate text-base">{issuer}</span>
                      <span className="block truncate font-mono text-[0.8125rem] font-normal text-[#c8c5d8]">{name}</span>
                    </span>
                    <span className="font-mono text-[1.0625rem] font-bold tracking-[0.08em] text-(--now) group-hover:underline">{code}</span>
                  </button>
                </li>
              );
            })}
            {found.length === 0 && <li className="px-5 py-4 font-normal text-[#c8c5d8]">No accounts match your search.</li>}
          </ul>
          <Toast shown={copied !== undefined}>Copied!</Toast>
        </div>
      )}
    </div>
  );
}
