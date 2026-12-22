import React from "react";
import { AbsoluteFill, useCurrentFrame } from "remotion";
import { BIRTH, color, easeOut, FLIP, secondsLeft, tween, urgency } from "./timeline";

const REFILL = 7;

/** How much of the frame the time left covers, from 0 to 1. It refills in a snap. */
export function fieldWidth(frame: number): number {
  if (frame < BIRTH) return 0;
  const born = frame >= FLIP ? FLIP : BIRTH;
  return Math.min(secondsLeft(frame) / 30, tween(frame, [born, born + REFILL], [0, 1], easeOut));
}

/** The whole frame is the time bar of the interface: it empties with the code. */
export const Field: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill style={{ background: color.ink }}>
      <div
        style={{
          position: "absolute",
          inset: 0,
          width: `${fieldWidth(frame) * 100}%`,
          background: urgency(secondsLeft(frame)),
        }}
      />
    </AbsoluteFill>
  );
};

/** What lies on the field changes sides with it: ink on the colour, the colour on ink. */
export const OnField: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const frame = useCurrentFrame();
  const width = fieldWidth(frame) * 100;
  return (
    <>
      <AbsoluteFill
        style={{
          color: urgency(secondsLeft(frame)),
          clipPath: `inset(0 0 0 ${width}%)`,
          ["--behind" as string]: color.ink,
        }}
      >
        {children}
      </AbsoluteFill>
      <AbsoluteFill
        style={{
          color: color.ink,
          clipPath: `inset(0 ${100 - width}% 0 0)`,
          ["--behind" as string]: urgency(secondsLeft(frame)),
        }}
      >
        {children}
      </AbsoluteFill>
    </>
  );
};
