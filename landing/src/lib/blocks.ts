/**
 * The big letters that TOFA draws in a terminal: those of font8x8, which its TUI uses. Seven rows
 * of eight cells each, the lowest bit on the left.
 */
const LETTERS: Record<string, readonly number[]> = {
  0: [62, 99, 115, 123, 111, 103, 62], 1: [12, 14, 12, 12, 12, 12, 63], 2: [30, 51, 48, 28, 6, 51, 63],
  3: [30, 51, 48, 28, 48, 51, 30], 4: [56, 60, 54, 51, 127, 48, 120], 5: [63, 3, 31, 48, 48, 51, 30],
  6: [28, 6, 3, 31, 51, 51, 30], 7: [63, 51, 48, 24, 12, 12, 12], 8: [30, 51, 51, 30, 51, 51, 30],
  9: [30, 51, 51, 62, 48, 24, 14],
  A: [12, 30, 51, 51, 63, 51, 51], B: [63, 102, 102, 62, 102, 102, 63], C: [60, 102, 3, 3, 3, 102, 60],
  D: [31, 54, 102, 102, 102, 54, 31], E: [127, 70, 22, 30, 22, 70, 127], F: [127, 70, 22, 30, 22, 6, 15],
  G: [60, 102, 3, 3, 115, 102, 124], H: [51, 51, 51, 63, 51, 51, 51], I: [30, 12, 12, 12, 12, 12, 30],
  J: [120, 48, 48, 48, 51, 51, 30], K: [103, 102, 54, 30, 54, 102, 103], L: [15, 6, 6, 6, 70, 102, 127],
  M: [99, 119, 127, 127, 107, 99, 99], N: [99, 103, 111, 123, 115, 99, 99], O: [28, 54, 99, 99, 99, 54, 28],
  P: [63, 102, 102, 62, 6, 6, 15], Q: [30, 51, 51, 51, 59, 30, 56], R: [63, 102, 102, 62, 54, 102, 103],
  S: [30, 51, 7, 14, 56, 51, 30], T: [63, 45, 12, 12, 12, 12, 30], U: [51, 51, 51, 51, 51, 51, 63],
  V: [51, 51, 51, 51, 51, 30, 12], W: [99, 99, 99, 107, 127, 119, 99], X: [99, 99, 54, 28, 28, 54, 99],
  Y: [51, 51, 51, 30, 12, 12, 30], Z: [127, 99, 49, 24, 76, 102, 127],
};
export const WIDTH = 8;
export const ROWS = 7;
/** The cells of a terminal are taller than wide. */
export const TALL = 1.45;

/** Whether a text has its cell at column `x` and row `y` drawn. */
export function isLit(text: string, x: number, y: number): boolean {
  const row = LETTERS[text[Math.floor(x / WIDTH)]]?.[y] ?? 0;
  return ((row >> (x % WIDTH)) & 1) === 1;
}

/** Everything that is lit in a grid, as an SVG path with one rectangle for each run of cells. */
export function toPath(columns: number, rows: number, lit: (x: number, y: number) => boolean, tall = 1): string {
  let path = '';
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < columns; x++) {
      if (!lit(x, y)) continue;
      const start = x;
      while (x < columns && lit(x, y)) x++;
      path += `M${start} ${+(y * tall).toFixed(2)}h${x - start}v${tall}h${start - x}z`;
    }
  }
  return path;
}

/** A text in big letters, as an SVG path. */
export const blocks = (text: string, tall = TALL) =>
  toPath(text.length * WIDTH, ROWS, (x, y) => isLit(text, x, y), tall);

/** Three digits take this many cells: the widest, 0 and 4, are seven wide. */
export const HALF = 2 * WIDTH + 7;

/** The six digits of a code, one path each, in two halves that both start and end at the edges. */
export function digits(code: string): string[] {
  const last = LETTERS[code[5]];
  const width = WIDTH - Math.min(...last.map((row) => Math.clz32(row) - 24));
  return [...code].map((digit, i) => {
    const place = (i % 3) * WIDTH + (i < 3 ? 0 : HALF - 2 * WIDTH - width);
    return toPath(place + WIDTH, ROWS, (x, y) => x >= place && isLit(digit, x - place, y), TALL);
  });
}
