import { useCopy } from '@/lib/hooks';

interface Props { value: string; umamiEvent?: string }

/** As wide as its longer word, so nothing moves around it when it changes. */
export default function CopyButton({ value, umamiEvent }: Props) {
  const [copied, copy] = useCopy();
  return (
    <button
      type="button"
      onClick={() => copy(value)}
      aria-label={`Copy: ${value}`}
      data-umami-event={umamiEvent}
      className="min-h-12 min-w-28 shrink-0 bg-violet px-5 font-sans text-lead font-bold text-ink transition-transform hover:-translate-y-0.5 active:translate-y-0"
    >
      {copied ? 'Copied' : 'Copy'}
    </button>
  );
}
