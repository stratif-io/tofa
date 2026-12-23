export const PERIOD = 30; // The seconds that a code lives.

/** Which code it is, and the whole seconds it has left, counted as TOFA counts them. */
export interface Moment { step: number; left: number }

export function momentAt(ms: number): Moment {
  const seconds = Math.floor(ms / 1000);
  return { step: Math.floor(seconds / PERIOD), left: PERIOD - (seconds % PERIOD) };
}

/** The colours of TOFA's countdown: there is time, less than ten seconds, less than five. */
export type Urgency = 'calm' | 'soon' | 'now';
export const urgency = (left: number): Urgency => (left < 5 ? 'now' : left < 10 ? 'soon' : 'calm');

/** Tells the moment at once, then as each second starts. Returns what stops it. */
export function everySecond(tell: (moment: Moment) => void): () => void {
  let timer: ReturnType<typeof setTimeout>;
  const tick = () => {
    const now = Date.now();
    tell(momentAt(now));
    timer = setTimeout(tick, 1000 - (now % 1000));
  };
  tick();
  return () => clearTimeout(timer);
}

/** What the page shows until its script runs: a moment of the film. */
export const EXAMPLE: Moment = { step: 59932429, left: 18 };
