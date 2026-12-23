import { describe, expect, it } from 'vitest';
import { blocks, digits, HALF, isLit } from '../src/lib/blocks';

describe('blocks', () => {
  it('draws each run of a row as one rectangle', () => {
    expect(blocks('1', 1)).toBe(
      'M2 0h2v1h-2zM1 1h3v1h-3zM2 2h2v1h-2zM2 3h2v1h-2zM2 4h2v1h-2zM2 5h2v1h-2zM0 6h6v1h-6z',
    );
  });

  it('leaves a space empty and moves on by one letter', () => {
    expect(blocks(' 1', 1).startsWith('M10 0h2')).toBe(true);
  });
});

describe('isLit', () => {
  it('says which cells of a text are drawn', () => {
    const row = (y: number) => Array.from({ length: 8 }, (_, x) => (isLit('T', x, y) ? '#' : '.')).join('');
    expect([0, 1, 2, 3, 4, 5, 6, 7].map(row)).toEqual([
      '######..', '#.##.#..', '..##....', '..##....', '..##....', '..##....', '.####...', '........',
    ]);
  });
});

describe('digits', () => {
  const edges = (paths: string[]) => {
    const runs = paths.flatMap((path) => [...path.matchAll(/M(\d+) \S+?h(\d+)/g)].map(([, x, length]) => [+x, +x + +length]));
    return [Math.min(...runs.map(([start]) => start)), Math.max(...runs.map(([, end]) => end))];
  };

  it.each(['856429', '111110', '000004', '777777'])('ends the second half of %s at its right edge', (code) => {
    const paths = digits(code);
    expect(paths).toHaveLength(6);
    expect(edges(paths.slice(3))[1]).toBe(HALF);
    expect(edges(paths.slice(0, 3))[1]).toBeLessThanOrEqual(HALF);
  });
});
