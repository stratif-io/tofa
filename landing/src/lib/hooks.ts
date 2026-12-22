import { useEffect, useState } from 'react';
import { everySecond, EXAMPLE } from './clock';
import { copy } from './copy';

/** The current moment, each second. The first one is the example, as the server drew it. */
export function useMoment() {
  const [moment, setMoment] = useState(EXAMPLE);
  useEffect(() => everySecond(setMoment), []);
  return moment;
}

/** Copies a text, and gives it back for a moment to say that it is done. */
export function useCopy(): [copied: string | undefined, copy: (text: string) => void] {
  const [copied, setCopied] = useState<string>();
  useEffect(() => {
    if (copied === undefined) return;
    const timer = setTimeout(() => setCopied(undefined), 1800);
    return () => clearTimeout(timer);
  }, [copied]);
  return [copied, (text) => void copy(text).then((done) => done && setCopied(text))];
}
