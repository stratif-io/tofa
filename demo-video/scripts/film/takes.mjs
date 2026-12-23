// Replays the filmed terminals, out/takes/, and keeps what they showed: a grid of styled cells at
// each moment it changed. The film draws these grids, src/film/takes/, at its own size.
// usage: node scripts/film/takes.mjs
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import xterm from '@xterm/headless';

const hex = (number) => `#${number.toString(16).padStart(6, '0')}`;

/** Gives each new value a number, and always the same one afterwards. */
function table() {
  const [values, ids] = [[], new Map()];
  const id = (value) => {
    const key = JSON.stringify(value);
    if (!ids.has(key)) ids.set(key, values.push(value) - 1);
    return ids.get(key);
  };
  return { values, id };
}

function styleOf(cell) {
  let fg = cell.isFgRGB() ? hex(cell.getFgColor()) : cell.isFgPalette() ? `p${cell.getFgColor()}` : null;
  let bg = cell.isBgRGB() ? hex(cell.getBgColor()) : cell.isBgPalette() ? `p${cell.getBgColor()}` : null;
  if (cell.isInverse()) [fg, bg] = [bg ?? '#0a0a12', fg ?? '#e8e6f0'];
  return { fg, bg, b: +!!cell.isBold(), d: +!!cell.isDim(), i: +!!cell.isItalic(), u: +!!cell.isUnderline() };
}

export async function replay({ cols, rows, t0, chunks }) {
  const terminal = new xterm.Terminal({ cols, rows, allowProposedApi: true, scrollback: 0 });
  const [styles, lines, frames] = [table(), table(), []];

  const keep = (time) => {
    const buffer = terminal.buffer.active;
    const screen = Array.from({ length: rows }, (_, y) => {
      const line = buffer.getLine(buffer.viewportY + y);
      const runs = [];
      for (let x = 0; x < cols; x++) {
        const cell = line.getCell(x);
        if (cell.getWidth() === 0) continue; // The second half of a wide character.
        const [text, style, last] = [cell.getChars() || ' ', styles.id(styleOf(cell)), runs.at(-1)];
        if (last?.[1] === style) last[0] += text;
        else runs.push([text, style]);
      }
      return lines.id(runs);
    });
    const shown = [screen, buffer.cursorX, buffer.cursorY, terminal._core.coreService.isCursorHidden ? 1 : 0];
    if (JSON.stringify(frames.at(-1)?.slice(1)) !== JSON.stringify(shown)) frames.push([time, ...shown]);
  };

  // What arrives within four milliseconds was written at once: only its end is a state.
  for (const [i, [time, data]] of chunks.entries()) {
    await new Promise((written) => terminal.write(Buffer.from(data, 'base64'), written));
    if (!(chunks[i + 1]?.[0] - time <= 0.004)) keep(time);
  }
  return { cols, rows, t0, styles: styles.values, lines: lines.values, frames };
}

const FILMED = new URL('../../out/takes/', import.meta.url);
for (const file of readdirSync(FILMED)) {
  const take = await replay(JSON.parse(readFileSync(new URL(file, FILMED), 'utf8')));
  writeFileSync(new URL(`../../src/film/takes/${file}`, import.meta.url), JSON.stringify(take));
  console.log(`✓ ${file}: ${take.frames.length} states`);
}
