import { Easing, interpolate } from "remotion";

export const FPS = 30;
export const WIDTH = 1920;
export const HEIGHT = 1080;
export const MARGIN = 64;

/** The code that the recorded terminals and the app show. */
export const CODE = "856429";

/** Frame of a second of the film. */
export const at = (second: number) => Math.round(second * FPS);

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
  green: "#166534",
} as const;

/** The rule of the interface, in whole seconds: amber under 10, red under 5. */
export const urgency = (secondsLeft: number) => {
  const shown = Math.ceil(secondsLeft);
  return shown < 5 ? color.red : shown < 10 ? color.amber : color.violet;
};

export const linear = (t: number) => t;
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
