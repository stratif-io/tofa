/**
 * When everything happens, in seconds of the film. The picture (`Film.tsx`) and
 * the sound (`scripts/film/sound.mjs`) both read it. 120 beats per minute, so a
 * second is two beats.
 *
 * The film is the way a person uses TOFA: a site shows a QR code, the computer
 * reads it, the vault keeps it, and the code is there when a site asks for it.
 */

/** A site shows a QR code for a phone. For a computer, then. */
export const PAGE = { computer: 2 };

/** `tofa scan` looks at the whole screen. `take` is the second of the film where the recording starts. */
export const SCAN = { start: 3.5, take: 3.625, sweep: 6.15, found: 7.5 };

/** It drops into the computer, then the other accounts do. The lid shuts and opens: they are still there. */
export const VAULT = { start: 9, drops: [10.5, 11, 11.5, 12, 12.5], shut: 13, open: 13.5, wink: 14 };

/** Another day, a site asks for a code. */
export const ASK = { start: 15 };

/** Three places to take it from. Each time, the picture goes to the code. */
export const SHELL = { start: 17, take: 15.6, close: 19.25 };
export const SCREEN = { start: 20.5 };
export const TRAY = { start: 22.5, open: 23, close: 23.75, type: [24.125, 24.25, 24.375, 24.5], click: 25.25, copied: 25.4 };

export const SIGNED = { start: 26.5, paste: 27, done: 27.5 };
export const END = { start: 29, wink: 30.5 };
export const LENGTH = 33.5;
