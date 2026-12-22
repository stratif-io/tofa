import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { everySecond, momentAt, urgency, type Moment } from '../src/lib/clock';

describe('momentAt', () => {
  it.each([
    [0, { step: 0, left: 30 }],
    [999, { step: 0, left: 30 }],
    [1000, { step: 0, left: 29 }],
    [29_999, { step: 0, left: 1 }],
    [30_000, { step: 1, left: 30 }],
  ])('counts the seconds left at %i ms', (ms, moment) => {
    expect(momentAt(ms)).toEqual(moment);
  });
});

describe('urgency', () => {
  it('changes under ten seconds, then under five', () => {
    expect([30, 10, 9, 5, 4, 1].map(urgency)).toEqual(['calm', 'calm', 'soon', 'soon', 'now', 'now']);
  });
});

describe('everySecond', () => {
  beforeEach(() => vi.useFakeTimers({ now: 28_400 }));
  afterEach(() => vi.useRealTimers());

  it('tells the moment at once, then as each second starts, until it is stopped', () => {
    const told: Moment[] = [];
    const stop = everySecond((moment) => told.push(moment));
    expect(told).toEqual([{ step: 0, left: 2 }]);
    vi.advanceTimersByTime(600);
    expect(told.at(-1)).toEqual({ step: 0, left: 1 });
    vi.advanceTimersByTime(1000);
    expect(told.at(-1)).toEqual({ step: 1, left: 30 });
    stop();
    vi.advanceTimersByTime(5000);
    expect(told).toHaveLength(3);
  });
});
