import { useRef, useState, type KeyboardEvent } from 'react';
import { digits, HALF, ROWS, TALL } from '@/lib/blocks';
import { PERIOD } from '@/lib/clock';
import { cn } from '@/lib/cn';
import { ACCOUNTS, type Account } from '@/lib/demo';
import { useCopy, useMoment } from '@/lib/hooks';
import { spaced, totp } from '@/lib/totp';

/** The full-screen terminal, with its keys. */
export default function Tui() {
  const { step, left } = useMoment();
  const [selected, setSelected] = useState(0);
  const [query, setQuery] = useState<string>(); // Undefined: no search.
  const [open, setOpen] = useState(false);
  const [hidden, setHidden] = useState(false);
  const [copied, copy] = useCopy();
  const list = useRef<HTMLDivElement>(null);

  const found = ACCOUNTS.filter(({ issuer, name }) => `${issuer} ${name}`.toLowerCase().includes((query ?? '').trim().toLowerCase()));
  const at = Math.min(selected, found.length - 1);
  const account: Account | undefined = found[at];
  const code = ({ secret }: Account) => totp(secret, step);
  const shown = (one: Account) => (hidden ? '••• •••' : spaced(code(one)));

  const act = {
    view: () => setOpen(!open),
    find: () => setQuery(''),
    hide: () => setHidden(!hidden),
    copy: () => account && copy(code(account)),
  };
  const keys: Record<string, () => void> = {
    ArrowDown: () => setSelected(Math.min(at + 1, found.length - 1)),
    ArrowUp: () => setSelected(Math.max(at - 1, 0)),
    ' ': act.view, i: act.view, '/': act.find, h: act.hide, y: act.copy, Enter: act.copy,
  };
  keys.j = keys.ArrowDown;
  keys.k = keys.ArrowUp;

  function press(event: KeyboardEvent, only?: string[]) {
    const action = event.key === 'Escape' && (open || query !== undefined)
      ? () => { setOpen(false); setQuery(undefined); list.current?.focus({ preventScroll: true }); }
      : keys[event.key];
    if (!action || event.metaKey || event.ctrlKey || event.altKey || (only && !only.includes(event.key))) return;
    event.preventDefault();
    action();
  }

  return (
    <div data-ui className="interface relative flex h-full min-h-[33rem] flex-col overflow-hidden rounded-xl font-mono text-[0.9375rem]/[1.6]">
      <div className="flex h-13 shrink-0 items-center gap-4 bg-panel px-5">
        <span className="font-bold text-violet">TOFA [{found.length}]</span>
        {query !== undefined && (
          <label className="flex min-w-0 flex-1 text-violet">
            /<input
              autoFocus
              aria-label="Find an account"
              value={query}
              autoCapitalize="none"
              autoComplete="off"
              spellCheck={false}
              onChange={(event) => { setQuery(event.target.value); setSelected(0); }}
              onKeyDown={(event) => press(event, ['ArrowDown', 'ArrowUp', 'Enter', 'Escape'])}
              className="min-w-0 flex-1 bg-transparent pl-1 text-text outline-none max-sm:text-base"
            />
          </label>
        )}
        <span className="ml-auto text-(--now)">{left}s</span>
      </div>

      <div
        ref={list}
        role="listbox"
        tabIndex={0}
        aria-label="Accounts"
        aria-activedescendant={account && !open ? `tui-${account.issuer}` : undefined}
        onKeyDown={(event) => press(event)}
        className="grid flex-1 cursor-pointer grid-cols-1 grid-rows-8 -outline-offset-2 focus-visible:outline-2 focus-visible:outline-violet"
      >
        {open && account ? (
          <div className="row-span-full flex flex-col justify-center gap-6 px-[8%] text-(--now)" onClick={act.copy}>
            <span className="text-text">{account.issuer} · {account.name}</span>
            <span className="flex gap-[7%]">
              {[0, 3].map((from) => (
                <svg key={from} viewBox={`0 0 ${HALF} ${ROWS * TALL}`} shapeRendering="crispEdges" fill="currentColor" aria-hidden="true" className="min-w-0 flex-1">
                  {digits(code(account)).slice(from, from + 3).map((path, i) => <path key={i} d={path} />)}
                </svg>
              ))}
            </span>
            <Bar left={left} className="h-6 w-full bg-(--now)" />
          </div>
        ) : found.map((one, i) => (
          <div
            key={one.issuer}
            id={`tui-${one.issuer}`}
            role="option"
            aria-selected={i === at}
            onClick={() => { setSelected(i); copy(code(one)); }}
            className={cn('flex items-center gap-4 border-b border-line px-5 whitespace-pre text-muted hover:bg-panel', i === at && 'text-(--now)')}
          >
            <span className="min-w-0 flex-1 truncate">{i === at ? '› ' : '  '}<span className={i === at ? 'font-bold text-text' : undefined}>{one.issuer} · {one.name}</span></span>
            <span className={i === at ? 'font-bold' : undefined}>{shown(one)}</span>
            <span className="w-[24%] bg-panel max-sm:hidden"><Bar left={left} className={cn('h-4', i === at ? 'bg-(--now)' : 'bg-raised')} /></span>
          </div>
        ))}
        {found.length === 0 && <p className="px-5 py-3 text-muted">No account matches.</p>}
      </div>

      <div className="flex flex-wrap gap-x-1 border-t border-line px-3">
        {([['spc', 'view'], ['/', 'find'], ['h', 'hide'], ['y', 'copy']] as const).map(([key, name]) => (
          <button key={name} type="button" onClick={act[name]} data-umami-event={`demo-tui-${name}`} className="min-h-11 px-2 hover:underline">
            <span className="text-violet">{key}</span> {name}
          </button>
        ))}
      </div>
      <Toast shown={copied !== undefined}>✓ Copied to clipboard</Toast>
    </div>
  );
}

/** What is left of the thirty seconds, second by second as in a terminal. */
function Bar({ left, className }: { left: number; className: string }) {
  return <span className={cn('block origin-left', className)} style={{ transform: `scaleX(${left / PERIOD})` }} />;
}

export function Toast({ shown, children }: { shown: boolean; children: string }) {
  return (
    <span
      role="status"
      className={cn('pointer-events-none absolute bottom-14 left-1/2 -translate-x-1/2 rounded-lg bg-violet px-4 py-2 font-mono text-[0.9375rem] whitespace-nowrap text-ink transition-opacity duration-200', !shown && 'opacity-0')}
    >
      {shown && children}
    </span>
  );
}
