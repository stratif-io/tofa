import { useEffect, useRef, useState } from 'react';
import { EXAMPLE } from '@/lib/clock';
import { cn } from '@/lib/cn';
import { copy } from '@/lib/copy';
import { useMoment } from '@/lib/hooks';
import { answer, watched, type Answer } from '@/lib/shell';

const FIRST = 'tofa code github --watch';
const OTHERS = ['tofa code github --copy', 'tofa list --codes', 'tofa code git'];
const TONES = { code: 'font-bold text-(--now)', good: 'text-green', bad: 'text-red', muted: 'text-muted' };

const Prompt = () => <span className="whitespace-pre text-violet"><span className="text-muted">~</span> ❯ </span>;

/** A shell with `tofa` in it. */
export default function Shell() {
  const moment = useMoment();
  const [past, setPast] = useState([{ input: FIRST, ...answer(FIRST, EXAMPLE) }]);
  const screen = useRef<HTMLDivElement>(null);
  const prompt = useRef<HTMLInputElement>(null);
  // The last lines, and the right end of a table that is wider than the screen: that is where the codes are.
  useEffect(() => { screen.current!.scrollTo(screen.current!.scrollWidth, screen.current!.scrollHeight); }, [past]);

  /** Another command stops the one that was still watching. */
  const stopped = <T extends Answer>(entry: T): T => entry.watch
    ? { ...entry, watch: undefined, lines: [...entry.lines, { text: watched(entry.watch, moment) }, { text: '^C' }] }
    : entry;

  function run(input: string) {
    const entry = { input, ...answer(input, moment) };
    if (entry.copy) void copy(entry.copy);
    setPast(entry.clear ? [] : [...past.map(stopped), entry]);
  }

  return (
    <div data-ui className="interface overflow-hidden rounded-xl font-mono text-[clamp(0.9375rem,1.6vw,1.4375rem)]/[1.6]">
      <div
        ref={screen}
        className="max-h-[34rem] min-h-[11.5em] overflow-auto px-5 pt-4 wrap-anywhere whitespace-pre-wrap"
        onClick={() => getSelection()?.isCollapsed && prompt.current?.focus({ preventScroll: true })}
      >
        {past.map(({ input, lines, watch }, i) => (
          <div key={i}>
            <Prompt />{input}
            {lines.map(({ text, tone }, j) => <div key={j} className={cn(tone && TONES[tone], /^[┌│├└]/.test(text) && 'whitespace-pre max-sm:text-xs/[1.6]')}>{text}</div>)}
            {watch && <div className="text-(--now)">{watched(watch, moment)}</div>}
          </div>
        ))}
        <form
          className="flex pb-3"
          onSubmit={(event) => {
            event.preventDefault();
            run(prompt.current!.value);
            prompt.current!.value = '';
          }}
        >
          <Prompt />
          <input
            ref={prompt}
            aria-label="Type a tofa command"
            placeholder="type a command"
            autoCapitalize="none"
            autoComplete="off"
            spellCheck={false}
            className="min-w-0 flex-1 bg-transparent caret-violet outline-none placeholder:text-muted max-sm:text-base"
          />
        </form>
      </div>
      <div className="flex flex-wrap gap-2 bg-panel p-3 text-[0.9375rem]">
        {OTHERS.map((command) => (
          <button key={command} type="button" onClick={() => run(command)} data-umami-event="demo-shell" className="min-h-11 rounded-md bg-raised px-3 text-violet transition-colors hover:bg-violet hover:text-ink">
            {command}
          </button>
        ))}
      </div>
    </div>
  );
}
