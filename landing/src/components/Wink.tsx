import { cn } from '@/lib/cn';

/** Sir Wink, in the colour of the text around him. His features show what he lies on: `--behind`. */
export default function Wink({ className }: { className?: string }) {
  return (
    <svg viewBox="18 10 92 108" aria-hidden="true" className={cn('wink block shrink-0', className)}>
      <path fill="currentColor" d="M64 14C78 14 92 18 102 22C104 23 106 25 106 28V60C106 86 90 104 66 114C65 114 63 114 62 114C38 104 22 86 22 60V28C22 25 24 23 26 22C36 18 50 14 64 14Z" />
      <g fill="var(--behind)">
        <rect x="40" y="46" width="18" height="18" rx="3" />
        <rect className="open" x="70" y="46" width="18" height="18" rx="3" />
      </g>
      <g fill="currentColor">
        <rect x="46" y="52" width="6" height="6" rx="1" />
        <rect className="open" x="76" y="52" width="6" height="6" rx="1" />
      </g>
      <g fill="none" stroke="var(--behind)" strokeWidth="4.5" strokeLinecap="round">
        <path className="closed" d="M70 56Q79 50 88 56" />
        <path d="M48 82Q64 94 80 82" />
      </g>
    </svg>
  );
}
