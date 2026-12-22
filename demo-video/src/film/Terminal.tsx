import React from "react";
import { font } from "./fonts";
import { color } from "./timeline";

type Style = { fg: string | null; bg: string | null; b: number; d: number; i: number; u: number };
type Run = [text: string, style: number];
type Frame = [time: number, screen: number[], cursorX: number, cursorY: number, hidden: number];

/** What a terminal showed, at each moment it changed. See scripts/film/grid.mjs. */
export type Take = {
  cols: number;
  rows: number;
  t0: number;
  styles: Style[];
  lines: Run[][];
  frames: Frame[];
};

export const WIDTH_OF_EM = 0.6; // The advance of JetBrains Mono.

/** The state of a take at a second of the code's life. */
export function frameAt(take: Take, second: number): Frame {
  let [low, high] = [0, take.frames.length - 1];
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (take.frames[middle][0] <= second) low = middle;
    else high = middle - 1;
  }
  return take.frames[low];
}

/**
 * Block and line characters are drawn, so that they touch as they do in a
 * terminal. The path starts at `ox`, `oy`.
 */
function drawn(char: string, w: number, h: number, ox: number, oy: number): string | null {
  const code = char.charCodeAt(0);
  const line = Math.max(1.5, h / 26);
  const [x, y] = [w / 2 - line / 2, h / 2 - line / 2];
  const box = (left: number, top: number, width: number, height: number) =>
    `M${ox + left} ${oy + top}h${width}v${height}h${-width}z`;
  if (char === "█") return box(0, 0, w, h);
  if (char === "▀") return box(0, 0, w, h / 2);
  if (code >= 0x2581 && code <= 0x2587) {
    const part = ((code - 0x2580) * h) / 8;
    return box(0, h - part, w, part);
  }
  if (code >= 0x2589 && code <= 0x258f) return box(0, 0, (w * (0x2590 - code)) / 8, h);
  const [left, right, up, down] = [
    box(0, y, w / 2 + line / 2, line),
    box(x, y, w / 2 + line / 2, line),
    box(x, 0, line, h / 2 + line / 2),
    box(x, y, line, h / 2 + line / 2),
  ];
  const round = Math.min(w, h) / 2;
  const curve = (dx: number, dy: number) => {
    // A quarter of a ring from the middle of one side to the middle of another.
    const [cx, cy] = [ox + w / 2, oy + h / 2];
    const [ex, ey] = [cx + dx * (w / 2), cy + dy * (h / 2)];
    const outer = `M${ex} ${cy - line / 2}L${cx + dx * round} ${cy - line / 2}Q${cx - (dx * line) / 2} ${cy - line / 2} ${cx - (dx * line) / 2} ${cy + dy * round}L${cx - (dx * line) / 2} ${ey}`;
    const inner = `L${cx + (dx * line) / 2} ${ey}L${cx + (dx * line) / 2} ${cy + dy * round}Q${cx + (dx * line) / 2} ${cy + line / 2} ${cx + dx * round} ${cy + line / 2}L${ex} ${cy + line / 2}z`;
    return outer + inner;
  };
  const shapes: Record<string, string> = {
    "─": box(0, y, w, line),
    "│": box(x, 0, line, h),
    "┌": right + down,
    "┐": left + down,
    "└": right + up,
    "┘": left + up,
    "├": right + up + down,
    "┤": left + up + down,
    "┬": left + right + down,
    "┴": left + right + up,
    "┼": left + right + up + down,
    "╭": curve(1, 1),
    "╮": curve(-1, 1),
    "╰": curve(1, -1),
    "╯": curve(-1, -1),
  };
  return shapes[char] ?? null;
}

const isPlain = (char: string) => char >= " " && char <= "~";

type Piece = { text: string; col: number };

/** Plain text stays whole; every other character is placed in a cell of its own. */
function pieces(text: string, from: number): Piece[] {
  const out: Piece[] = [];
  [...text].forEach((char, i) => {
    const last = out[out.length - 1];
    if (isPlain(char) && last && isPlain(last.text[0]) && last.col + last.text.length === from + i) {
      last.text += char;
    } else {
      out.push({ text: char, col: from + i });
    }
  });
  return out;
}

export const Terminal: React.FC<{
  take: Take;
  second: number;
  fontSize: number;
  lineHeight?: number;
  /** How much of the terminal to show, from its top left. */
  rows?: number;
  cols?: number;
  cursor?: boolean;
}> = ({ take, second, fontSize, lineHeight = 1.22, rows = take.rows, cols = take.cols, cursor = false }) => {
  const [, screen, cursorX, cursorY, hidden] = frameAt(take, second);
  const w = fontSize * WIDTH_OF_EM;
  const h = Math.round(fontSize * lineHeight);
  const shapes: Record<string, string> = {};
  const [behind, words]: [React.ReactNode[], React.ReactNode[]] = [[], []];

  screen.slice(0, rows).forEach((line, y) => {
    let col = 0;
    for (const [text, styleId] of take.lines[line]) {
      const style = take.styles[styleId];
      const paint = style.fg ?? color.text;
      const [from, length] = [col, [...text].length];
      col += length;
      if (style.bg && style.bg !== color.ink) {
        behind.push(
          <div key={`${y}-${from}`} style={{ position: "absolute", left: from * w, top: y * h, width: length * w + 0.5, height: h, background: style.bg }} />,
        );
      }
      for (const piece of pieces(text, from)) {
        if (!piece.text.trim()) continue;
        const shade = piece.text === "░";
        const shape = drawn(shade ? "█" : piece.text, w, h, piece.col * w, y * h);
        if (shape) {
          const key = `${paint}${shade ? "38" : ""}`;
          shapes[key] = (shapes[key] ?? "") + shape;
          continue;
        }
        const alone = !isPlain(piece.text[0]);
        words.push(
          <span
            key={`${y}-${piece.col}`}
            style={{
              position: "absolute",
              left: piece.col * w,
              top: y * h,
              color: paint,
              fontWeight: style.b ? 700 : 400,
              ...(alone && { width: w, textAlign: "center" }),
            }}
          >
            {piece.text}
          </span>,
        );
      }
    }
  });

  return (
    <div
      style={{
        position: "relative",
        width: cols * w,
        height: rows * h,
        fontFamily: font.mono,
        fontSize,
        lineHeight: `${h}px`,
        fontVariantLigatures: "none",
        whiteSpace: "pre",
        overflow: "hidden",
      }}
    >
      {behind}
      <svg width={cols * w} height={rows * h} style={{ position: "absolute", inset: 0 }}>
        {Object.entries(shapes).map(([paint, path]) => (
          <path key={paint} d={path} fill={paint} />
        ))}
      </svg>
      {words}
      {cursor && !hidden && second % 1 < 0.6 && (
        <div style={{ position: "absolute", left: cursorX * w, top: cursorY * h + h * 0.08, width: w, height: h * 0.84, background: color.violet }} />
      )}
    </div>
  );
};

/** A terminal window. Its size is that of what it holds. */
export const TerminalWindow: React.FC<{
  title: string;
  bar?: number;
  padding?: string;
  style?: React.CSSProperties;
  children: React.ReactNode;
}> = ({ title, bar = 52, padding = "28px 32px", style, children }) => (
  <div
    style={{
      background: color.ink,
      borderRadius: bar * 0.38,
      overflow: "hidden",
      outline: `2px solid ${color.border}`,
      ...style,
    }}
  >
    <div style={{ height: bar, background: color.surface, display: "flex", alignItems: "center", padding: `0 ${bar * 0.42}px`, gap: bar * 0.17 }}>
      {[0, 1, 2].map((dot) => (
        <span key={dot} style={{ width: bar * 0.26, height: bar * 0.26, borderRadius: "50%", background: "#3d3d52" }} />
      ))}
      <span style={{ marginLeft: bar * 0.3, color: color.muted, font: `500 ${bar * 0.42}px ${font.sans}` }}>{title}</span>
    </div>
    <div style={{ padding, height: `calc(100% - ${bar}px)`, boxSizing: "border-box", overflow: "hidden" }}>{children}</div>
  </div>
);
