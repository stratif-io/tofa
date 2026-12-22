import { Easing, interpolate } from "remotion";

/**
 * The film is the life of one real code. `BIRTH` is the frame where the code
 * appears, and everything after it runs in real time: second 12 of the film's
 * terminals is second 12 of the code.
 */
export const FPS = 30;
/** 120 beats per minute, so that the seconds of the countdown fall on beats. */
export const BEAT = 15;
export const BIRTH = 8 * BEAT;
export const PERIOD = 30 * FPS;
export const FLIP = BIRTH + PERIOD;
export const TOTAL = BIRTH + 36 * FPS;
export const WIDTH = 1920;
export const HEIGHT = 1080;
export const MARGIN = 64;

/** The codes that the recorded terminals and the app show. */
export const CODE = "856429";
export const NEXT_CODE = "528936";

/** Frame of a second of the code's life. */
export const at = (seconds: number) => Math.round(BIRTH + seconds * FPS);
/** Second of the code's life at a frame. */
export const secondOf = (frame: number) => (frame - BIRTH) / FPS;

export const color = {
  ink: "#0a0a12",
  surface: "#14131f",
  border: "#2a2a3a",
  text: "#e8e6f0",
  muted: "#a09cb0",
  paper: "#f4f3f8",
  violet: "#b89eff",
  amber: "#fbbf24",
  red: "#f87171",
  green: "#4ade80",
} as const;

/** The rule of the interface, in whole seconds: amber under 10, red under 5. */
export const urgency = (secondsLeft: number) => {
  const shown = Math.ceil(secondsLeft);
  return shown < 5 ? color.red : shown < 10 ? color.amber : color.violet;
};

export const secondsLeft = (frame: number) => {
  if (frame < BIRTH) return 30;
  const past = (frame - BIRTH) % PERIOD;
  return (PERIOD - past) / FPS;
};

export const easeOut = Easing.bezier(0.16, 1, 0.3, 1);
export const easeInOut = Easing.bezier(0.7, 0, 0.2, 1);
export const easeIn = Easing.bezier(0.6, 0, 0.9, 0.4);

/** From `a` to `b` between two frames, and still outside. */
export const tween = (
  frame: number,
  [start, end]: [number, number],
  [a, b]: [number, number],
  easing: (t: number) => number = easeOut,
) =>
  interpolate(frame, [start, end], [a, b], {
    easing,
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
