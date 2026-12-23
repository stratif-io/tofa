import React from "react";
import { useCurrentFrame } from "remotion";
import { font } from "./fonts";
import { easeIn, easeOut, tween } from "./timeline";

export const LEADING = 0.98;

/** The voice of the film. */
export const heavy = (size: number): React.CSSProperties => ({
  font: `900 ${size}px/${LEADING} ${font.sans}`,
  letterSpacing: "-0.045em",
  wordSpacing: "0.08em",
  whiteSpace: "nowrap",
});

/** A sentence whose words come up one after the other, and leave together. */
export const Caption: React.FC<{ lines: string[]; from: number; to?: number; size: number }> = ({ lines, from, to = Infinity, size }) => {
  const frame = useCurrentFrame();
  if (frame < from || frame >= to + 6) return null;
  const leaving = Number.isFinite(to) ? tween(frame, [to, to + 6], [0, 1], easeIn) : 0;
  let word = 0;
  return (
    <div style={heavy(size)}>
      {lines.map((line) => (
        // The mask leaves room for what hangs below the line.
        <div key={line} style={{ overflow: "hidden", paddingBottom: size * 0.16, marginBottom: -size * 0.16 }}>
          {line.split(" ").map((text, i) => {
            const start = from + word++ * 2;
            const y = tween(frame, [start, start + 11], [112, 0], easeOut) - leaving * 112;
            return (
              <span key={i} style={{ display: "inline-block", transform: `translateY(${y}%)`, marginRight: "0.22em" }}>
                {text}
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
};
