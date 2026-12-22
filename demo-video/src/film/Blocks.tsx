import React from "react";

/** The bitmap glyphs that the terminal interface draws its codes with (font8x8). */
const GLYPHS: Record<string, number[]> = {
  "0": [62, 99, 115, 123, 111, 103, 62],
  "1": [12, 14, 12, 12, 12, 12, 63],
  "2": [30, 51, 48, 28, 6, 51, 63],
  "3": [30, 51, 48, 28, 48, 51, 30],
  "4": [56, 60, 54, 51, 127, 48, 120],
  "5": [63, 3, 31, 48, 48, 51, 30],
  "6": [28, 6, 3, 31, 51, 51, 30],
  "7": [63, 51, 48, 24, 12, 12, 12],
  "8": [30, 51, 51, 30, 51, 51, 30],
  "9": [30, 51, 51, 62, 48, 24, 14],
};
export const ROWS = 7;
/** Blocks are taller than wide, so that six digits fill a wide screen. */
export const BLOCK_RATIO = 1.45;
const GAP = 3;
export const CODE_COLUMNS = 6 * 8 + GAP - 2;

function glyphPath(char: string): string {
  let path = "";
  GLYPHS[char].forEach((bits, y) => {
    for (let x = 0; x < 8; x++) {
      if (!((bits >> x) & 1)) continue;
      let end = x;
      while ((bits >> end) & 1) end++;
      path += `M${x} ${y * BLOCK_RATIO}h${end - x}v${BLOCK_RATIO}h${x - end}z`;
      x = end;
    }
  });
  return path;
}

/**
 * A code in blocks. `reveal` (0 to 1) draws it row by row, and `roll` (0 to 1)
 * replaces it by `next`: both advance by whole rows, as a terminal would.
 */
export const BlockCode: React.FC<{
  code: string;
  next?: string;
  roll?: number;
  reveal?: number;
  width: number;
}> = ({ code, next = code, roll = 0, reveal = 1, width }) => {
  const height = ROWS * BLOCK_RATIO;
  const id = React.useId();
  return (
    <svg
      width={width}
      height={(width * height) / CODE_COLUMNS}
      viewBox={`0 0 ${CODE_COLUMNS} ${height}`}
      shapeRendering="crispEdges"
      style={{ display: "block" }}
    >
      {[...code].map((char, i) => {
        const x = i * 8 + (i > 2 ? GAP : 0);
        const own = Math.min(1, Math.max(0, roll * 1.7 - i * 0.14));
        const steps = Math.round(own * (ROWS + 1)) * BLOCK_RATIO;
        const shown = Math.min(1, Math.max(0, reveal * 1.8 - i * 0.16));
        return (
          <g key={i} transform={`translate(${x} 0)`}>
            <clipPath id={`${id}-${i}`}>
              <rect x={0} y={0} width={8} height={Math.round(shown * ROWS) * BLOCK_RATIO} />
            </clipPath>
            <g clipPath={`url(#${id}-${i})`}>
              <path d={glyphPath(char)} transform={`translate(0 ${-steps})`} fill="currentColor" />
              <path
                d={glyphPath(next[i])}
                transform={`translate(0 ${(ROWS + 1) * BLOCK_RATIO - steps})`}
                fill="currentColor"
              />
            </g>
          </g>
        );
      })}
    </svg>
  );
};
